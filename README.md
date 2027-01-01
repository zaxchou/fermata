<p align="center">
  <strong>English</strong> · <a href="./README.zh-CN.md">简体中文</a> · <a href="./README.zh-TW.md">繁體中文</a> · <a href="./README.ja.md">日本語</a> · <a href="./README.ko.md">한국어</a> · <a href="./README.es.md">Español</a>
</p>

<p align="center">
  <img src="./assets/readme/fermata.svg" width="100%" alt="Fermata — Keep speakers and headphones awake">
</p>

<h1 align="center">Keep speakers and headphones awake</h1>

**Fermata** is a lightweight Windows tray app for Bluetooth speakers, headphones and USB DACs that enter standby after a period of silence. It sends a very quiet signal to one output so your speaker or headphones can stay ready for the next call, notification or song.

<p align="center">
  <strong><a href="https://github.com/zaxchou/fermata/releases/download/v2.2.2/Fermata-2.2.2-win-x64.zip">Download for Windows x64 · 308 KiB</a></strong>
  · <a href="https://github.com/zaxchou/fermata/releases/tag/v2.2.2">Release notes</a>
  · <a href="https://github.com/zaxchou/fermata/releases/download/v2.2.2/Fermata-2.2.2-SHA256.txt">SHA-256</a>
</p>

<p align="center">
  <img src="./assets/readme/audio-en.png" width="424" alt="Fermata sending −60 dBFS pink noise to the default output in Wine">
</p>

## Get started

1. Extract the ZIP to a permanent folder on **Windows 10 22H2 or Windows 11 (x64)**. Quit any older version first.
2. **Lower the volume** before running `Fermata.exe`, especially with headphones. On first launch it plays **−60 dBFS pink noise** through the default output. The portable build is unsigned.
3. Click the device name at the top and select your speaker. This keeps the signal on that speaker when you switch Windows to headphones. Close the window to leave Fermata in the tray.

To check that it works, stop other playback and wait past your device’s usual sleep timeout. Play a short sound and listen for the first note.

## Built for the tray

- **Lightweight by design.** Fermata uses Win32 and shared-mode WASAPI without Python or WebView2. At 44.1 or 48 kHz the default [pink-noise buffer](./native/src/signal.rs) uses 32 KiB. Enable **Settings → Start in tray** to skip drawing the window at startup. Check **Diagnostics** for total process memory.
- **One profile per output.** Choose pink noise, white noise or a sine wave and save the level for each device. If it disconnects, Fermata waits for it and retries. You can also follow the Windows default.
- **Quiet during playback.** Optional auto fade lowers the signal when other audio is detected and brings it back after three quiet seconds. It reads the output peak meter without recording audio.
- **Easy to leave running.** Start at sign-in, pause from the tray and switch between light and dark themes. The app supports English and Simplified Chinese.
- **Updates.** Upgrade manually once if you use 2.1.0 or earlier, or if 2.2.0 or 2.2.1 fails to unpack the update. Starting with 2.2.2, Fermata unpacks updates without system tar. Open **About & updates** from Settings or the tray menu to check your version, get updates or visit GitHub. Enable **Auto-update** for daily checks and automatic restarts. It is off by default.

## Will it work with my device?

Fermata helps when **silence triggers standby**. It cannot override a fixed power timer, a wear sensor or a low-battery shutdown. Keeping Bluetooth headphones awake can shorten battery life.

If the device still sleeps, raise the level one step at a time. Try periodic pulses only if needed. Pulses and sine tones may be audible. The screenshot was taken under Wine with a virtual output. Memory use varies by system.

---

[Setup and troubleshooting](./native/README.md) · [Python 1.x guide](https://github.com/zaxchou/fermata/blob/v1.0.6/README.md) · [MIT](./LICENSE)
