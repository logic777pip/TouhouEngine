// Minimal SDL_image replacement for the Android build. TH06 only calls
// IMG_Load_RW() on PNG/JPEG assets in its PBG3 archives; stb_image decodes
// both without dragging in libpng/libjpeg just for this game.
#include <SDL.h>
#include <SDL_image.h>
#include <cstring>
#include <vector>

#define STB_IMAGE_IMPLEMENTATION
#define STBI_ONLY_PNG
#define STBI_ONLY_JPEG
#define STBI_ONLY_BMP
#define STBI_NO_STDIO
#include "../3rdparty/stb_image.h"

extern "C" {

const SDL_version *IMG_Linked_Version(void) {
    static SDL_version version{2, 8, 8};
    return &version;
}

int IMG_Init(int flags) { return flags; }
void IMG_Quit(void) {}

SDL_Surface *IMG_Load_RW(SDL_RWops *src, int freesrc) {
    if (!src) {
        return nullptr;
    }
    Sint64 size = SDL_RWsize(src);
    if (size <= 0 || size > 64 * 1024 * 1024) {
        if (freesrc) SDL_RWclose(src);
        return nullptr;
    }
    std::vector<unsigned char> bytes(static_cast<size_t>(size));
    if (SDL_RWread(src, bytes.data(), 1, bytes.size()) != bytes.size()) {
        if (freesrc) SDL_RWclose(src);
        return nullptr;
    }
    if (freesrc) SDL_RWclose(src);

    int width = 0, height = 0, channels = 0;
    unsigned char *rgba = stbi_load_from_memory(bytes.data(), static_cast<int>(bytes.size()),
                                                &width, &height, &channels, 4);
    if (!rgba) {
        return nullptr;
    }
    SDL_Surface *surface = SDL_CreateRGBSurfaceWithFormat(0, width, height, 32, SDL_PIXELFORMAT_RGBA32);
    if (surface) {
        for (int y = 0; y < height; ++y) {
            std::memcpy(static_cast<unsigned char *>(surface->pixels) + y * surface->pitch,
                        rgba + static_cast<size_t>(y) * width * 4, static_cast<size_t>(width) * 4);
        }
    }
    stbi_image_free(rgba);
    return surface;
}

} // extern "C"

