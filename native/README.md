# Fermata 2.2.2 · Windows x64

Fermata 用低电平音频信号帮助蓝牙音箱、USB DAC 和回音壁保持唤醒。使用 Rust、Win32 和 WASAPI 共享模式。便携版面向 Windows 10 22H2 和 Windows 11 x64，无需 Python、WebView2 或管理员权限。

[检查和安装更新](#检查和安装更新) · [English quick start](#english-quick-start) · [验证记录](#验证记录) · [从源码构建](#从源码构建)

## 检查和安装更新

2.1.0 及更早版本需要先手动升级一次。若 2.2.0 或 2.2.1 提示「解压失败」，也请先手动升级一次。退出托盘中的旧版，将新版解压到当前用户可写的固定目录，运行 Fermata.exe。沿用原路径可以保留登录启动项。

- **手动检查**　进入「设置 → 关于与更新」，点击「检查更新」。托盘右键菜单也可直接检查。有新版时先显示版本号，确认后才下载、安装并重启。
- **自动更新**　默认关闭。开启后，首次检查会延迟约 45 秒，之后每 24 小时检查一次，重启后沿用上次检查时间。发现更新后自动安装并重启，保活音频会短暂中断。原本隐藏的窗口仍留在托盘。失败时可点「重试更新」手动重试。
- **下载与校验**　只读取 [GitHub 最新正式版](https://github.com/zaxchou/fermata/releases/latest)，跳过旧版、草稿和预发布。下载同一仓库的 Windows x64 便携包，核对 GitHub 提供的文件长度、SHA-256 和包内 EXE 的版本资源。此流程信任 GitHub 和仓库发布权限，未使用独立的代码签名。检查和下载时使用系统 curl.exe。2.2.2 起，在内存中读取 ZIP 并校验 EXE 的大小和 CRC，不再创建临时 ZIP 或调用系统 tar.exe。未开启自动更新且未手动检查时，不发起更新请求。
- **恢复旧版**　只更新 EXE。安装前，原文件会在同一目录保留为带版本号的备份，如 `Fermata.exe.v2.2.1.bak`。替换或创建新进程失败会尝试恢复。若新版启动后异常，退出应用，将新版移走，去掉备份名中的版本和 .bak 即可。旧备份不会被覆盖。
- **手动升级**　更新失败时可点「重试」重新检查，也可以点「手动下载」打开 GitHub 正式版页面。请下载 Windows x64 便携包，退出托盘中的旧版后再替换。

## 关于与更新

从「设置」底部或托盘右键菜单打开「关于与更新」。左上角箭头和 Esc 都可以返回原来的页面。仅打开页面不会触发联网检查。

- 点击「项目主页」「版本发布」或「问题反馈」，在默认浏览器中查看 GitHub 仓库、发布记录或 Issues。
- 「去 GitHub 点 Star」会打开 [zaxchou/fermata](https://github.com/zaxchou/fermata)。登录 GitHub 后，可自行点击仓库顶部的 Star。应用不需要 GitHub 账号权限。

[简体中文界面](screenshots/about.png) · [English UI](screenshots/about-en.png) · [更新失败提示](screenshots/update.png) · [Update error](screenshots/update-en.png)

## 减少后台占用

先调低音量并选好要保活的设备。打开「设置 → 启动时隐藏窗口」，退出后重新启动，程序会直接进入托盘。也可以运行 `Fermata.exe --minimized`。右击托盘图标即可暂停、继续、重连或退出。

- 直接进入托盘会跳过设置页的构建和绘制。打开窗口后，系统可能保留字体和图形缓存。只在「诊断」页可见时刷新 CPU 和内存数据。
- 44.1 和 48 kHz 下，默认噪声表占 32 KiB。使用 16 位整数保存归一化波形，播放时恢复为浮点信号。采样率更高时表长按频率分辨率调整。循环周期比 2.0.1 短，48 kHz 下约 0.34 秒。音量调高后可能听到重复感。
- 正弦波和定时脉冲按帧生成。快速更改配置时，音频线程只保留下一份待处理的设置。暂停时线程等待下一次指令。
- 首次启动默认仍显示界面。选择登录启动后，请保持程序路径不变。

## 界面变化

- 兼容旧版 2.x 的配置。升级前先从托盘退出旧版，再运行新版。
- 窗口内容区在 100% 缩放下为 424 × 358 像素。点击顶部设备名切换输出，右侧按钮暂停或继续。这两个操作在所有页面都可用。
- 在「音频」中切换信号。电平旁的 − 和 + 逐档调整，点击数值打开完整列表。明暗模式、语言和退出按钮在「设置」中。
- 已移除山景绘制和缓存。音频状态变化时通知界面，仅在「诊断」页可见时定时采集 CPU 和内存读数。

[浅色界面](screenshots/light.png) · [深色界面](screenshots/audio.png) · [English](../assets/readme/audio-en.png)

## 快速使用

1. 退出旧版。如果旧版启用了登录启动，先在旧版关闭该选项。将压缩包解压到固定目录。
2. 先调低系统音量，再运行 Fermata.exe。首次启动会在默认输出发送 −60 dBFS 粉红噪声。实际听感取决于设备和音量，耳机尤其需要注意。
3. 点击窗口顶部的设备名，选择目标音箱。选择具体设备后，断开时会等待该端点，重新配对后可能需要重新选择。选择「跟随系统默认输出」时，系统切到耳机也会跟随。
4. 设置即时生效并自动保存。单击托盘图标打开窗口，右击可暂停、继续、重连或退出。默认关闭窗口或按 Esc 隐藏到托盘，再次运行会唤回已有窗口。支持 Tab、方向键和回车。启动参数 --minimized 可直接进托盘。

![深色模式音频页](screenshots/audio.png)

截图来自 Wine 虚拟音频设备。诊断页中的 CPU 和内存读数仅代表当时的测试环境。

## 音频与脉冲

- 推荐从默认设置开始。若设备仍会待机，可小幅提高电平，每次观察超过设备待机时间。数值越接近 0，信号越强。粉红噪声、白噪声和正弦波的电平按 RMS 计算。采样率跟随设备。正弦频率必须小于采样率的一半，蓝牙编码可能产生可听啸声。
- 「有声时自动淡出」只读取输出端点的峰值，不录音。超过阈值时，保活信号用约 20 ms 淡出，连续 3 秒低于阈值后淡入。阈值至少为 0.032，随底噪和脉冲强度上调。很轻的内容可能无法触发。驱动不支持峰值检测时，界面提示并持续保活。
- 脉冲默认关闭。仅在常规信号无效时尝试，默认每 120 秒发送一次 90 Hz、350 ms、峰值 −32 dBFS 的脉冲。脉冲可能听得见。调整前先降低音量。
- 默认输出和各固定设备各有一份信号、脉冲和淡出设置。跟随默认输出时共用一份配置。暂停状态跨重启保留。

[脉冲页](screenshots/pulse.png) · [设置](screenshots/prefs.png) · [诊断页](screenshots/stats.png)

## 设置和排查

「诊断」显示连接详情、连续播放时长和重试间隔。状态「保活中」表示音频流已启动，软件无法确认音箱电源状态。每约 3 秒检查默认端点切换。断线或音频流停滞会重新连接，失败后默认等待 10 秒再试。休眠恢复时会按暂停状态重新初始化。CPU 以一个逻辑核心为 100%，内存为当前进程工作集。隐藏窗口后停止刷新资源读数。

配置位于 %APPDATA%\FermataRust\settings.json。兼容 Rust 0.1 的设备、信号、电平和暂停设置。Python 1.x 的配置和启动项保持独立，需手动重选设备。配置损坏时关闭程序并重命名该文件以重置。登录启动使用当前用户 Run 键中的 FermataRust 项，默认关闭。移动或删除程序前先关闭登录启动。卸载时退出并删除程序目录，可自行保留配置。

## 验证记录

本次 x64 GNU 正式构建在 Linux 交叉编译。14 项跨平台单元测试在 Linux 和 Wine 下通过。Wine 下还通过了 Windows 文件占用重试、更新包校验、安装回滚和窗口集成测试，覆盖连续点击、切换页面、键盘焦点、配置保存和托盘恢复。虚拟输出测试使用 48 kHz 采样率。未进行数字签名。

可单独运行 `cargo test --release --locked --bin fermata offline_26_hours -- --ignored --nocapture`。这项离线测试在 48 kHz 下生成相当于 26 小时的粉红噪声和周期脉冲，检查脉冲次数、峰值和均方根。它不经过 Windows 音频设备，也不测量整机稳定性。

在隔离的 Wine 环境中，已检查「关于与更新」的四个外链目标、键盘操作、返回和更新开关。2.2.0 已通过 Windows 原生 ZIP 解压测试。此前用模拟下载和解压工具验证了手动确认、取消、损坏包拒绝、自动更新、备份、重启和配置保留。另用 GitHub 2.1.0 的公开发布数据和便携包检查了版本格式与解压结果。Windows 原生的联网升级链路仍需验证。

Windows 真机仍需验证以下行为。

- 在真实设备上测量无信号待机时间。以 Stanmore II 为例，关闭其他音频，使用默认配置至少观察 45 分钟，再检查首次播放是否正常。
- 固定音箱后断开 30 秒，检查其他输出没有接替，重新连接、休眠恢复并检查暂停状态。另测切换默认设备。
- 在支持音量检测的设备上播放音乐和停止，检查自动淡出与恢复。验证真实登录启动和高 DPI 显示。
- 在同一台机器分别运行新旧版本，稳定后记录 5 分钟的进程树总工作集与 CPU 时间。文件体积不能代表内存占用。

## 从源码构建

在安装了 Rust stable MSVC、Visual Studio C++ 工具和 Windows SDK 的 x64 Native Tools 命令行内，进入 native 目录。保留 native 目录中的 fermata.ico 和 icon.rc。

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
```

输出位于 target/release/fermata.exe。退出所有 Fermata 实例后，在交互式 Windows 会话运行 `cargo test --locked --test windows -- --ignored` 测试窗口和托盘。集成测试使用临时配置并以暂停状态启动。

发布者应使用 `v主版本.次版本.修订号` 标签，同步更新 Cargo.toml 和 icon.rc 中的版本。Windows 包名须为 `Fermata-版本号-win-x64.zip`，在根目录放置 `Fermata.exe`，ZIP 不超过 8 MiB，EXE 不超过 16 MiB。支持 Store 或 Deflate 压缩，最多 256 个条目。Windows 构建后将待测 ZIP 复制为 `target/release/test-update.zip`，运行 `cargo test --locked --bin fermata release_archive_round_trip -- --ignored`，验证解压结果与本次构建完全相同。

## English quick start

Upgrade manually once if you use 2.1.0 or earlier, or if extraction fails on 2.2.0 or 2.2.1. Open **About & updates** from Settings or the tray menu, then select **Check for updates** to review the version before installing. The tray menu also offers a direct shortcut. Use the links to visit the project, releases or issues. **Star on GitHub** opens the repository in your browser, where you can choose to star it. Press Esc to return. **Auto-update** is off by default. Enable it to check after 45 seconds and then daily, install newer stable releases and restart automatically. Keepalive pauses briefly during restart. Updates use system curl, verify the GitHub asset size and SHA-256, then unpack the EXE in memory and verify its CRC and version. No temporary ZIP or system tar is required. Select Retry to check again or GitHub Releases to download manually. The trust source is the GitHub repository. There is no separate signing key. Keep the app in a writable folder. The old EXE stays alongside the app with a versioned .bak suffix for manual recovery.

Fermata 2.2.2 keeps your existing 2.x settings. For the smallest footprint, configure the speaker once, enable Start in tray under Settings and restart. The --minimized flag also skips initial window rendering. At 48 kHz, the default noise table uses 32 KiB and repeats every 0.34 seconds. Higher playback levels can make the repetition audible. Click the device name at the top of any tab to choose an output. Select Pink, White or Sine directly. Use the minus and plus buttons to step through levels, or click the value to open the list. Change appearance and language in Settings. CPU and memory readings refresh only while Diagnostics is visible.

Extract the archive to a permanent folder, exit the previous version, lower your output volume and run Fermata.exe. The first launch plays pink noise at −60 dBFS on the default endpoint. Pin a speaker in the header to avoid following a switch to headphones. Sine tones and periodic pulses can be audible. Fade out uses the output peak meter and falls back to continuous playback if unavailable. Left-click the tray icon to open settings, right-click for quick actions. Disable start at sign-in before moving or deleting the executable. Settings live in %APPDATA%\FermataRust. This unsigned x64 build was tested under Wine with a virtual output. Physical Bluetooth standby and native Windows performance remain unverified.
