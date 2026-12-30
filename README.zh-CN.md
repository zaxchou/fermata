<p align="center">
  <a href="./README.md">English</a> · <strong>简体中文</strong> · <a href="./README.zh-TW.md">繁體中文</a> · <a href="./README.ja.md">日本語</a> · <a href="./README.ko.md">한국어</a> · <a href="./README.es.md">Español</a>
</p>

<p align="center">
  <img src="./assets/readme/fermata.svg" width="100%" alt="Fermata — 防止音箱和耳机自动休眠">
</p>

<h1 align="center">防止音箱和耳机自动休眠</h1>

**Fermata** 是一款轻量的 Windows 托盘工具，适合一段时间没声音就会待机的蓝牙音箱、耳机和 USB DAC。它向你选定的设备发送极低音量的信号，让设备在播放间隙保持唤醒，减少唤醒延迟造成的漏音。

<p align="center">
  <strong><a href="https://github.com/zaxchou/fermata/releases/download/v2.0.1/Fermata-2.0.1-win-x64.zip">下载 Windows x64 便携版 · 1.44 MiB</a></strong>
  · <a href="https://github.com/zaxchou/fermata/releases/tag/v2.0.1">版本说明</a>
  · <a href="https://github.com/zaxchou/fermata/releases/download/v2.0.1/Fermata-2.0.1-SHA256.txt">SHA-256</a>
</p>

<p align="center">
  <img src="./native/screenshots/audio.png" width="660" alt="Fermata 在 Wine 中向 48 kHz 默认输出发送 −60 dBFS 粉红噪声">
</p>

## 三步开始使用

1. 在 **Windows 10 22H2 或 Windows 11（x64）** 上解压到固定目录。升级前先退出旧版。
2. **先调低音量**，尤其是佩戴耳机时。运行 `Fermata.exe`，首次启动会向系统默认输出播放 **−60 dBFS 粉红噪声**。便携版免安装，尚未数字签名。
3. 打开**音频 → 输出设备**。如果只想让音箱保持唤醒，就选定那台音箱。以后切换到耳机，信号也不会跟过去。关掉窗口后，程序默认留在托盘。

想确认是否有效？暂停其他播放，等到超过设备平时自动休眠的时间，再播放一小段声音，听听开头是否完整。

## 为什么适合常驻后台

- **轻量常驻。** 约 1.64 MiB 的单个 EXE 使用 Windows 原生界面和 WASAPI 共享模式，无需 Python 或 WebView2。默认的[粉红噪声缓冲区](./native/src/main.rs)只有 1 MiB，循环复用。隐藏到托盘时还会释放山景缓存。整个进程实际占用多少内存，可在侧栏查看。
- **每台设备单独设置。** 可选粉红噪声、白噪声或正弦波，分别保存音箱和耳机的信号与电平。指定设备断开后，程序会等它重新连接。也可以选择跟随系统默认输出。
- **有声音时自动淡出。** 开启后，检测到其他声音就降低保活信号，安静 3 秒后再恢复。只读取输出峰值，不录音。
- **随用随停。** 支持登录自启、托盘暂停和继续、明暗主题，应用界面可在简体中文和英文之间切换。

## 我的设备适用吗？

Fermata 适合**检测到静音就开始倒计时**的设备。它无法阻止固定时间关机、摘下耳机触发的休眠或低电量关机。让蓝牙耳机持续唤醒可能会缩短续航。

如果设备仍然休眠，可以逐档提高电平，必要时再试定时脉冲。脉冲和正弦波可能听得见。截图来自 Wine 虚拟输出，内存读数仅代表当时的测试环境。

---

[使用指南与常见问题](./native/README.md) · [Python 1.x 旧版说明](https://github.com/zaxchou/fermata/blob/v1.0.6/README.zh-CN.md) · [MIT](./LICENSE)
