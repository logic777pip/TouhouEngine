APP_STL := c++_static
APP_PLATFORM := android-26
APP_ABI := arm64-v8a
APP_MODULES := SDL3 SDL3_image SDL3_ttf SDL2 SDL2_ttf freetype th06main th07main th09main th10main th11main
# Gradle's deep build path plus ~250 TH10 objects exceeds the Windows 32K
# command line; @file lists keep the link step under the limit.
APP_SHORT_COMMANDS := true
