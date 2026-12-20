# TouhouEngine v0.4.2

东方引擎（TouhouEngine）Android 原生移植整合包：同一 APK 内含 TH06、TH07、TH08、TH09、TH10、TH11
六个原生运行内核（arm64-v8a，Android 8.0+）。非官方项目，GPL-3.0-or-later，公开包不含任何游戏数据。

## 下载

- `TouhouEngine-0.4.2-arm64.apk`（44,671,282 B，**不含游戏数据**）
  - SHA256：`E760A27269F2C485E78E00367EC6EA337707A13A1C34ECCB68123A39A686A8DA`
- `SHA256SUMS`

## 安装

1. 自备正版游戏数据（各作的 `thNN.dat`、`thbgm.dat` 等）；公开包不含游戏数据，也不会自动申请存储权限。
2. 安装 APK（需要 Android 8.0+，arm64-v8a）。
3. 打开启动器，选择「导入文件夹」或「选择 ZIP」；启动器会自动识别作品并给出可用的运行内核。
4. 文件夹通过 SAF 只读访问，ZIP 仅在运行期间解包到应用缓存 `session/`，退出后删除。

## 本版内容

- **TH06**：去掉覆盖全屏的透明控制容器，只保留按钮自身范围，恢复 SDL Surface 的触控；关闭触摸鼠标合成，避免 ImGui 的 `WantCaptureMouse` 吞掉手指事件。
- **TH06**：用本地 SDL_mixer 兼容层替换静音 shim，支持 WAV/OGG 解码、效果音通道混音和 BGM `Mix_HookMusic`。
- **TH07**：结果界面注册失败或活动运行期间收到退出请求时不再结束 Activity，改为回到标题菜单；修复自机死亡后自动退出。
- **TH09/TH11**：Android 取消 compositor 的额外 swap 排队，主循环固定 60 Hz；TH11 始终保持 `GL_NEAREST` 放大并限制每帧一个模拟步，避免卡顿雪崩。
- **启动器**：导入界面内容放入半透明浅色面板，保证可读性。
- 六个内核分别运行在独立进程（`:th06`、`:th07`、`:game`、`:th09`、`:th10`、`:th11`），避免 SDL2 与 SDL3 的全局状态冲突。

## 已知限制

- 仅构建并验证 `arm64-v8a`；x86_64 模拟器未验证。
- TH12–TH19 的运行内核尚未内置，启动器会显示「待加入」。
- TH06 的 MIDI/SoundFont 不输出；TH07 需要 `msgothic.ttc` 或系统 CJK 字体。
- 未连接真机或模拟器，未做安装后的 GL/音频/触控运行验证。

请勿分发游戏数据文件。详见仓库的 `README.md`、`ENGINE.md` 与 `DISCLAIMER.md`。
