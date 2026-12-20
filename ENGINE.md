# 东方引擎 / Touhou Engine

Rust + Android 的东方整数作引擎宿主。当前版本接入 **TH06、TH07、TH08、TH09、TH10、TH11** 六个原生运行内核（TH06/TH09/TH10/TH11 为 C++/SDL2，TH07 为 C++/SDL3，TH08 为 Rust），并对 **TH01–TH19** 做自动识别；其余作品按“逐作原生内核”的路线后续加入。

## 已实现

- **自动检测**：按 `thNN.dat` / `thNN.exe` / PC-98 磁盘镜像和文件头（`PBGZ`、`PBG3`、`PBG4`、`MZ`、`ZWAV`）识别 TH01–TH19，输出置信度和证据。
- **两种导入**：
  - **文件夹**：Android SAF `OpenDocumentTree`，只读文件描述符，**零拷贝**。
  - **ZIP**：ZIP 描述符交给 Rust，运行期解包到 `cache/session/`，退出或下次启动删除。
- **六个原生运行内核**：
  - **TH06**：SDL2 + OpenGL ES 3 平台层与触控，独立 `:th06` 进程。
  - **TH07**：上游 SDL3 + OpenGL ES 移植，独立 `:th07` 进程。
  - **TH08**：上游 Rust 净室重写（wgpu 渲染、AAudio、触控、60 fps 锁定），独立 `:game` 进程。
  - **TH09**：SDL2 + OpenGL ES 3 移植，独立 `:th09` 进程。
  - **TH10**：SDL2 + OpenGL ES 3 移植，独立 `:th10` 进程。
  - **TH11**：SDL2 + OpenGL ES 3 移植，独立 `:th11` 进程。
- **版权保护**：公开包不含游戏数据；文件夹与 ZIP 都只把核心实际读取的文件放入 `cache/session/` 会话目录，退出即删；首次启动强制显示免责声明。
- **通用启动器**：Compose 界面显示识别结果、运行内核状态和“开始游戏”；TH08 高级设置仍可进入。

## 支持矩阵

| 作品 | 检测 | 运行 |
| --- | --- | --- |
| TH06 东方红魔乡 1.02h | ✅ | ✅ 原生 C++/SDL2（音频为静音 shim） |
| TH07 东方妖妖梦 1.00a/1.00b | ✅ | ✅ 原生 C++/SDL3 |
| TH08 东方永夜抄 1.00d | ✅ | ✅ 原生 Rust |
| TH09 东方花映塚 1.50a | ✅ | ✅ 原生 C++/SDL2 |
| TH10 东方风神录 1.00a | ✅ | ✅ 原生 C++/SDL2 |
| TH11 东方地灵殿 1.00a | ✅ | ✅ 原生 C++/SDL2 |
| 东方慕华祭 THMHJ（MonoGame/.NET） | ✅ | ⏳ 需 MonoGame/Wine 兼容后端 |
| TH01–TH05（PC-98） | ✅ | ⏳ 需 PC-98 核心 |
| TH12–TH19 | ✅ | ⏳ 需逐作原生核心 |

> “整数作”不包含 TH06.5、TH07.5、TH10.5、TH12.5、TH14.3、TH15.5、TH16.5、TH17.5、TH18.5 等小数点作。

## 数据与版权策略

- 不把 `th08.dat` / `thbgm.dat` / `th08.exe` 放入 APK 或仓库。
- 文件夹：`FdSource` 直接对 `th08.dat`、`thbgm.dat` 做 `pread`；`th08.dat` 载入内存（约 46 MB），BGM 按范围流式读取。
- ZIP：`ZipSource` 只在 `cache/session/` 解包；`SessionDir` 在 `Drop` 时删除，`android_main` 启动时再次清扫上次异常退出留下的文件。
- 存档、设置、回放仍写入应用私有目录（用户生成内容，不属于游戏数据）。

## 代码结构

```text
crates/touhou-engine/       通用检测（纯 Rust，可在桌面测试）
src/enginebridge.rs         Android JNI：文件夹/ ZIP 检测
src/sources.rs              FdSource、ZipSource、SessionDir、Intent 读取
android/.../CoreSession.java           三个内核共用的会话/环境准备
android/.../EngineLauncherActivity.kt  通用导入/检测界面
android/.../GameActivity.kt            TH08：在 :game 进程打开 SAF fd
cores/th06/                 TH06 SDL2 内核与 Android 入口
cores/th07/                 TH07 SDL3 内核与 Android 入口
cores/th09/                 TH09 SDL2 内核与 Android 入口
cores/th10/                 TH10 SDL2 内核与 Android 入口
cores/th11/                 TH11 SDL2 内核与 Android 入口
android/app/src/main/jni/   六个内核的 ndk-build 入口
```

## 构建（Windows）

要求：Rust 1.98+（`rustup target add aarch64-linux-android`）、Android SDK 36、NDK r27b、JDK 17、Gradle 9.8.2。

```powershell
$env:ANDROID_HOME = "$env:LOCALAPPDATA\Android\Sdk"
$env:ANDROID_NDK_HOME = "$env:ANDROID_HOME\ndk\27.1.12297006"
$env:JAVA_HOME = "C:\jdk17"
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:JAVA_HOME\bin;$env:PATH"

# AGP also accepts ANDROID_HOME; local.properties is the most reliable on Windows.
Copy-Item android\local.properties.example android\local.properties
# edit sdk.dir / ndk.dir in android\local.properties if your paths differ

gradle.bat -p android assembleRelease `
  -Pth08.abis=arm64-v8a -Pth08.minSdk=26 -Pth08.profile=release `
  -Pth08.channel=release -Pth08.minify=false `
  -Pth08.versionName=0.4.2 -Pth08.versionCode=9 `
  -Pth08.schemaFile=tools/android/settings_schema.json
```

公开包不包含游戏数据，也不会把游戏数据打进 APK。`cores/th07/vendored`（SDL3、SDL3_image、SDL3_ttf）与 `cores/th10/third_party`（SDL2、FreeType）是构建输入，不包含任何东方游戏数据；可用 `tools/cores/fetch-deps.ps1` 重新拉取，然后用 `tools/cores/prepare-sdl2-java.ps1` 重新生成 TH10 的 `com.zun.th10.sdl` Java/JNI 隔离层。

## 本地验证

```powershell
cargo test -p touhou-engine
cargo run -q -p touhou-engine --bin detect -- "<游戏目录>"
cargo run -q --example detect_zip -- path\to\th08-test.zip
```

实测结果（本次交付）：

- 文件夹检测：`th08`，置信度 95，证据 `th08.dat: PBGZ`、`th08.exe: PE/MZ`、`thbgm.dat: ZWAV`，`can_play=true`。
- TH07 真实数据（`<游戏目录>` 解包后的汉化版）：`th07`，置信度 95，`th07.dat: PBG4`、`th07.exe: PE/MZ`、`thbgm.dat: ZWAV`，`can_play=true`。
- TH10 真实数据（`<游戏目录>` 解包后的汉化版）：`th10`，置信度 95，`th10.exe: PE/MZ`、`thbgm.dat: ZWAV`，`can_play=true`。
- ZIP 检测：TH08 合成最小 ZIP 通过；TH07/TH10 ZIP 由 Rust 检测路径按 basename 读取（不落盘）。
- 东方慕华祭（`<东方慕华祭目录>`）检测：`thmhj`，置信度 100，证据 `THMHJ.exe: PE/MZ`、`THMHJhp.exe: PE/MZ`、`MonoGame.Framework.dll: .NET/MonoGame runtime`、`custom.ini`；`can_play=false`，需 MonoGame/Wine 后端。
- `cargo test -p touhou-engine`：12/12 通过（含 TH06/TH07/TH09/TH10/TH11 的 `runtime=native` 与汉化数据断言）。
- `cargo test -p th08-formats`（`TH08_DIR` 指向该文件夹）：42/43 通过。唯一失败是 `msg::tests::all_msg_ops_decode`，因为该文件夹是汉化版，`th08.dat` 的 `msg` 文本被修改；这不是运行内核或格式解析崩溃。
- 桌面内核 `th08.exe --stage 1 --shot 240` 使用该文件夹成功渲染 Stage 1 并写出 320×240 截图，说明 `th08.dat` / `thbgm.dat` 的真实数据路径可用。
- `libth06main.so`、`libth07main.so`、`libth09main.so`、`libth10main.so`、`libth11main.so`、`libSDL2.so`、`libSDL3*.so` 已用 NDK r27b 构建并打包；`SDL_main`、Rust ZIP JNI（`detectFolder` / `detectZip` / `extractZip`）符号已核对。
- Android APK 已构建并校验签名；由于当前没有连接 Android 真机/模拟器，未做安装运行验证。请在 arm64-v8a 真机上完成最终触控/音频测试。
- 六个内核在同一个 APK 内，但分别运行在 `:th06`、`:th07`、`:game`、`:th09`、`:th10`、`:th11` 进程；TH07 使用 SDL3，其余 C++ 内核使用 SDL2，进程隔离避免两套 SDL 的全局状态冲突。

### 0.4.2 真机反馈修复

- TH06：去掉覆盖全屏的透明控制容器，只保留按钮自身范围，恢复 SDL Surface 的触控；关闭触摸鼠标合成，避免 ImGui 的 `WantCaptureMouse` 吞掉手指事件。
- TH06：用本地 SDL_mixer 兼容层替换静音 shim，支持 WAV/OGG 解码、效果音通道混音和 BGM `Mix_HookMusic`。
- TH07：结果界面注册失败/活动运行期间收到退出请求时不再结束 Activity，改为回到标题菜单；修复自机死亡后自动退出。
- TH09/TH11：Android 取消 compositor 的额外 swap 排队，主循环固定 60 Hz；TH11 始终保持 `GL_NEAREST` 放大并限制每帧一个模拟步，避免卡顿雪崩。
- 启动器：导入界面内容放入半透明浅色面板，保证可读性。

### 0.4.1 真机反馈修复

- TH07：SDL3 Java glue 的版本常量从 3.4.12 对齐到运行库 3.4.22，修复 `SDL C/Java version mismatch`。
- TH06：PBG3 打开增加绝对路径 stdio 回退；归档未命中时按 `data/<basename>` 读取松文件。ZIP/文件夹导入后会从 `th06_*.DAT` 中提取启动资源到本次会话缓存，因此汉化版缺 `data/` 目录时仍能加载 `text.anm`、`th06logo.jpg` 与 WAV。
- 横屏：所有 SDL 内核覆盖 `setOrientationBis`，只请求 `sensorLandscape`，避免 SDL 按竖屏 surface 尺寸反向锁定 Activity；同时请求 60 Hz 显示模式。
- 统一控件：TH06/07/08/09/10/11 共用 `com.touhou.engine.GameControls`，固定 `ESC`、`FIRE`、`BOMB`、`FOCUS`；按键直接调用 SDL 的 `onNativeKeyDown/Up`，TH08 回退到 Activity 事件注入。
- TH09/TH11：单指按住即开火、双指按住低速；新增循环 60 Hz 上限，避免 compositor 不提供 vsync 时高刷/卡顿。
- 会话缓存：配置变化导致 Activity 重建时不再删除会话；只有真正结束游戏才清理。

## 构建产物

- `dist/TouhouEngine-0.4.2-arm64.apk`
- 大小：44,671,282 B
- SHA-256：`E760A27269F2C485E78E00367EC6EA337707A13A1C34ECCB68123A39A686A8DA`
- `dist/TouhouEngine-0.4.2-source.zip`（源码与 `cores` 依赖；校验和见 `dist/SHA256SUMS.txt`）
- 包名：`com.touhou.engine`，minSdk 26，targetSdk 36，arm64-v8a
- APK 内含 `libth06main.so`、`libth07main.so`、`libth08.so`、`libth09main.so`、`libth10main.so`、`libth11main.so`、`libSDL2.so`、`libSDL3.so`、`libSDL3_image.so`、`libSDL3_ttf.so`、Compose 运行时和 `settings_schema.json`；不含任何 `thNN*.dat`、`thbgm.dat`、`BGM/*.ogg`、各作 `.exe` 或游戏素材。
- 权限：无存储权限、无网络权限；游戏数据只通过 SAF 读取。
- 签名：本地调试密钥（`CN=th08 debug`），仅用于安装测试；正式分发请换用你自己的 keystore。

## 已知限制

- TH12–TH19 的运行内核尚未内置；界面会明确显示“待加入”，不会假装可运行。第 1/2 代接入状态见 `docs/PORT_CORES.md`。
- TH06 使用内置 SDL_mixer 兼容层：WAV/OGG 音效和 BGM 可用；MIDI/SoundFont 仍不输出。
- TH06/TH07/TH09/TH10/TH11 的 ZIP 首次启动需要解包约 300–700 MB 的 `.dat`/`thbgm.dat`，耗时取决于手机存储；解包期间请保持应用在前台。文件夹来源也只复制核心实际读取的文件，不会复制 `.exe` 或说明文档。
- TH07 需要 `msgothic.ttc`；没有时使用 Android 系统 CJK 字体（`NotoSansCJK-Regular.ttc`）的符号链接，个别设备的字体索引可能不同。
- 仅构建并验证 `arm64-v8a`；x86_64 模拟器未验证。
- 文件夹选择使用 SAF；部分文件管理器返回的树 URI 可能不包含子文件，此时请改用 ZIP。
- 没有真机/模拟器，未做安装后的 GL/音频/触控运行验证；首次真机测试请重点看 `logcat -s th06`、`logcat -s th07`、`logcat -s th09`、`logcat -s th10`、`logcat -s th11`、`logcat -s SDL`。
