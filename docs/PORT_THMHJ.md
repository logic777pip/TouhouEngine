# 东方慕华祭 / THMHJ 内核适配笔记

目标目录示例：`<东方慕华祭目录>`。

## 已确认的事实

- 可执行文件：`THMHJ.exe`（`OriginalFilename=THMHJ.exe`，`CompanyName=StarX`，FileVersion 1.0.0.0），启动器 `THMHJhp.exe`。
- 运行时：**.NET Framework 4.7.2** + `MonoGame.Framework.dll`。
- Windows 依赖：`SharpDX.Direct3D11.dll`、`SharpDX.DXGI.dll`、`SharpDX.XAudio2.dll`、`SDL2.dll`、`Steamworks.NET.dll`、`steam_api64.dll`、`FFMediaToolkit.dll` / FFmpeg DLL。
- 资源：约 2.0 GB；745 个 `.dat`、1998 个 `.xna`、15 个 `.xnb`，以及 `Content/Data`、`Content/Music`、`Content/Sound`。
- 它不是上海爱丽丝幻乐团（Team Shanghai Alice）的整数作，而是同人作品；运行必须使用用户自己合法持有的副本。

## 为什么不能直接交给现有 Rust 内核

当前 TH08 内核只理解 `PBGZ` / `ZWAV` / ECL / ANM / STD 等 TH08 数据，并通过 Rust 的 wgpu/AAudio 执行 TH08 逻辑。THMHJ 的游戏逻辑在 **C# IL** 中，渲染/音频路径是 **Direct3D 11 / XAudio2 / SDL2**，不能作为 `.dat` 直接挂到 TH08 内核。

## 可行路线

### A. MonoGame Android 原生移植（长期）

需要：

1. 反编译/重编译 `THMHJ.exe` 为 MonoGame Android 工程（或取得作者授权源码）。
2. 用 MonoGame Android 的 OpenGL ES 后端替换 WindowsDX/SharpDX 路径。
3. 替换 `SharpDX.XAudio2`（FAudio/OpenAL）、`Steamworks.NET`（可选成就/统计）、FFmpeg 视频（MediaCodec）。
4. 为 2 GB 资源实现 SAF/VFS 或会话缓存；`.xnb` 需要按 Android 图形格式重新处理。
5. 触控/手柄映射、存档路径、性能与发热测试。

工作量大，且未经授权分发重编译的游戏代码/资源会有版权风险；只适合用户个人、非商业使用或作者授权。

### B. Wine/Box64 兼容后端（推荐用于“跑原版 exe”）

不重写游戏逻辑，运行用户自己的 `THMHJ.exe`：

- ARM64 Wine + Box64（Winlator 同源技术栈）；
- DXVK / wined3d 提供 D3D11；
- FAudio 或 Wine XAudio2 提供音频；
- .NET Framework 4.7.2（Wine Mono 或 wine-mono）；
- Steam API 可 stub/禁用；
- 输入映射到现有触控 overlay；
- 游戏文件通过 SAF fd 或只读路径提供，退出后删除会话副本。

代价：APK 会增加数百 MB，性能低于原生，兼容性需要逐设备测试；核心不是 Rust。好处：不需要重新编译/分发游戏代码，最符合“用户自备原作”的版权策略。

### C. 只做检测/导入（当前状态）

当前版本已加入 THMHJ 识别：`THMHJ.exe` + `THMHJhp.exe` + `MonoGame.Framework.dll` + `custom.ini` → `thmhj`，并在界面显示“需要 MonoGame 兼容后端”。不会把 Windows exe 误当成 TH08 启动。

## 建议

如果目标是“在 Android 上运行用户自己的东方慕华祭”，选 **B**；如果目标是长期、原生、可维护，选 **A**，但需要源码授权或完整重写。当前代码没有捆绑任何 THMHJ 资源。
