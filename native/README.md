# Fermata 2.0.1 · Windows x64

Fermata 用低电平音频信号帮助蓝牙音箱、USB DAC 和回音壁保持唤醒。使用 Rust、Win32 和 WASAPI 共享模式。便携版面向 Windows 10 22H2 和 Windows 11 x64，无需 Python、WebView2 或管理员权限。

[English quick start](#english-quick-start) · [验证记录](#验证记录) · [从源码构建](#从源码构建)

## 2.0.1 界面更新

- 左侧切换音频、定时脉冲、偏好设置和诊断，右侧顶部显示当前输出和暂停按钮。点击信号类型即可切换。电平旁的 − 和 + 逐档调整，点击数值打开完整列表。
- 明暗主题使用不同的山景。图案在本地生成，隐藏到托盘时释放缓存。切换主题可在「偏好设置」中完成。
- 修正连续切换页面和点击时的操作顺序，键盘操作后保留焦点。沿用 2.0.0 的设置和音频引擎。升级时请先退出旧进程，再替换原路径下的 Fermata.exe。

[浅色界面](screenshots/light.png) · [深色界面](screenshots/audio.png)

## 快速使用

1. 退出旧版。如果旧版启用了登录启动，先在旧版关闭该选项。将压缩包解压到固定目录。
2. 先调低系统音量，再运行 Fermata.exe。首次启动会在默认输出发送 −60 dBFS 粉红噪声。实际听感取决于设备和音量，耳机尤其需要注意。
3. 打开「音频 → 输出设备」，选择目标音箱。选择具体设备后，断开时会等待该端点，重新配对后可能需要重新选择。选择「跟随系统默认输出」时，系统切到耳机也会跟随。
4. 设置即时生效并自动保存。单击托盘图标打开窗口，右击可暂停、继续、重连或退出。默认关闭窗口或按 Esc 隐藏到托盘，再次运行会唤回已有窗口。支持 Tab、方向键和回车。启动参数 --minimized 可直接进托盘。

![深色模式音频页](screenshots/audio.png)

上图来自 Wine 虚拟音频设备。截图中的 CPU、内存读数仅代表当时的测试环境。

## 音频与脉冲

- 推荐从默认设置开始。若设备仍会待机，可小幅提高电平，每次观察超过设备待机时间。数值越接近 0，信号越强。粉红噪声、白噪声和正弦波的电平按 RMS 计算。采样率跟随设备。正弦频率必须小于采样率的一半，蓝牙编码可能产生可听啸声。
- 「有声时自动淡出」只读取输出端点的峰值，不录音。超过阈值时，保活信号用约 20 ms 淡出，连续 3 秒低于阈值后淡入。阈值至少为 0.032，随底噪和脉冲强度上调。很轻的内容可能无法触发。驱动不支持峰值检测时，界面提示并持续保活。
- 脉冲默认关闭。仅在常规信号无效时尝试，默认每 120 秒发送一次 90 Hz、350 ms、峰值 −32 dBFS 的脉冲。脉冲可能听得见。调整前先降低音量。
- 默认输出和各固定设备各有一份信号、脉冲和淡出设置。跟随默认输出时共用一份配置。暂停状态跨重启保留。

[脉冲页](screenshots/pulse.png) · [偏好设置](screenshots/prefs.png) · [诊断页](screenshots/stats.png)

## 设置和排查

「诊断」显示连接详情、连续播放时长和重试间隔。状态「保活中」表示音频流已启动，软件无法确认音箱电源状态。每约 3 秒检查默认端点切换。断线或音频流停滞会重新连接，失败后默认等待 10 秒再试。休眠恢复时会按暂停状态重新初始化。CPU 以一个逻辑核心为 100%，内存为当前进程工作集。隐藏窗口后停止刷新资源读数。

配置位于 %APPDATA%\FermataRust\settings.json。兼容 Rust 0.1 的设备、信号、电平和暂停设置。Python 1.x 的配置和启动项保持独立，需手动重选设备。配置损坏时关闭程序并重命名该文件以重置。登录启动使用当前用户 Run 键中的 FermataRust 项，默认关闭。移动或删除程序前先关闭登录启动。卸载时退出并删除程序目录，可自行保留配置。

## 验证记录

本次 x64 GNU 发行构建在 Linux 交叉编译。8 项单元测试在 Linux 和 Wine 下通过。Wine 下还通过了 Windows 窗口集成测试，并使用虚拟输出验证 48 kHz 播放、设备切换、配置保存、托盘与登录启动项的写入和移除。未进行数字签名。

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

## English quick start

Choose an output in the Audio tab. Select Pink, White or Sine directly. Use the minus and plus buttons to step through levels, or click the value to open the list. Change appearance and language in Preferences.

Extract the archive to a permanent folder, exit the previous version, lower your output volume and run Fermata.exe. The first launch plays pink noise at −60 dBFS on the default endpoint. Pin a speaker in Audio to avoid following a switch to headphones. Sine tones and periodic pulses can be audible. Fade out uses the output peak meter and falls back to continuous playback if unavailable. Left-click the tray icon to open settings, right-click for quick actions. Disable start at sign-in before moving or deleting the executable. Settings live in %APPDATA%\FermataRust. This unsigned x64 build was tested under Wine with a virtual output. Physical Bluetooth standby and native Windows performance remain unverified.
