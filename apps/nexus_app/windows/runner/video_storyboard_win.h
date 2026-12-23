#ifndef RUNNER_VIDEO_STORYBOARD_WIN_H_
#define RUNNER_VIDEO_STORYBOARD_WIN_H_

#include <cstdint>
#include <string>
#include <vector>

namespace nexus_win {

struct StoryboardResult {
  bool available = false;
  int64_t duration_ms = 0;
  std::vector<std::string> frame_paths;
  std::vector<int64_t> frame_timestamps_ms;
};

// Extract a single video poster frame as a scaled PNG via built-in Windows Media
// Foundation + WIC (zero GPL, zero external binaries). Safe to call on a worker thread.
bool ExtractVideoThumbnailPng(const std::string& source_path_utf8,
                              const std::string& cache_path_utf8,
                              int max_px);

// Extract up to 4 keyframes (10%, 35%, 60%, 85%) into <stem>_f0..3.png via built-in
// Windows Media Foundation + WIC. Returns available=false honestly on failure.
StoryboardResult ExtractVideoStoryboard(const std::string& source_path_utf8,
                                        const std::string& cache_path_utf8,
                                        int max_px);

}  // namespace nexus_win

#endif  // RUNNER_VIDEO_STORYBOARD_WIN_H_
