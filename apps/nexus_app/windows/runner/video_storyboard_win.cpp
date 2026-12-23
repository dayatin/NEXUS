#include "video_storyboard_win.h"

#include <windows.h>
#include <mfapi.h>
#include <mfidl.h>
#include <mfreadwrite.h>
#include <propvarutil.h>
#include <shlwapi.h>
#include <wincodec.h>
#include <wrl/client.h>

#include <algorithm>
#include <cmath>
#include <cstring>
#include <filesystem>

using Microsoft::WRL::ComPtr;

namespace nexus_win {
namespace {

std::wstring Utf8ToWide(const std::string& s) {
  if (s.empty()) return {};
  int len = MultiByteToWideChar(CP_UTF8, 0, s.c_str(), static_cast<int>(s.size()),
                                nullptr, 0);
  if (len <= 0) return {};
  std::wstring out(len, L'\0');
  MultiByteToWideChar(CP_UTF8, 0, s.c_str(), static_cast<int>(s.size()),
                      out.data(), len);
  return out;
}

std::string WideToUtf8(const std::wstring& s) {
  if (s.empty()) return {};
  int len = WideCharToMultiByte(CP_UTF8, 0, s.c_str(), static_cast<int>(s.size()),
                                nullptr, 0, nullptr, nullptr);
  if (len <= 0) return {};
  std::string out(len, '\0');
  WideCharToMultiByte(CP_UTF8, 0, s.c_str(), static_cast<int>(s.size()),
                      out.data(), len, nullptr, nullptr);
  return out;
}

struct ScopedComMf {
  bool com_ok = false;
  bool mf_ok = false;

  ScopedComMf() {
    HRESULT hr = CoInitializeEx(nullptr, COINIT_MULTITHREADED);
    com_ok = SUCCEEDED(hr);
    if (SUCCEEDED(MFStartup(MF_VERSION, MFSTARTUP_LITE))) {
      mf_ok = true;
    }
  }

  ~ScopedComMf() {
    if (mf_ok) {
      MFShutdown();
    }
    if (com_ok) {
      CoUninitialize();
    }
  }
};

std::wstring MakeFramePath(const std::wstring& cache_path, int index) {
  auto dot = cache_path.find_last_of(L'.');
  auto sep = cache_path.find_last_of(L"\\/");
  std::wstring stem = (dot != std::wstring::npos &&
                       (sep == std::wstring::npos || dot > sep))
                          ? cache_path.substr(0, dot)
                          : cache_path;
  return stem + L"_f" + std::to_wstring(index) + L".png";
}

bool WritePngAtomic(IWICImagingFactory* wic,
                    const std::wstring& out_path,
                    const BYTE* pixels,
                    UINT width,
                    UINT height,
                    LONG stride,
                    int max_px) {
  if (!wic || !pixels || width == 0 || height == 0) return false;

  // Normalize buffer into positive-stride top-down BGRA (WIC expects top-down).
  const UINT dst_stride = width * 4;
  std::vector<BYTE> top_down(static_cast<size_t>(dst_stride) * height);
  if (stride < 0) {
    const UINT abs_stride = static_cast<UINT>(-stride);
    for (UINT y = 0; y < height; ++y) {
      const BYTE* src_row = pixels + static_cast<size_t>(height - 1 - y) * abs_stride;
      BYTE* dst_row = top_down.data() + static_cast<size_t>(y) * dst_stride;
      std::memcpy(dst_row, src_row, std::min(abs_stride, dst_stride));
      // Ensure opaque alpha (MF RGB32 leaves alpha byte undefined).
      for (UINT x = 0; x < width; ++x) {
        dst_row[x * 4 + 3] = 0xFF;
      }
    }
  } else {
    const UINT src_stride = static_cast<UINT>(stride);
    for (UINT y = 0; y < height; ++y) {
      const BYTE* src_row = pixels + static_cast<size_t>(y) * src_stride;
      BYTE* dst_row = top_down.data() + static_cast<size_t>(y) * dst_stride;
      std::memcpy(dst_row, src_row, std::min(src_stride, dst_stride));
      for (UINT x = 0; x < width; ++x) {
        dst_row[x * 4 + 3] = 0xFF;
      }
    }
  }

  ComPtr<IWICBitmap> bitmap;
  HRESULT hr = wic->CreateBitmapFromMemory(
      width, height, GUID_WICPixelFormat32bppBGRA, dst_stride,
      static_cast<UINT>(top_down.size()), top_down.data(), &bitmap);
  if (FAILED(hr)) return false;

  ComPtr<IWICBitmapSource> source = bitmap;
  const UINT max_dim = std::max(width, height);
  const UINT clamped_max = static_cast<UINT>(std::clamp(max_px, 64, 1024));
  if (max_dim > clamped_max) {
    const double scale = static_cast<double>(clamped_max) / static_cast<double>(max_dim);
    const UINT out_w = std::max<UINT>(1, static_cast<UINT>(std::lround(width * scale)));
    const UINT out_h = std::max<UINT>(1, static_cast<UINT>(std::lround(height * scale)));
    ComPtr<IWICBitmapScaler> scaler;
    if (SUCCEEDED(wic->CreateBitmapScaler(&scaler)) &&
        SUCCEEDED(scaler->Initialize(bitmap.Get(), out_w, out_h,
                                     WICBitmapInterpolationModeFant))) {
      source = scaler;
    }
  }

  std::filesystem::path target(out_path);
  std::error_code ec;
  if (target.has_parent_path()) {
    std::filesystem::create_directories(target.parent_path(), ec);
  }
  std::wstring tmp_path = out_path + L".tmp";

  ComPtr<IWICStream> stream;
  hr = wic->CreateStream(&stream);
  if (FAILED(hr)) return false;
  hr = stream->InitializeFromFilename(tmp_path.c_str(), GENERIC_WRITE);
  if (FAILED(hr)) return false;

  ComPtr<IWICBitmapEncoder> encoder;
  hr = wic->CreateEncoder(GUID_ContainerFormatPng, nullptr, &encoder);
  if (FAILED(hr)) return false;
  hr = encoder->Initialize(stream.Get(), WICBitmapEncoderNoCache);
  if (FAILED(hr)) return false;

  ComPtr<IWICBitmapFrameEncode> frame;
  ComPtr<IPropertyBag2> props;
  hr = encoder->CreateNewFrame(&frame, &props);
  if (FAILED(hr)) return false;
  hr = frame->Initialize(props.Get());
  if (FAILED(hr)) return false;

  UINT out_w = 0, out_h = 0;
  source->GetSize(&out_w, &out_h);
  frame->SetSize(out_w, out_h);
  WICPixelFormatGUID fmt = GUID_WICPixelFormat32bppBGRA;
  frame->SetPixelFormat(&fmt);
  hr = frame->WriteSource(source.Get(), nullptr);
  if (FAILED(hr)) return false;
  hr = frame->Commit();
  if (FAILED(hr)) return false;
  hr = encoder->Commit();
  if (FAILED(hr)) return false;

  stream.Reset();
  if (!MoveFileExW(tmp_path.c_str(), out_path.c_str(),
                   MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH)) {
    DeleteFileW(tmp_path.c_str());
    return false;
  }
  return true;
}

bool InitVideoReader(const std::wstring& src_path,
                     ComPtr<IMFSourceReader>& reader,
                     UINT& width,
                     UINT& height,
                     LONG& stride,
                     int64_t& duration_ms) {
  ComPtr<IMFAttributes> attrs;
  if (FAILED(MFCreateAttributes(&attrs, 2))) return false;
  attrs->SetUINT32(MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, TRUE);

  HRESULT hr = MFCreateSourceReaderFromURL(src_path.c_str(), attrs.Get(), &reader);
  if (FAILED(hr) || !reader) return false;

  ComPtr<IMFMediaType> rgb_type;
  if (FAILED(MFCreateMediaType(&rgb_type))) return false;
  rgb_type->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Video);
  rgb_type->SetGUID(MF_MT_SUBTYPE, MFVideoFormat_RGB32);
  hr = reader->SetCurrentMediaType(
      static_cast<DWORD>(MF_SOURCE_READER_FIRST_VIDEO_STREAM), nullptr,
      rgb_type.Get());
  if (FAILED(hr)) return false;

  ComPtr<IMFMediaType> current_type;
  hr = reader->GetCurrentMediaType(
      static_cast<DWORD>(MF_SOURCE_READER_FIRST_VIDEO_STREAM), &current_type);
  if (FAILED(hr) || !current_type) return false;

  UINT32 w = 0, h = 0;
  if (FAILED(MFGetAttributeSize(current_type.Get(), MF_MT_FRAME_SIZE, &w, &h)) ||
      w == 0 || h == 0) {
    return false;
  }
  width = w;
  height = h;

  UINT32 raw_stride = 0;
  if (SUCCEEDED(current_type->GetUINT32(MF_MT_DEFAULT_STRIDE, &raw_stride))) {
    stride = static_cast<LONG>(raw_stride);
  } else {
    stride = static_cast<LONG>(w * 4);
  }

  duration_ms = 0;
  PROPVARIANT var;
  PropVariantInit(&var);
  if (SUCCEEDED(reader->GetPresentationAttribute(
          static_cast<DWORD>(MF_SOURCE_READER_MEDIASOURCE), MF_PD_DURATION, &var))) {
    if (var.vt == VT_UI8) {
      duration_ms = static_cast<int64_t>(var.uhVal.QuadPart / 10000ULL);
    } else if (var.vt == VT_I8 && var.hVal.QuadPart > 0) {
      duration_ms = static_cast<int64_t>(var.hVal.QuadPart / 10000LL);
    }
    PropVariantClear(&var);
  }
  return true;
}

bool GrabFrameAtMs(IMFSourceReader* reader,
                   IWICImagingFactory* wic,
                   int64_t target_ms,
                   const std::wstring& out_path,
                   UINT width,
                   UINT height,
                   LONG stride,
                   int max_px) {
  PROPVARIANT pos;
  PropVariantInit(&pos);
  pos.vt = VT_I8;
  pos.hVal.QuadPart = std::max<int64_t>(0, target_ms) * 10000LL;
  reader->SetCurrentPosition(GUID_NULL, pos);
  PropVariantClear(&pos);

  for (int attempt = 0; attempt < 4; ++attempt) {
    DWORD flags = 0;
    LONGLONG ts = 0;
    ComPtr<IMFSample> sample;
    HRESULT hr = reader->ReadSample(
        static_cast<DWORD>(MF_SOURCE_READER_FIRST_VIDEO_STREAM), 0, nullptr,
        &flags, &ts, &sample);
    if (FAILED(hr) || (flags & MF_SOURCE_READERF_ENDOFSTREAM)) {
      break;
    }
    if (!sample) continue;

    ComPtr<IMFMediaBuffer> buffer;
    if (FAILED(sample->ConvertToContiguousBuffer(&buffer)) || !buffer) continue;

    BYTE* data = nullptr;
    DWORD max_len = 0, cur_len = 0;
    if (FAILED(buffer->Lock(&data, &max_len, &cur_len)) || !data) continue;

    const size_t min_bytes = static_cast<size_t>(
                                 std::abs(static_cast<long long>(stride))) *
                             static_cast<size_t>(height);
    bool ok = false;
    if (cur_len >= min_bytes) {
      ok = WritePngAtomic(wic, out_path, data, width, height, stride, max_px);
    }
    buffer->Unlock();
    if (ok) return true;
  }
  return false;
}

}  // namespace

bool ExtractVideoThumbnailPng(const std::string& source_path_utf8,
                              const std::string& cache_path_utf8,
                              int max_px) {
  const std::wstring src = Utf8ToWide(source_path_utf8);
  const std::wstring dst = Utf8ToWide(cache_path_utf8);
  if (src.empty() || dst.empty()) return false;
  if (PathFileExistsW(dst.c_str())) return true;

  ScopedComMf env;
  if (!env.mf_ok) return false;

  ComPtr<IWICImagingFactory> wic;
  if (FAILED(CoCreateInstance(CLSID_WICImagingFactory, nullptr,
                              CLSCTX_INPROC_SERVER, IID_PPV_ARGS(&wic)))) {
    return false;
  }

  ComPtr<IMFSourceReader> reader;
  UINT width = 0, height = 0;
  LONG stride = 0;
  int64_t duration_ms = 0;
  if (!InitVideoReader(src, reader, width, height, stride, duration_ms)) {
    return false;
  }

  const int64_t target_ms = duration_ms > 0
                                ? std::min<int64_t>(1000, duration_ms / 10)
                                : 0;
  return GrabFrameAtMs(reader.Get(), wic.Get(), target_ms, dst, width, height,
                       stride, max_px);
}

StoryboardResult ExtractVideoStoryboard(const std::string& source_path_utf8,
                                        const std::string& cache_path_utf8,
                                        int max_px) {
  StoryboardResult out;
  const std::wstring src = Utf8ToWide(source_path_utf8);
  const std::wstring base = Utf8ToWide(cache_path_utf8);
  if (src.empty() || base.empty()) return out;

  ScopedComMf env;
  if (!env.mf_ok) return out;

  ComPtr<IWICImagingFactory> wic;
  if (FAILED(CoCreateInstance(CLSID_WICImagingFactory, nullptr,
                              CLSCTX_INPROC_SERVER, IID_PPV_ARGS(&wic)))) {
    return out;
  }

  ComPtr<IMFSourceReader> reader;
  UINT width = 0, height = 0;
  LONG stride = 0;
  int64_t duration_ms = 0;
  if (!InitVideoReader(src, reader, width, height, stride, duration_ms)) {
    return out;
  }
  out.duration_ms = duration_ms;

  const double ratios[4] = {0.10, 0.35, 0.60, 0.85};
  for (int i = 0; i < 4; ++i) {
    const int64_t target_ms =
        duration_ms > 0 ? static_cast<int64_t>(duration_ms * ratios[i])
                        : static_cast<int64_t>((i + 1) * 1000);
    const std::wstring frame_path = MakeFramePath(base, i);
    bool ok = PathFileExistsW(frame_path.c_str()) != FALSE;
    if (!ok) {
      ok = GrabFrameAtMs(reader.Get(), wic.Get(), target_ms, frame_path, width,
                         height, stride, max_px);
    }
    if (ok) {
      out.frame_paths.push_back(WideToUtf8(frame_path));
      out.frame_timestamps_ms.push_back(target_ms);
    }
  }
  out.available = !out.frame_paths.empty();
  return out;
}

}  // namespace nexus_win
