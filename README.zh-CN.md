# Genshin Uncap

[English](README.md) · [简体中文](README.zh-CN.md) · [繁体中文](README.zh-TW.md) · [日本語](README.ja.md)

又一个使用 Rust 编写的《原神》FPS 解锁器

小巧、原生，支持 Windows 与 Linux（Wine / Steam Proton）

## 快速开始

### Windows

从 [Releases](https://github.com/Xarth-Mai/genshin-uncap/releases) 下载最新版本

先启动游戏，再运行 `genshin-uncap.exe`。程序会自动检测 `YuanShen.exe` 或 `GenshinImpact.exe`，并将 FPS 上限解锁至 120

也可以直接通过本程序启动游戏：

```bat
genshin-uncap.exe --game "C:\Games\Genshin Impact Game\YuanShen.exe" --fps 120
```

### Linux — Wine / Steam Proton

将 Steam 的启动目标设置为 `genshin-uncap.exe`，继续使用游戏原有的 Proton 版本，并在 Launch Options 中设置：

```text
%command% --game "C:\Games\Genshin Impact Game\YuanShen.exe" --fps 120 --hidden
```

Steam 的 Target 和 Start In 使用 Linux 路径；`--game` 使用 Wine / Proton prefix 内可见的 Windows 路径

### 官方启动器模式

`--launcher` 指定包含 `launcher.exe` 的启动器安装目录。`--autostart 0` 打开官方启动器并等待游戏，允许正常安装或更新；`--autostart 1`（默认）直接启动识别到的游戏。直接启动模式依次检查标准游戏目录、官方安装注册表及 `games` 的直接子目录。`--game` 可以显式覆盖游戏路径；未指定时，启动器模式以实际启动的受支持客户端为准。路径识别兼容国服和国际服，直接启动发现歧义时需要指定 `--game`。

Steam / Proton 中在相同参数前添加 `%command%`，两个路径均使用原有 prefix 内的 Windows 路径。

```text
genshin-uncap.exe --launcher "C:\Program Files\miHoYo Launcher" --autostart 0 --fps 120 --hidden
genshin-uncap.exe --launcher "C:\Program Files\miHoYo Launcher" --game "D:\Games\Genshin Impact Game\YuanShen.exe" --autostart 1
```

7.3 定位规则参考上游源码，真实游戏及各平台兼容性需要独立验证。第三方 FPS 工具可能违反游戏服务条款或触发反作弊处理。

## F10 暂停 / 恢复

游戏处于焦点状态时，按 F10 可以暂停或恢复 FPS 控制

暂停时会恢复本次会话开始时的原始 FPS 值；再次按下 F10 后，会重新应用设置的 FPS 上限

## 选项

| 选项 | 说明 |
| --- | --- |
| `--launcher <directory>` | 官方启动器安装目录 |
| `--game <path>` | 显式指定游戏可执行文件，覆盖自动发现；两个路径均省略时检测或等待 `YuanShen.exe` / `GenshinImpact.exe` |
| `--autostart <0\|1>` | `0` 打开官方启动器并等待；`1` 直接启动游戏（默认） |
| `--fps <1..120>` | 设置 FPS 上限，默认 120 |
| `--hidden` | 隐藏控制器窗口，并将日志写入 `%LOCALAPPDATA%\genshin-uncap\`；未指定 `--game` 或 `--launcher` 时忽略 |
| `--probe` | 检查当前游戏版本是否可识别，但不修改游戏内存 |
| `--help`, `-h` | 显示帮助 |
| `--version`, `-V` | 显示版本和构建信息 |
| `-- <arguments...>` | 仅在直接启动游戏时将后续参数原样传递 |

## FAQ

### 如何修改 FPS 上限？

使用 `--fps` 设置所需上限，例如：

```text
--fps 90
```

FPS 上限在一次运行期间保持固定。需要更换数值时，请使用新的 `--fps` 参数重新启动程序

### 日志保存在哪里？

使用 `--hidden` 时，日志保存在：

```text
%LOCALAPPDATA%\genshin-uncap\
```

程序启动时会自动清理旧日志，仅保留最新的 10 个控制器日志

### 为什么实际 FPS 没有达到设置值？

`--fps` 设置的是 FPS 上限，并不保证游戏能够达到对应帧率

实际帧率仍取决于 GPU / CPU 性能、图形设置、VSync，以及其他可能存在的限帧机制

### 游戏更新后无法解锁 FPS 怎么办？

游戏更新可能导致用于定位 FPS 上限的数据发生变化

反馈问题时，请保留控制台中的错误信息；如果使用了 `--hidden`，请同时附上 `%LOCALAPPDATA%\genshin-uncap\` 中的相关日志

### 如何退出？

直接关闭 `genshin-uncap` 即可

如果希望在退出前恢复本次会话原本的 FPS 值，请先按 F10 暂停 FPS 控制，再关闭程序

游戏退出后，控制器也会自动结束

### 测试过哪些环境？

目前主要测试环境为通过 Steam Proton 运行的 `YuanShen.exe`，包括 XWayland 和原生 Wayland

程序发布为 Windows x64 可执行文件，在 Linux 下通过 Wine / Proton 运行

## 从源码构建

在 Windows 上安装 Rust 和 Visual Studio C++ Build Tools（“使用 C++ 的桌面开发”工作负载），然后添加 Windows x64 MSVC target：

```sh
rustup target add x86_64-pc-windows-msvc
```

构建 Release 版本：

```sh
cargo build --release --locked
```

输出文件位于：

```text
target/x86_64-pc-windows-msvc/release/genshin-uncap.exe
```

在 Linux 上运行逻辑测试：

```sh
cargo test --target x86_64-unknown-linux-gnu --locked
```

## 致谢

感谢以下项目、工具与生态提供的参考、基础设施、运行环境与开发协助：

* [xiaonian233/genshin-fps-unlock](https://github.com/xiaonian233/genshin-fps-unlock)
* [34736384/genshin-fps-unlock](https://github.com/34736384/genshin-fps-unlock)
* [windows-rs](https://github.com/microsoft/windows-rs)
* [Rust](https://www.rust-lang.org/)
* [Steam](https://store.steampowered.com/)
* [Proton](https://github.com/ValveSoftware/Proton)
* [dwproton](https://dawn.wine/dawn-winery/dwproton)
* [Wine](https://www.winehq.org/)
* [Linux](https://www.linux.org/)
* OpenAI ChatGPT / Codex

## 开源许可证

本项目采用 [Mozilla Public License 2.0](LICENSE)

第三方软件声明见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
