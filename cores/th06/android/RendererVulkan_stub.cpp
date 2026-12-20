#include "IRenderer.hpp"

namespace th06 {
// The Android build uses RendererGLES; thprac_games.cpp still references the
// Vulkan ImGui hooks, which are never reached when Vulkan is not selected.
IRenderer *GetRendererVulkan() { return nullptr; }
} // namespace th06
