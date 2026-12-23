import AVFoundation
import Cocoa
import FlutterMacOS

class MainFlutterWindow: NSWindow {
  private static let channelName = "dev.nexus.nexus_app/platform"
  private let thumbQueue = DispatchQueue(label: "dev.nexus.video_thumbs", qos: .userInitiated)

  override func awakeFromNib() {
    let flutterViewController = FlutterViewController()
    let windowFrame = self.frame
    self.contentViewController = flutterViewController
    self.setFrame(windowFrame, display: true)

    RegisterGeneratedPlugins(registry: flutterViewController)
    setupPlatformChannel(controller: flutterViewController)

    super.awakeFromNib()
  }

  private func setupPlatformChannel(controller: FlutterViewController) {
    let channel = FlutterMethodChannel(
      name: Self.channelName,
      binaryMessenger: controller.engine.binaryMessenger
    )
    channel.setMethodCallHandler { [weak self] call, result in
      guard let self = self else {
        result(FlutterMethodNotImplemented)
        return
      }
      let args = call.arguments as? [String: Any]
      let src = (args?["sourcePath"] as? String) ?? ""
      let dst = (args?["cachePath"] as? String) ?? ""
      let maxPx = max(64, min(1024, (args?["maxPx"] as? Int) ?? 320))

      switch call.method {
      case "getVideoThumbnail":
        guard !src.isEmpty, !dst.isEmpty else {
          result(false)
          return
        }
        self.thumbQueue.async {
          let ok = Self.extractThumbnailPng(sourcePath: src, cachePath: dst, maxPx: maxPx)
          DispatchQueue.main.async { result(ok) }
        }
      case "getVideoStoryboard":
        guard !src.isEmpty, !dst.isEmpty else {
          result(["available": false])
          return
        }
        self.thumbQueue.async {
          let payload = Self.extractStoryboard(sourcePath: src, cachePath: dst, maxPx: maxPx)
          DispatchQueue.main.async { result(payload) }
        }
      default:
        result(FlutterMethodNotImplemented)
      }
    }
  }

  private static func storyboardFramePath(cachePath: String, index: Int) -> String {
    let url = URL(fileURLWithPath: cachePath)
    let stem = url.deletingPathExtension().path
    return "\(stem)_f\(index).png"
  }

  private static func writePngAtomic(cgImage: CGImage, to outputPath: String) -> Bool {
    let outUrl = URL(fileURLWithPath: outputPath)
    let dirUrl = outUrl.deletingLastPathComponent()
    do {
      try FileManager.default.createDirectory(at: dirUrl, withIntermediateDirectories: true)
      let rep = NSBitmapImageRep(cgImage: cgImage)
      guard let data = rep.representation(using: .png, properties: [:]) else {
        return false
      }
      try data.write(to: outUrl, options: .atomic)
      return true
    } catch {
      return false
    }
  }

  private static func extractThumbnailPng(sourcePath: String, cachePath: String, maxPx: Int) -> Bool {
    if FileManager.default.fileExists(atPath: cachePath) {
      return true
    }
    let asset = AVURLAsset(url: URL(fileURLWithPath: sourcePath))
    let generator = AVAssetImageGenerator(asset: asset)
    generator.appliesPreferredTrackTransform = true
    generator.maximumSize = CGSize(width: maxPx, height: maxPx)
    let sec = CMTimeGetSeconds(asset.duration)
    let durationMs = (sec.isFinite && sec > 0) ? Int64(sec * 1000.0) : 0
    let targetMs = durationMs > 0 ? min(Int64(1000), durationMs / 10) : Int64(0)
    let time = CMTime(value: targetMs, timescale: 1000)
    do {
      let cgImage = try generator.copyCGImage(at: time, actualTime: nil)
      return writePngAtomic(cgImage: cgImage, to: cachePath)
    } catch {
      return false
    }
  }

  private static func extractStoryboard(sourcePath: String, cachePath: String, maxPx: Int) -> [String: Any] {
    let asset = AVURLAsset(url: URL(fileURLWithPath: sourcePath))
    let sec = CMTimeGetSeconds(asset.duration)
    let durationMs = (sec.isFinite && sec > 0) ? Int64(sec * 1000.0) : 0
    let generator = AVAssetImageGenerator(asset: asset)
    generator.appliesPreferredTrackTransform = true
    generator.maximumSize = CGSize(width: maxPx, height: maxPx)

    let ratios = [0.10, 0.35, 0.60, 0.85]
    var framePaths: [String] = []
    var frameTimestampsMs: [Int64] = []

    for (idx, ratio) in ratios.enumerated() {
      let targetMs: Int64 = durationMs > 0
        ? Int64(Double(durationMs) * ratio)
        : Int64((idx + 1) * 1000)
      let outPath = storyboardFramePath(cachePath: cachePath, index: idx)
      var ok = FileManager.default.fileExists(atPath: outPath)
      if !ok {
        let time = CMTime(value: targetMs, timescale: 1000)
        if let cgImage = try? generator.copyCGImage(at: time, actualTime: nil) {
          ok = writePngAtomic(cgImage: cgImage, to: outPath)
        }
      }
      if ok {
        framePaths.append(outPath)
        frameTimestampsMs.append(targetMs)
      }
    }

    return [
      "available": !framePaths.isEmpty,
      "durationMs": durationMs,
      "framePaths": framePaths,
      "frameTimestampsMs": frameTimestampsMs,
    ]
  }
}
