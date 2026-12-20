# 第 1/2 代内核接入状态

本文件只记录代码状态，不包含游戏数据。

## 已接入

| 作品 | 平台层 | 数据入口 | 进程 |
| --- | --- | --- | --- |
| TH06 东方红魔乡 | SDL2 + OpenGL ES 3（`cores/th06`） | `TOUHOU_DATA_DIR`；`th06_*.DAT` + `BGM/*.ogg` | `:th06` |
| TH07 东方妖妖梦 | SDL3 + OpenGL ES（`cores/th07`） | `TOUHOU_DATA_DIR`；`th07.dat` + `thbgm.dat` | `:th07` |
| TH08 东方永夜抄 | Rust + wgpu（现有工程） | SAF fd / ZIP 会话缓存 | `:game` |
| TH09 东方花映塚 | SDL2 + OpenGL ES 3（`cores/th09`） | `TOUHOU_DATA_DIR`；`th09c.dat`→`th09.dat` + `thbgm.dat` | `:th09` |
| TH10 东方风神录 | SDL2 + OpenGL ES 3（`cores/th10`） | `TOUHOU_DATA_DIR`；`th10c.dat`→`th10.dat` + `thbgm.dat` | `:th10` |
| TH11 东方地灵殿 | SDL2 + OpenGL ES 3（`cores/th11`） | `TOUHOU_DATA_DIR`；`th11c.dat`→`th11.dat` + `thbgm.dat` | `:th11` |

六个内核共用一个 APK。TH07 使用 SDL3 的 `org.libsdl.app`；TH06/TH09/TH10/TH11
共用已改名为 `com.zun.th10.sdl` 的 SDL2 Java/JNI glue，并分别运行在独立进程，
避免两套 SDL 的全局状态冲突。TH08 仍使用 Rust/wgpu 的 `:game` 进程。

`CoreSession` 负责把用户选择的文件夹或 ZIP 变成 `cache/session/<core>` 会话：
文件夹按需复制核心实际读取的文件，ZIP 由 Rust 按中央目录解包（ZIP64 与
data descriptor 均可处理），退出时删除会话；下次启动还会清扫上次异常退出
留下的旧会话。汉化数据优先：

- TH06：`th06c_*.DAT` 优先，映射为 `th06_*.DAT`；`BGM/*.ogg` 原样保留。
  解包后还会把 `th06_*.DAT` 中的启动资源提取为本次会话的 `data/` 松文件，
  作为 PBG3 直接读取失败时的回退（会话结束即删除）。
- TH09/TH10/TH11：`thNNc.dat` 优先，映射为 `thNN.dat`。
- TH07/TH08：`thNN.dat` 优先；同名大小写变体（如 `Th07.dat`）作为回退。

## 平台说明

- **TH06**：`cores/th06` 使用 `CNTianQi233/th06-sdl2` 的 Android 平台层与触控；
  SDL2_image 由内置 stb_image 兼容层提供；SDL_mixer 兼容层支持 WAV/OGG
  效果音与 BGM，MIDI/SoundFont 不输出。
- **TH09/TH11**：使用 `saekaze/th09-switch`、`saekaze/th11-switch` 的
  portable SDL2/GLES3 渲染与触控代码，Android 只替换平台路径和字体回退。
- **TH07/TH10**：沿用之前的 SDL3/SDL2 平台层；TH07 的 PBG4/LZSS 归档解析未改动。
- **统一控件**：`com.touhou.engine.GameControls` 为 TH06/07/08/09/10/11 提供相同
  `ESC` / `FIRE` / `BOMB` / `FOCUS` 位置；SDL 内核直接调用 `onNativeKeyDown/Up`。
  TH09/TH11 保留单指按住开火、双指按住低速的手势，并增加 60 Hz 循环上限。

## 仍需真机验证

当前环境没有 Android 真机或模拟器，无法执行安装后的 GL/音频/触控回归。
首次真机测试建议分别抓取：

```text
adb logcat -s th06
adb logcat -s th07
adb logcat -s th09
adb logcat -s th10
adb logcat -s th11
adb logcat -s SDL
```

## 未接入

- TH12–TH19、THMHJ（MonoGame）仍只有检测；启动器会明确显示“待加入”。
- TH01–TH05（PC-98）需要独立的 PC-98 核心。
