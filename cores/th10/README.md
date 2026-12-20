# 東方風神録 ～ Mountain of Faith — Android ネイティブ移植 / Android Port (TH10)

**这是《东方风神录 ～ Mountain of Faith》（东方 Project 第 10 作，TH10，Touhou 10）的 Android 原生移植。**
**This is an unofficial Android native port of Touhou 10: Mountain of Faith (東方風神録 ～ Mountain of Faith).**
**『東方風神録 ～ Mountain of Faith』（東方 Project 第10作・TH10）の Android ネイティブ移植です。**

| 项目 / Item | 内容 |
| --- | --- |
| 名称 / Title | 東方風神録 ～ Mountain of Faith（Touhou 10 / TH10）Android Port |
| 作者 / Author | 本仓库维护者 |
| 包名 / Package | `com.zun.th10` |
| 类型 / Type | 非官方、非盈利的粉丝移植；C++ 原生重写 + SDL2 + OpenGL ES 3，**不是模拟器** |
| 平台 / Platform | Android 8.0+（arm64-v8a） |
| 源码 / Source | https://github.com/logic777pip/TouhouEngine |
| 下载 / Releases | https://github.com/logic777pip/TouhouEngine/releases |

---

## 简体中文

**东方风神录 ～ Mountain of Faith** 是上海爱丽丝幻乐团（Team Shanghai Alice / ZUN）2007 年发行的东方 Project 第 10 作。
本移植是非官方、非盈利的粉丝项目：游戏逻辑用 C++ 重写，画面上用 SDL2 + OpenGL ES 3 原生渲染，
在 Android 上直接运行。包名 `com.zun.th10`，支持 Android 8.0 及以上（arm64-v8a）。

- 源码：<https://github.com/logic777pip/TouhouEngine>
- 下载：<https://github.com/logic777pip/TouhouEngine/releases>

### 安装

1. 安装 APK：`th10-1.0.2-android-apk.apk`（约 14 MB）。
2. 自备正版 1.00a 的 `th10.dat` 与 `thbgm.dat`，用能访问 `Android/data` 的**文件管理器**
   放进应用的私有目录：

   ```
   Android/data/com.zun.th10/files/th10/th10.dat
   Android/data/com.zun.th10/files/th10/thbgm.dat
   ```

3. 打开应用，启动器显示「已找到游戏数据」后点「开始游戏」。

应用**不申请存储权限**，所以不会出现权限弹窗；直接把文件放进上面的目录即可，
不需要放进 `Download/` 之类的公共目录。会用 adb 的话也可以：

```bash
adb push th10.dat thbgm.dat /sdcard/Android/data/com.zun.th10/files/th10/
```

### 特性

- **触控**：任意位置拖动移动（模拟量位移、方向跟手、斜向不减速），按住即射击（松手后 180 ms 尾），
  第二根手指低速，菜单滑动 / 点按 / 双指返回
- **Bomb**：点优势手一侧的黑边（右手右侧 / 左手左侧）
- **惯用手切换**：右手（Esc 左上 / Bomb 右侧）或左手（Esc 右上 / Bomb 左侧），启动器里切换
- **Esc**：细「≡」与圆形「Esc」两个按钮都等同键盘 Esc，Back 键同 Esc；没有退出按钮，回桌面用 Home
- **中文启动器**：数据检查、权限说明、惯用手设置均为简体中文（游戏内文本保持原版日文）
- **字体内置**：公开包自带 `msgothic.ttc`，不依赖系统字体
- **60 fps 固定节奏**：在 90 Hz / 120 Hz 屏幕上请求并锁定 60 Hz

### 操作

| 操作 | 作用 |
| --- | --- |
| 任意位置**拖动** | 自机跟手移动 |
| 按住 | 射击 |
| **第二根手指**按住 | 低速（Focus） |
| 点**优势手一侧黑边** | 放 Bomb |
| **≡** 或圆形 **Esc** | 暂停 / 返回 / 取消 |
| 菜单滑动 / 点按 / 双指点击 | 移动光标 / 确认 / 返回 |
| 对话 | 点按推进，按住 0.5 秒跳过 |

键盘：方向键移动，`Z` 射击，`X` Bomb，`Shift` 低速，`Esc` 暂停。

### 构建

- 原生层：`ndk-build`（SDL2 2.32.10 + FreeType 2.15.0 + 游戏 + host）→ `libmain.so`
- 打包：Gradle 9.8.2 + AGP 9.4.1 + JDK 17，NDK r27b，minSdk 26 / target 36，arm64-v8a
- 当前版本 [v1.1.0](https://github.com/logic777pip/TouhouEngine/releases/tag/v1.1.0)
- 公开包只内置字体（约 14 MB）；另有内置全部数据的 `-full` 自用包（约 425 MB），不对外提供

### 性能与已知问题

目标是稳定 60 fps（请求 60 Hz 模式 + 最近 tick 累加 + 每帧最多补 2 tick），在 Android 16 真机上可以跑满。
在 GPU 较弱的机器（如 Mali-G57 设备）上，画面特效密集时会掉帧（boss 光轮、符卡演出、
自机死亡闪烁、敌机受击闪烁等）。已定位为**渲染提交开销**：同一场景关掉 GL 提交后 `step` 从约 20 ms
降到约 2 ms，游戏逻辑本身只占 2–3 ms；draw call 从 ~30 涨到 ~110 时帧率从 60 掉到 12–15。
**1.1.0 已把这条修掉**：整帧的顶点数据只上传一次、draw 命令排队回放，每帧缓冲上传从 36–75 次降到 1 次，提交耗时从 15–25 ms 降到 2–3 ms，特效场景在 Adreno 740 上稳定 60 fps。1.0.6a 的 uniform 打包（调用约减 30%）和 1.0.6b 的顶点环形缓冲（更慢，已回退）是这之前的两次尝试。

运行时诊断：日志在 `Android/data/com.zun.th10/files/th10-save/th10-android.log`，每 600 帧或 5 秒一行。

### 已验证设备

| 设备 | 系统 | 结果 |
| --- | --- | --- |
| Android 16 真机（120 Hz） | Android 16，120 Hz 面板 | 60 fps、触控与黑边拖动、左右手 Bomb、Esc/Back、存档、BGM 正常 |
| Android 14 真机（90 Hz） | Android 14，90 Hz 面板 | 轻场景 60 fps；特效密集场景掉帧 |

### 版本历史

| 版本 | 内容 |
| --- | --- |
| `1.0.0` | 首个可运行版本 |
| `1.0.1` | 60 fps 节奏修正、Back 键映射 Esc、启动自检 |
| [`1.0.2`](https://github.com/logic777pip/TouhouEngine/releases/tag/v1.0.2) | 圆形「Esc」按钮、拖进黑边修复、Bomb 与惯用手、公开包 / `-full` 分包（当前发布版） |
| `1.0.5` | 恢复 1.0.3 的节奏策略，加入逐帧诊断 |
| `1.0.6a` | 矩阵 / 向量打包上传（实验） |
| **`1.1.0`** | 整帧一次顶点上传（draw 命令队列）、作弊移动开关、回放改 .rpyv 旁挂 |
| `1.0.6b` | 顶点环形缓冲（实验，已回退） |

---

## English

**Touhou 10: Mountain of Faith** is the 10th Touhou Project game, released in 2007 by Team Shanghai Alice / ZUN.
This is an unofficial, non-commercial fan port: the game logic is rewritten in C++ and rendered natively with
SDL2 + OpenGL ES 3, running directly on Android. Package name `com.zun.th10`, Android 8.0+ (arm64-v8a).

- Source: <https://github.com/logic777pip/TouhouEngine>
- Downloads: <https://github.com/logic777pip/TouhouEngine/releases>

### Install

1. Install `th10-1.0.2-android-apk.apk` (about 14 MB).
2. Take `th10.dat` and `thbgm.dat` from your own copy of the 1.00a release and copy them into the app's
   private folder with a **file manager** that can reach `Android/data`:

   ```
   Android/data/com.zun.th10/files/th10/th10.dat
   Android/data/com.zun.th10/files/th10/thbgm.dat
   ```

3. Launch the app; press **Start** once the launcher reports that the data was found.

The app **does not request storage permission**, so no permission dialog ever appears; putting the files in
the folder above is all that is needed — a public folder such as `Download/` is not used. With adb:

```bash
adb push th10.dat thbgm.dat /sdcard/Android/data/com.zun.th10/files/th10/
```

### Features

- **Touch**: drag anywhere to move (analog, follows the finger, no diagonal slowdown), hold to shoot
  (180 ms tail after release), a second finger for focus, swipe / tap / two-finger-tap in menus
- **Bomb**: tap the black bar on your dominant-hand side (right for right-handed, left for left-handed)
- **Handedness**: right-handed (Esc top-left, bomb on the right) or left-handed (Esc top-right, bomb on the
  left), switchable in the launcher
- **Esc**: the thin `≡` button and the round `Esc` button both send Escape; Back key does the same.
  There is no quit button — leave with Home
- **Chinese launcher**: data check, permission notes and the handedness switch are in Simplified Chinese
  (in-game text stays Japanese)
- **Bundled font**: the public build ships `msgothic.ttc`, no system font required
- **Fixed 60 fps**: a 60 Hz mode is requested on 90 Hz / 120 Hz panels

### Controls

| Input | Action |
| --- | --- |
| Drag anywhere | Move |
| Hold | Shoot |
| Second finger | Focus (slow) |
| Tap the dominant-hand black bar | Bomb |
| `≡` or round `Esc` | Pause / back / cancel |
| Menu: swipe / tap / two-finger tap | Move cursor / confirm / back |
| Dialogue: tap / hold 0.5 s | Advance / skip |

Keyboard: arrows to move, `Z` shoot, `X` bomb, `Shift` focus, `Esc` pause.

### Build

- Native: `ndk-build` (SDL2 2.32.10 + FreeType 2.15.0 + game + host) → `libmain.so`
- Packaging: Gradle 9.8.2 + AGP 9.4.1 + JDK 17, NDK r27b, minSdk 26 / target 36, arm64-v8a
- Current release: [v1.1.0](https://github.com/logic777pip/TouhouEngine/releases/tag/v1.1.0)
- The public build bundles only the font (about 14 MB); a private `-full` build with all data
  (about 425 MB) is not distributed

### Performance and known issues

The target is a steady 60 fps (60 Hz mode request, nearest-tick accumulator, at most two ticks per frame),
which holds on an Android 16 device. On weaker GPUs (e.g. Mali-G57 devices) the frame rate drops in
effect-heavy scenes (boss light wheels, spell card effects, player death flash, enemy hit flash).
Measurements show this is **draw submission cost**: with GL submission disabled the same scene drops from
about 20 ms to about 2 ms per frame while the game logic itself needs 2–3 ms, and going from ~30 to ~110 draw
calls per frame takes the frame rate from 60 to 12–15. **1.1.0 fixes this**: the frame's vertex data is uploaded once and the draw commands are replayed in order - buffer uploads drop from 36-75 to 1 per frame and submission time from 15-25 ms to 2-3 ms, holding 60 fps in effect scenes on an Adreno 740. 1.0.6a packed uniforms (about 30 % fewer calls, no
visible change); 1.0.6b tried a vertex ring buffer (slower on that device, reverted).

Runtime diagnostics live in `Android/data/com.zun.th10/files/th10-save/th10-android.log`, one line every
600 frames or 5 seconds.

### Verified devices

| Device | OS | Result |
| --- | --- | --- |
| Android 16 device (120 Hz) | Android 16, 120 Hz panel | 60 fps, touch and bar dragging, left/right bomb, Esc/Back, saves, BGM |
| Android 14 device (90 Hz) | Android 14, 90 Hz panel | 60 fps in light scenes; drops in effect-heavy scenes |

### Changelog

| Version | Notes |
| --- | --- |
| `1.0.0` | First playable build |
| `1.0.1` | 60 fps pacing fix, Back key mapped to Esc, startup diagnostics |
| [`1.0.2`](https://github.com/logic777pip/TouhouEngine/releases/tag/v1.0.2) | Round Esc button, drag-into-bar fix, bomb and handedness, public / `-full` split (current release) |
| `1.0.5` | Restored the 1.0.3 pacing strategy, per-frame diagnostics |
| `1.0.6a` | Packed matrix / vector uploads (experimental) |
| **`1.1.0`** | One vertex upload per frame (draw command queue), cheat-move option, .rpyv replay sidecar |
| `1.0.6b` | Vertex ring buffer (experimental, reverted) |

---

## 日本語

『**東方風神録 ～ Mountain of Faith**』は、2007 年に上海アリス幻樂団（Team Shanghai Alice / ZUN）が発表した
東方 Project 第10作です。本プロジェクトは非公式・非営利のファンポートで、ゲームロジックを C++ で書き直し、
SDL2 + OpenGL ES 3 でネイティブに描画して Android 上で直接動作します。パッケージ名は `com.zun.th10`、
Android 8.0 以上（arm64-v8a）に対応しています。

- ソース: <https://github.com/logic777pip/TouhouEngine>
- ダウンロード: <https://github.com/logic777pip/TouhouEngine/releases>

### インストール

1. `th10-1.0.2-android-apk.apk`（約 14 MB）をインストールします。
2. 正規品 1.00a の `th10.dat` と `thbgm.dat` を用意し、`Android/data` にアクセスできる
   **ファイルマネージャー**でアプリのプライベートフォルダへコピーします:

   ```
   Android/data/com.zun.th10/files/th10/th10.dat
   Android/data/com.zun.th10/files/th10/thbgm.dat
   ```

3. アプリを起動し、ランチャーに「ゲームデータが見つかりました」と表示されたら「開始」を押します。

本アプリは**ストレージ権限を要求しません**。そのため権限ダイアログは表示されず、上記フォルダへ直接
コピーするだけで動作します（`Download/` などの公開フォルダは使用しません）。adb を使う場合:

```bash
adb push th10.dat thbgm.dat /sdcard/Android/data/com.zun.th10/files/th10/
```

### 特徴

- **タッチ操作**: 画面のどこでもドラッグで移動（アナログ・指に追従・斜めも減速しない）、押し続けで射撃
  （離してから 180 ms 継続）、2本目の指で低速、メニューはスワイプ / タップ / 2本指タップ
- **ボム**: 利き手側の黒帯をタップ（右利きは右、左利きは左）
- **利き手切り替え**: 右利き（Esc 左上・ボム右）／左利き（Esc 右上・ボム左）をランチャーで切り替え
- **Esc**: 「≡」ボタンと円形の「Esc」ボタンはどちらも Esc と同じ。戻るキーも Esc。
  終了ボタンはありません（ホームで抜けます）
- **中国語ランチャー**: データ確認・権限の説明・利き手設定は簡体字中国語（ゲーム内テキストは日本語のまま）
- **フォント同梱**: 公開版には `msgothic.ttc` が入っており、システムフォント不要
- **60 fps 固定**: 90 Hz / 120 Hz の画面では 60 Hz モードを要求します

### 操作

| 操作 | 動作 |
| --- | --- |
| 任意の場所をドラッグ | 移動 |
| 押し続ける | 射撃 |
| 2本目の指 | 低速（集中） |
| 利き手側の黒帯をタップ | ボム |
| `≡` または円形 `Esc` | ポーズ / 戻る / キャンセル |
| メニュー: スワイプ / タップ / 2本指タップ | カーソル / 決定 / 戻る |
| 会話: タップ / 0.5 秒押し | 進める / スキップ |

キーボード: 矢印キーで移動、`Z` 射撃、`X` ボム、`Shift` 低速、`Esc` ポーズ。

### ビルド

- ネイティブ層: `ndk-build`（SDL2 2.32.10 + FreeType 2.15.0 + ゲーム + host）→ `libmain.so`
- パッケージング: Gradle 9.8.2 + AGP 9.4.1 + JDK 17、NDK r27b、minSdk 26 / target 36、arm64-v8a
- 現行リリース: [v1.1.0](https://github.com/logic777pip/TouhouEngine/releases/tag/v1.1.0)
- 公開版はフォントのみ同梱（約 14 MB）。全データを同梱した `-full` 版（約 425 MB）は配布していません

### 性能と既知の問題

目標は 60 fps 固定（60 Hz モード要求、最近 tick 累積、1 フレーム最大 2 tick）で、Android 16 実機では
安定します。GPU が弱い端末（Mali-G57 搭載端末など）では、エフェクトが多い場面
（ボスの光輪、スペルカード演出、自機の死亡フラッシュ、敵の被弾フラッシュなど）でフレームレートが
低下します。計測の結果、原因は**描画コマンドの送信コスト**です: GL 送信を止めると同シーンで
1 フレームの `step` が約 20 ms から約 2 ms に下がり、ゲームロジック自体は 2–3 ms しか使いません。
draw call が ~30 から ~110 に増えると 60 fps が 12–15 fps まで落ちます。**1.1.0 で解消済み**: フレームの頂点データを 1 回だけアップロードし、描画コマンドを順に再生する方式に変更（バッファ転送 36–75 回 → 1 回、送信 15–25 ms → 2–3 ms、Adreno 740 ではエフェクト多用時も 60 fps）。1.0.6a で uniform の
パッキング（呼び出し約 30 % 削減、フレーム時間はほぼ変化なし）、1.0.6b で頂点リングバッファ
（この端末では遅くなったため撤回）を試しました。

実行時ログ: `Android/data/com.zun.th10/files/th10-save/th10-android.log`（600 フレームまたは 5 秒ごとに 1 行）。

### 動作確認済み端末

| 端末 | OS | 結果 |
| --- | --- | --- |
| Android 16 実機（120 Hz） | Android 16、120 Hz パネル | 60 fps、タッチ・黒帯ドラッグ、左右ボム、Esc/戻る、セーブ、BGM |
| Android 14 実機（90 Hz） | Android 14、90 Hz パネル | 軽い場面では 60 fps、エフェクトが多い場面では低下 |

### 更新履歴

| バージョン | 内容 |
| --- | --- |
| `1.0.0` | 最初の動作版 |
| `1.0.1` | 60 fps ペーシング修正、戻るキーを Esc に、起動時診断 |
| [`1.0.2`](https://github.com/logic777pip/TouhouEngine/releases/tag/v1.0.2) | 円形「Esc」ボタン、黒帯ドラッグ修正、ボムと利き手、公開版 / `-full` 版の分離（現行リリース） |
| `1.0.5` | 1.0.3 のペーシング方式に戻し、フレーム診断を追加 |
| `1.0.6a` | 行列・ベクトルのパッキング（実験） |
| **`1.1.0`** | 1 フレーム 1 回の頂点アップロード（描画コマンドキュー）、チート移動、.rpyv サイドカー |
| `1.0.6b` | 頂点リングバッファ（実験、撤回） |

---

## 免责声明 / Disclaimer / 免責事項

**中文**：本项目为非官方、非盈利的技术研究项目，与上海爱丽丝幻乐团及 ZUN 无任何关联。
《东方风神录 ～ Mountain of Faith.》的著作权归上海爱丽丝幻乐团及 ZUN 所有。
本仓库与公开 APK 均不包含任何原版游戏数据，使用者需自行合法持有原作。

**English**: This is an unofficial, non-commercial fan project, not affiliated with Team Shanghai
Alice or ZUN. Touhou 10 and all game assets belong to Team Shanghai Alice. Neither this repository
nor its public APKs contain any game data; users must own a legitimate copy of the original game.

**日本語**：本プロジェクトは非公式・非営利の技術研究プロジェクトであり、上海アリス幻樂団および
ZUN とは一切関係ありません。『東方風神録 ～ Mountain of Faith.』の著作権は上海アリス幻樂団に
帰属します。本リポジトリと公開 APK にはゲームデータを含みません。利用者は正規品を自身で
用意する必要があります。

## 许可与致谢 / License & Credits / ライセンスと謝辞

**中文**：代码以 MIT 许可提供。游戏逻辑重写来自 YomotsuHisami / Ritosa2333 的 th10，
`saekaze/th10-switch` 的 Switch 专属文件为 CC0 1.0，本 Android 后端同样以 MIT 提供。
依赖：SDL2（zlib）、FreeType（FTL / GPLv2 双许可）、miniaudio / stb（public domain / MIT-0）。
游戏文本与素材版权归上海爱丽丝幻乐团 / ZUN。上游 Switch 版说明保留在
[README-switch.md](README-switch.md)。

**English**: Code is MIT licensed. The rewritten game logic comes from YomotsuHisami / Ritosa2333's
th10; the Switch-only files of `saekaze/th10-switch` are CC0 1.0, and this Android backend is MIT as
well. Dependencies: SDL2 (zlib), FreeType (FTL / GPLv2), miniaudio / stb (public domain / MIT-0).
Game text and assets are © Team Shanghai Alice / ZUN. The upstream Switch README is kept in
[README-switch.md](README-switch.md).

**日本語**：コードは MIT ライセンスです。ゲームロジックの書き直しは YomotsuHisami / Ritosa2333 の
th10 に由来し、`saekaze/th10-switch` の Switch 専用ファイルは CC0 1.0、本 Android バックエンドも
MIT で提供します。依存: SDL2（zlib）、FreeType（FTL / GPLv2）、miniaudio / stb（public domain / MIT-0）。
ゲームテキストと素材の著作権は上海アリス幻樂団 / ZUN に帰属します。上流 Switch 版の README は
[README-switch.md](README-switch.md) に残しています。
