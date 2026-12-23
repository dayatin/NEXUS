#include "flutter_window.h"

#include <optional>
#include <string>
#include <thread>

#include "flutter/generated_plugin_registrant.h"
#include "video_storyboard_win.h"

namespace {
constexpr UINT kWmNexusUiCallback = WM_APP + 42;
constexpr char kPlatformChannelName[] = "dev.nexus.nexus_app/platform";

std::string GetStringArg(const flutter::EncodableMap* args, const char* key) {
  if (!args) return {};
  auto it = args->find(flutter::EncodableValue(key));
  if (it == args->end()) return {};
  if (const auto* s = std::get_if<std::string>(&it->second)) return *s;
  return {};
}

int GetIntArg(const flutter::EncodableMap* args, const char* key, int fallback) {
  if (!args) return fallback;
  auto it = args->find(flutter::EncodableValue(key));
  if (it == args->end()) return fallback;
  if (const auto* v = std::get_if<int32_t>(&it->second)) return *v;
  if (const auto* v = std::get_if<int64_t>(&it->second)) return static_cast<int>(*v);
  return fallback;
}
}  // namespace

FlutterWindow::FlutterWindow(const flutter::DartProject& project)
    : project_(project) {}

FlutterWindow::~FlutterWindow() {}

bool FlutterWindow::OnCreate() {
  if (!Win32Window::OnCreate()) {
    return false;
  }

  RECT frame = GetClientArea();

  // The size here must match the window dimensions to avoid unnecessary surface
  // creation / destruction in the startup path.
  flutter_controller_ = std::make_unique<flutter::FlutterViewController>(
      frame.right - frame.left, frame.bottom - frame.top, project_);
  // Ensure that basic setup of the controller was successful.
  if (!flutter_controller_->engine() || !flutter_controller_->view()) {
    return false;
  }
  RegisterPlugins(flutter_controller_->engine());
  SetupPlatformChannel();
  SetChildContent(flutter_controller_->view()->GetNativeWindow());

  flutter_controller_->engine()->SetNextFrameCallback([&]() {
    this->Show();
  });

  // Flutter can complete the first frame before the "show window" callback is
  // registered. The following call ensures a frame is pending to ensure the
  // window is shown. It is a no-op if the first frame hasn't completed yet.
  flutter_controller_->ForceRedraw();

  return true;
}

void FlutterWindow::PostToUiThread(std::function<void()> fn) {
  {
    std::lock_guard<std::mutex> lock(ui_queue_mutex_);
    ui_queue_.push(std::move(fn));
  }
  if (HWND hwnd = GetHandle()) {
    PostMessage(hwnd, kWmNexusUiCallback, 0, 0);
  }
}

void FlutterWindow::SetupPlatformChannel() {
  platform_channel_ =
      std::make_unique<flutter::MethodChannel<flutter::EncodableValue>>(
          flutter_controller_->engine()->messenger(), kPlatformChannelName,
          &flutter::StandardMethodCodec::GetInstance());

  platform_channel_->SetMethodCallHandler(
      [this](const flutter::MethodCall<flutter::EncodableValue>& call,
             std::unique_ptr<flutter::MethodResult<flutter::EncodableValue>>
                 result) {
        const auto* args = std::get_if<flutter::EncodableMap>(call.arguments());
        const auto& method = call.method_name();

        if (method == "getVideoThumbnail") {
          const std::string src = GetStringArg(args, "sourcePath");
          const std::string dst = GetStringArg(args, "cachePath");
          const int max_px = GetIntArg(args, "maxPx", 320);
          if (src.empty() || dst.empty()) {
            result->Success(flutter::EncodableValue(false));
            return;
          }
          auto shared = std::shared_ptr<
              flutter::MethodResult<flutter::EncodableValue>>(
              std::move(result));
          std::thread([this, src, dst, max_px, shared]() {
            const bool ok =
                nexus_win::ExtractVideoThumbnailPng(src, dst, max_px);
            PostToUiThread([shared, ok]() {
              shared->Success(flutter::EncodableValue(ok));
            });
          }).detach();
          return;
        }

        if (method == "getVideoStoryboard") {
          const std::string src = GetStringArg(args, "sourcePath");
          const std::string dst = GetStringArg(args, "cachePath");
          const int max_px = GetIntArg(args, "maxPx", 320);
          if (src.empty() || dst.empty()) {
            flutter::EncodableMap empty;
            empty[flutter::EncodableValue("available")] =
                flutter::EncodableValue(false);
            result->Success(flutter::EncodableValue(empty));
            return;
          }
          auto shared = std::shared_ptr<
              flutter::MethodResult<flutter::EncodableValue>>(
              std::move(result));
          std::thread([this, src, dst, max_px, shared]() {
            const auto sb =
                nexus_win::ExtractVideoStoryboard(src, dst, max_px);
            PostToUiThread([shared, sb]() {
              flutter::EncodableMap payload;
              payload[flutter::EncodableValue("available")] =
                  flutter::EncodableValue(sb.available);
              payload[flutter::EncodableValue("durationMs")] =
                  flutter::EncodableValue(sb.duration_ms);
              flutter::EncodableList paths;
              for (const auto& p : sb.frame_paths) {
                paths.push_back(flutter::EncodableValue(p));
              }
              flutter::EncodableList ts;
              for (int64_t t : sb.frame_timestamps_ms) {
                ts.push_back(flutter::EncodableValue(t));
              }
              payload[flutter::EncodableValue("framePaths")] =
                  flutter::EncodableValue(paths);
              payload[flutter::EncodableValue("frameTimestampsMs")] =
                  flutter::EncodableValue(ts);
              shared->Success(flutter::EncodableValue(payload));
            });
          }).detach();
          return;
        }

        result->NotImplemented();
      });
}

void FlutterWindow::OnDestroy() {
  platform_channel_.reset();
  if (flutter_controller_) {
    flutter_controller_ = nullptr;
  }

  Win32Window::OnDestroy();
}

LRESULT
FlutterWindow::MessageHandler(HWND hwnd, UINT const message,
                              WPARAM const wparam,
                              LPARAM const lparam) noexcept {
  if (message == kWmNexusUiCallback) {
    std::queue<std::function<void()>> local;
    {
      std::lock_guard<std::mutex> lock(ui_queue_mutex_);
      std::swap(local, ui_queue_);
    }
    while (!local.empty()) {
      auto fn = std::move(local.front());
      local.pop();
      fn();
    }
    return 0;
  }

  // Give Flutter, including plugins, an opportunity to handle window messages.
  if (flutter_controller_) {
    std::optional<LRESULT> result =
        flutter_controller_->HandleTopLevelWindowProc(hwnd, message, wparam,
                                                      lparam);
    if (result) {
      return *result;
    }
  }

  switch (message) {
    case WM_FONTCHANGE:
      flutter_controller_->engine()->ReloadSystemFonts();
      break;
  }

  return Win32Window::MessageHandler(hwnd, message, wparam, lparam);
}
