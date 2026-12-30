<p align="center">
  <strong>English</strong> · <a href="./README.zh-CN.md">简体中文</a> · <a href="./README.zh-TW.md">繁體中文</a> · <a href="./README.ja.md">日本語</a> · <a href="./README.ko.md">한국어</a> · <a href="./README.es.md">Español</a>
</p>

<p align="center">
  <img src="./assets/readme/fermata.svg" width="100%" alt="Fermata — Keep speakers and headphones awake">
</p>

<h1 align="center">Keep speakers and headphones awake</h1>

**Fermata** is a lightweight Windows tray app for Bluetooth speakers, headphones and USB DACs that enter standby after a period of silence. It sends a very quiet signal to one output so your speaker or headphones can stay ready for the next call, notification or song.

<p align="center">
  <strong><a href="https://github.com/zaxchou/fermata/releases/download/v2.0.1/Fermata-2.0.1-win-x64.zip">Download for Windows x64 · 1.44 MiB</a></strong>
  · <a href="https://github.com/zaxchou/fermata/releases/tag/v2.0.1">Release notes</a>
  · <a href="https://github.com/zaxchou/fermata/releases/download/v2.0.1/Fermata-2.0.1-SHA256.txt">SHA-256</a>
</p>

<p align="center">
  <img src="./assets/readme/audio-en.png" width="660" alt="Fermata sending −60 dBFS pink noise to the default output at 48 kHz in Wine">
</p>

## Get started

1. Extract the ZIP to a permanent folder on **Windows 10 22H2 or Windows 11 (x64)**. Quit any older version first.
2. **Lower the volume** before running `Fermata.exe`, especially with headphones. On first launch it plays **−60 dBFS pink noise** through the default output. The portable build is unsigned.
3. Choose **Audio → Output device**. Pin your speaker if you want the signal to stay off your headphones. Close the window to keep Fermata running in the tray.

To check that it works, stop other playback and wait past your device’s usual sleep timeout. Play a short sound and listen for the first note.

## Built for the tray

- **Lightweight by design.** The 1.64 MiB executable uses native Windows controls and shared-mode WASAPI. No Python or WebView2. It reuses a [1 MiB pink-noise loop](./native/src/main.rs) and releases the landscape image when hidden. The sidebar shows the whole process’s memory use, which varies by system.
- **One profile per output.** Choose pink noise, white noise or a sine wave and save the level for each device. If it disconnects, Fermata waits for it and retries. You can also follow the Windows default.
- **Quiet during playback.** Optional auto fade lowers the signal when other audio is detected and brings it back after three quiet seconds. It reads the output peak meter without recording audio.
- **Easy to leave running.** Start at sign-in, pause from the tray and switch between light and dark themes. The app supports English and Simplified Chinese.

## Will it work with my device?

Fermata helps when **silence triggers standby**. It cannot override a fixed power timer, a wear sensor or a low-battery shutdown. Keeping Bluetooth headphones awake can shorten battery life.

If the device still sleeps, raise the level one step at a time. Try periodic pulses only if needed. Pulses and sine tones may be audible. The screenshot shows memory use with a virtual output under Wine. Actual usage on Windows will vary.

---

[Setup and troubleshooting](./native/README.md) · [Python 1.x guide](https://github.com/zaxchou/fermata/blob/v1.0.6/README.md) · [MIT](./LICENSE)
