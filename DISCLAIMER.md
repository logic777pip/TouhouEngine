# 免责声明与版权说明 / Disclaimer

## 中文

1. **非官方项目。** 本应用是非官方、非盈利的技术研究项目，与上海爱丽丝幻乐团（Team Shanghai Alice）、ZUN 及东方 Project 的任何官方主体无关联，也未获其授权或背书。
2. **不包含游戏数据。** 本仓库、公开源码和公开 APK 均不包含、不下载、不分发任何东方 Project 游戏数据、图像、音乐、文本或原版可执行文件（包括但不限于 `th07.dat`、`th08.dat`、`th10.dat`、`thbgm.dat` 及各作 `.exe`）。
3. **用户自备原作。** 使用者必须自行合法持有相应作品，并仅在个人、非商业环境中使用本应用。请勿将游戏数据上传、分享、销售或随安装包二次分发。
4. **数据读取方式。** 文件夹通过 Android Storage Access Framework（SAF）以只读文件描述符直接读取；TH07/TH10 使用 `/proc/self/fd` 符号链接，不复制游戏数据。ZIP 仅在运行期间解包到应用缓存 `session/`，退出游戏或下次启动时删除；应用不会把游戏数据写入长期存储、备份或云同步。
5. **无担保。** 本应用按“现状”提供，不保证与任何特定游戏版本、设备、系统或存档格式完全兼容。使用本应用造成的存档损坏、设备问题或其他损失由使用者自行承担。
6. **代码许可。** 本仓库代码按 GNU General Public License v3.0 or later（GPL-3.0-or-later）提供。上游及第三方组件见 `THIRD_PARTY_NOTICES.md`。
7. **权利通知。** 若权利人认为本仓库的代码、文档或公开包侵犯其权益，请通过仓库 Issue 联系维护者；核实后将删除相关内容。

## English

1. **Unofficial.** This is an unofficial, non-commercial technical project. It is not affiliated with, authorized by, or endorsed by Team Shanghai Alice, ZUN, or any official Touhou Project entity.
2. **No game data.** This repository, its source archives and public APKs contain no Touhou game data, images, music, text, or original executables (including but not limited to `th07.dat`, `th08.dat`, `th10.dat`, `thbgm.dat`, and each game's `.exe`).
3. **Bring your own copy.** You must legally own the relevant game and use this application only for personal, non-commercial purposes. Do not upload, share, sell, or redistribute game data with an APK.
4. **How data is read.** Folders are read read-only through Android Storage Access Framework descriptors; TH07/TH10 expose them through `/proc/self/fd` symlinks without copying. A ZIP is unpacked only into the app cache under `session/` while the game runs and is deleted on exit or the next launch. Game data is never written to long-term storage, backups, or cloud sync.
5. **No warranty.** The application is provided “as is”, without warranty of compatibility with any particular game version, device, OS, or save format. You are responsible for any save loss or other damage.
6. **License.** The code is licensed under GPL-3.0-or-later. See `THIRD_PARTY_NOTICES.md` for upstream and third-party components.
7. **Takedown.** If a rights holder believes this repository’s code, documentation, or public package infringes their rights, please open an issue; verified material will be removed.
