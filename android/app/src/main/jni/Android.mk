# Native cores for the universal APK.
#
# TH10 is built from cores/th10 with SDL2 and FreeType. TH07 is added below
# once its SDL3 sources are present. Every module is isolated by name; the two
# games run in separate Android processes so their SDL copies never share a
# process either.
LOCAL_PATH := $(call my-dir)
JNI_PATH := $(LOCAL_PATH)

# jni -> main -> src -> app -> android -> project root
PROJECT := $(abspath $(JNI_PATH)/../../../../..)
CORES := $(PROJECT)/cores
TH07 := $(CORES)/th07
TH10 := $(CORES)/th10
TH10_TP := $(TH10)/third_party
SDL3_PATH := $(TH07)/vendored/SDL
SDL_IMAGE_PATH := $(TH07)/vendored/SDL_image
SDL_TTF_PATH := $(TH07)/vendored/SDL_ttf

ifeq ($(wildcard $(TH10_TP)/SDL2/Android.mk),)
$(error SDL2 sources missing under $(TH10_TP); run tools/cores/fetch-deps.ps1)
endif
ifeq ($(wildcard $(TH10_TP)/freetype/include/freetype/freetype.h),)
$(error FreeType sources missing under $(TH10_TP); run tools/cores/fetch-deps.ps1)
endif
ifeq ($(wildcard $(SDL3_PATH)/Android.mk),)
$(error SDL3 sources missing under $(SDL3_PATH); run tools/cores/fetch-deps.ps1)
endif
ifeq ($(wildcard $(SDL_IMAGE_PATH)/Android.mk),)
$(error SDL3_image sources missing under $(SDL_IMAGE_PATH); run tools/cores/fetch-deps.ps1)
endif

# ---------------------------------------------------------------------- SDL2
SDL2_PATH := $(TH10_TP)/SDL2
include $(CLEAR_VARS)
LOCAL_PATH := $(SDL2_PATH)
include $(SDL2_PATH)/Android.mk
LOCAL_PATH := $(JNI_PATH)

# ------------------------------------------------------------------ FreeType
FREETYPE_PATH := $(TH10_TP)/freetype
include $(CLEAR_VARS)
LOCAL_PATH := $(FREETYPE_PATH)
LOCAL_MODULE := freetype
LOCAL_SRC_FILES := \
  src/base/ftbase.c src/base/ftsystem.c src/base/ftinit.c src/base/ftdebug.c \
  src/base/ftbbox.c src/base/ftbdf.c src/base/ftbitmap.c src/base/ftcid.c \
  src/base/ftfstype.c src/base/ftgasp.c src/base/ftglyph.c src/base/ftgxval.c \
  src/base/ftmm.c src/base/ftotval.c src/base/ftpatent.c src/base/ftpfr.c \
  src/base/ftstroke.c src/base/ftsynth.c src/base/fttype1.c src/base/ftwinfnt.c \
  src/autofit/autofit.c \
  src/bdf/bdf.c \
  src/cff/cff.c \
  src/cid/type1cid.c \
  src/gzip/ftgzip.c \
  src/lzw/ftlzw.c \
  src/pcf/pcf.c \
  src/pfr/pfr.c \
  src/psaux/psaux.c \
  src/pshinter/pshinter.c \
  src/psnames/psnames.c \
  src/raster/raster.c \
  src/sdf/sdf.c \
  src/sfnt/sfnt.c \
  src/smooth/smooth.c \
  src/svg/svg.c \
  src/truetype/truetype.c \
  src/type1/type1.c \
  src/type42/type42.c \
  src/winfonts/winfnt.c
LOCAL_C_INCLUDES := $(FREETYPE_PATH)/include
LOCAL_EXPORT_C_INCLUDES := $(FREETYPE_PATH)/include
LOCAL_CFLAGS := -O2 -fno-strict-aliasing -DFT2_BUILD_LIBRARY \
  -Wno-unused-function -Wno-unused-variable -Wno-unused-but-set-variable
LOCAL_LDLIBS := -lz
include $(BUILD_STATIC_LIBRARY)

# --------------------------------------------------------------------- SDL3
LOCAL_PATH := $(SDL3_PATH)
include $(SDL3_PATH)/Android.mk
LOCAL_PATH := $(JNI_PATH)

# --------------------------------------------------------------- SDL3_image
LOCAL_PATH := $(SDL_IMAGE_PATH)
include $(SDL_IMAGE_PATH)/Android.mk
LOCAL_PATH := $(JNI_PATH)

# ----------------------------------------------------------------- SDL3_ttf
include $(CLEAR_VARS)
LOCAL_PATH := $(SDL_TTF_PATH)
LOCAL_MODULE := SDL3_ttf
LOCAL_SRC_FILES := \
  src/SDL_ttf.c \
  src/SDL_hashtable.c \
  src/SDL_hashtable_ttf.c \
  src/SDL_gpu_textengine.c \
  src/SDL_renderer_textengine.c \
  src/SDL_surface_textengine.c
LOCAL_C_INCLUDES := $(SDL_TTF_PATH)/include $(TH10_TP)/freetype/include
LOCAL_CFLAGS := -O2
LOCAL_CPPFLAGS := -std=gnu++17
LOCAL_SHARED_LIBRARIES := SDL3
LOCAL_STATIC_LIBRARIES := freetype
include $(BUILD_SHARED_LIBRARY)
LOCAL_PATH := $(JNI_PATH)

# --------------------------------------------------------------------- TH07
include $(CLEAR_VARS)
LOCAL_PATH := $(TH07)
TH07_SRC := $(patsubst $(TH07)/%,%,$(wildcard $(TH07)/src/*.cpp) $(wildcard $(TH07)/src/graphics/*.cpp) $(wildcard $(TH07)/src/pbg4/*.cpp) $(wildcard $(TH07)/src/sj2utf8/*.cpp))
LOCAL_MODULE := th07main
LOCAL_SRC_FILES := $(TH07_SRC)
LOCAL_C_INCLUDES := \
  $(TH07)/src \
  $(TH07)/src/pbg4 \
  $(SDL3_PATH)/include \
  $(SDL_IMAGE_PATH)/include \
  $(SDL_TTF_PATH)/include
LOCAL_CFLAGS := -DTH_EXTERNAL_ASSETS -DSDL_MAIN_EXPORTED
LOCAL_CPPFLAGS := -std=gnu++17
LOCAL_SHARED_LIBRARIES := SDL3 SDL3_image SDL3_ttf
LOCAL_LDLIBS := -lGLESv3 -lEGL -landroid -llog -lm -ldl -lc++_static -lc++abi
include $(BUILD_SHARED_LIBRARY)

# --------------------------------------------------------------------- TH10
include $(CLEAR_VARS)
LOCAL_PATH := $(TH10)

TH10_GAME := $(patsubst $(TH10)/%,%,$(wildcard $(TH10)/game/*.cpp) $(wildcard $(TH10)/platform/*.cpp))
TH10_GAME := $(filter-out game/LegacyBridge.cpp game/LegacyCallbacks.cpp game/Exports.cpp game/Freestanding.cpp,$(TH10_GAME))
TH10_HOST := \
  src/AudioHost.cpp \
  src/FileHost.cpp \
  src/FontHost.cpp \
  src/GraphicsHost.cpp \
  src/Platform.cpp \
  src/TimeHost.cpp \
  android-host/AndroidMain.cpp \
  android-host/SoftFloat.c \
  portable/sdl/Renderer.cpp

LOCAL_MODULE := th10main
LOCAL_SRC_FILES := $(TH10_GAME) $(TH10_HOST)
LOCAL_C_INCLUDES := \
  $(TH10)/src \
  $(TH10)/portable/sdl \
  $(TH10)/game
LOCAL_CFLAGS := -O2 -ffp-contract=off -fno-strict-aliasing \
  -DTH_NATIVE_PLATFORM=1 -DTH_SDL3=1
LOCAL_CPPFLAGS := -std=gnu++17 -fno-exceptions -fno-rtti \
  -Wno-misleading-indentation -Wno-parentheses \
  -Wno-unused-variable -Wno-unused-but-set-variable -Wno-sign-compare
LOCAL_SHARED_LIBRARIES := SDL2
LOCAL_STATIC_LIBRARIES := freetype
LOCAL_LDLIBS := -lGLESv3 -lEGL -landroid -llog -lz -lm -ldl -lc++_static -lc++abi
include $(BUILD_SHARED_LIBRARY)

# ----------------------------------------------------------------- SDL2_ttf
# TH09 uses SDL2_ttf for its in-game text. TH11 bakes glyphs with FreeType
# directly, so it does not need this module.
include $(CLEAR_VARS)
LOCAL_PATH := $(TH10_TP)/SDL2_ttf
LOCAL_MODULE := SDL2_ttf
LOCAL_SRC_FILES := SDL_ttf.c
LOCAL_C_INCLUDES := $(LOCAL_PATH) $(SDL2_PATH)/include $(TH10_TP)/freetype/include
LOCAL_CFLAGS := -O2 -DTTF_USE_HARFBUZZ=0 -Wno-unused-function
LOCAL_SHARED_LIBRARIES := SDL2
LOCAL_STATIC_LIBRARIES := freetype
include $(BUILD_STATIC_LIBRARY)

# --------------------------------------------------------------------- TH06
include $(CLEAR_VARS)
LOCAL_PATH := $(CORES)/th06
TH06_SRC := \
  src/main.cpp src/AndroidTouchInput.cpp src/TouchVirtualButtons.cpp src/MenuTouchButtons.cpp \
  src/AnmManager.cpp src/AsciiManager.cpp src/AstroBot.cpp src/AstroBotEclForecast.cpp \
  src/BombData.cpp src/BulletData.cpp src/BulletManager.cpp src/Chain.cpp src/CMyFont.cpp \
  src/Controller.cpp src/EclManager.cpp src/EffectManager.cpp src/Ending.cpp src/EnemyEclInstr.cpp \
  src/EnemyManager.cpp src/AssetIO.cpp src/FileSystem.cpp src/GameErrorContext.cpp src/GameManager.cpp \
  src/GamePaths.cpp src/GameplayState.cpp src/GameplayStateBridge.cpp src/GameplayStateAudit.cpp \
  src/GameplayStatePortable.cpp src/GameplayStateCodec.cpp src/GameplayStateValidation.cpp \
  src/GameplayWorldBuilder.cpp src/GameWindow.cpp src/Gui.cpp src/ItemManager.cpp src/MainMenu.cpp \
  src/MidiOutput.cpp src/MusicRoom.cpp src/NetplaySession.cpp src/NetplayAuthoritativeSession.cpp \
  src/NetplayAuthoritativeTransport.cpp src/NetplayAuthoritativeReplicator.cpp \
  src/NetplayAuthoritativePresentation.cpp src/NetplayDiagnostics.cpp src/NetplayConsistency.cpp \
  src/NetplayShell.cpp src/NetplayTransport.cpp src/NetplayUiSync.cpp src/NetplayRollback.cpp \
  src/NetplayRecovery.cpp src/NetplayRecoveryHeuristicsDisabled.cpp src/OnlineMenu.cpp src/Player.cpp \
  src/PortableGameplayRestore.cpp src/PortableSnapshotStorage.cpp src/ReplayManager.cpp \
  src/ResultScreen.cpp src/Rng.cpp src/ScreenEffect.cpp src/Session.cpp src/SinglePlayerSnapshot.cpp \
  src/SoundPlayer.cpp src/Stage.cpp src/Supervisor.cpp src/TextHelper.cpp src/utils.cpp \
  src/CrashHandlerPosix.cpp src/WatchdogPosix.cpp src/ZunTimer.cpp src/zwave.cpp \
  src/RendererGLES.cpp src/BackendAvailability.cpp \
  src/pbg3/FileAbstraction.cpp src/pbg3/IPbg3Parser.cpp src/pbg3/Pbg3Archive.cpp src/pbg3/Pbg3Parser.cpp \
  src/thprac_th06.cpp src/thprac_games.cpp src/thprac_gui_components.cpp src/thprac_gui_locale.cpp \
  src/thprac_gui_input.cpp src/thprac_locale_def.cpp src/thprac_gui_integration.cpp \
  3rdparty/imgui/imgui.cpp 3rdparty/imgui/imgui_draw.cpp 3rdparty/imgui/imgui_tables.cpp \
  3rdparty/imgui/imgui_widgets.cpp 3rdparty/imgui/imgui_impl_sdl.cpp 3rdparty/imgui/imgui_impl_opengl3.cpp \
  3rdparty/zstd/single_file/zstd.c android/IMG_stub.cpp android/MIX_stub.cpp \
  android/RendererVulkan_stub.cpp
LOCAL_MODULE := th06main
LOCAL_SRC_FILES := $(TH06_SRC)
LOCAL_C_INCLUDES := \
  $(LOCAL_PATH)/src $(LOCAL_PATH)/generated \
  $(LOCAL_PATH)/3rdparty/rapidjson/include $(LOCAL_PATH)/3rdparty/imgui $(LOCAL_PATH)/3rdparty/zstd \
  $(LOCAL_PATH)/3rdparty/volk $(LOCAL_PATH)/3rdparty/Vulkan/include \
  $(LOCAL_PATH)/3rdparty/SDL2_image/include $(LOCAL_PATH)/3rdparty/SDL2_mixer/include \
  $(TH10)/portable/sdl/third_party \
  $(SDL2_PATH)/include $(TH10_TP)/freetype/include
LOCAL_CFLAGS := -O2 -fsigned-char -fno-strict-aliasing -DTH06_USE_GLES=1 -DTH06_ANDROID=1 \
  -DTH06_ENABLE_PREDICTION_ROLLBACK=0 -Wno-unknown-pragmas -Wno-format-security
LOCAL_CPPFLAGS := -std=gnu++17 -fno-exceptions -fno-rtti -Wno-extra-qualification \
  -Wno-address-of-temporary -Wno-format-security -Wno-format
LOCAL_SHARED_LIBRARIES := SDL2
LOCAL_LDLIBS := -lGLESv3 -lEGL -landroid -llog -lz -lm -ldl -lc++_static -lc++abi
include $(BUILD_SHARED_LIBRARY)

# --------------------------------------------------------------------- TH09
include $(CLEAR_VARS)
LOCAL_PATH := $(CORES)/th09
TH09_GAME := $(patsubst $(LOCAL_PATH)/%,%,$(wildcard $(LOCAL_PATH)/game/*.cpp))
TH09_HOST := \
  src/Platform.cpp src/Assets.cpp src/GraphicsDevice.cpp src/AudioDevice.cpp \
  src/BgmStream.cpp src/FontDevice.cpp src/main.cpp \
  portable/sdl/Renderer.cpp
LOCAL_MODULE := th09main
LOCAL_SRC_FILES := $(TH09_GAME) $(TH09_HOST)
LOCAL_C_INCLUDES := \
  $(LOCAL_PATH)/src \
  $(LOCAL_PATH)/game \
  $(LOCAL_PATH)/generated \
  $(LOCAL_PATH)/portable/sdl \
  $(SDL2_PATH)/include \
  $(TH10_TP)/freetype/include \
  $(TH10_TP)/SDL2_ttf
LOCAL_CFLAGS := -O2 -ffp-contract=off -fno-strict-aliasing \
  -DTH_NATIVE_PLATFORM=1 -DTH09_DEVELOPMENT_HARNESS=0
LOCAL_CPPFLAGS := -std=gnu++17 -fno-exceptions -fno-rtti \
  -Wno-misleading-indentation -Wno-parentheses \
  -Wno-unused-variable -Wno-unused-but-set-variable -Wno-sign-compare
LOCAL_SHARED_LIBRARIES := SDL2
LOCAL_STATIC_LIBRARIES := SDL2_ttf freetype
LOCAL_LDLIBS := -lGLESv3 -lEGL -landroid -llog -lz -lm -ldl -lc++_static -lc++abi
include $(BUILD_SHARED_LIBRARY)

# --------------------------------------------------------------------- TH11
include $(CLEAR_VARS)
LOCAL_PATH := $(CORES)/th11
TH11_GAME := $(patsubst $(LOCAL_PATH)/%,%,$(wildcard $(LOCAL_PATH)/game/*.cpp))
TH11_HOST := \
  src/Platform.cpp src/GraphicsDevice.cpp src/AudioDevice.cpp \
  src/BgmStream.cpp src/FontDevice.cpp src/FontBaker.cpp src/main.cpp \
  portable/sdl/Renderer.cpp
LOCAL_MODULE := th11main
LOCAL_SRC_FILES := $(TH11_GAME) $(TH11_HOST)
LOCAL_C_INCLUDES := \
  $(LOCAL_PATH)/src \
  $(LOCAL_PATH)/game \
  $(LOCAL_PATH)/generated \
  $(LOCAL_PATH)/portable/sdl \
  $(SDL2_PATH)/include \
  $(TH10_TP)/freetype/include
LOCAL_CFLAGS := -O2 -ffp-contract=off -fno-strict-aliasing \
  -DTH_NATIVE_PLATFORM=1 -DTH11_DEVELOPMENT_HARNESS=0
LOCAL_CPPFLAGS := -std=gnu++17 -fno-exceptions -fno-rtti \
  -Wno-misleading-indentation -Wno-parentheses \
  -Wno-unused-variable -Wno-unused-but-set-variable -Wno-sign-compare
LOCAL_SHARED_LIBRARIES := SDL2
LOCAL_STATIC_LIBRARIES := freetype
LOCAL_LDLIBS := -lGLESv3 -lEGL -landroid -llog -lz -lm -ldl -lc++_static -lc++abi
include $(BUILD_SHARED_LIBRARY)
