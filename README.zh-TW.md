<p align="center">
  <a href="./README.md">English</a> · <a href="./README.zh-CN.md">简体中文</a> · <strong>繁體中文</strong> · <a href="./README.ja.md">日本語</a> · <a href="./README.ko.md">한국어</a> · <a href="./README.es.md">Español</a>
</p>

<p align="center">
  <img src="./assets/readme/fermata.svg" width="100%" alt="Fermata — 避免喇叭和耳機自動休眠">
</p>

<h1 align="center">避免喇叭和耳機自動休眠</h1>

**Fermata** 是一款輕巧的 Windows 系統匣工具。喇叭或耳機一段時間沒有聲音就會自動休眠，重新播放時總是漏掉開頭嗎？Fermata 會持續傳送音量極低的訊號到指定裝置，讓它隨時能播放下一則通知、來電鈴聲或歌曲。

<p align="center">
  <strong><a href="https://github.com/zaxchou/fermata/releases/download/v2.2.2/Fermata-2.2.2-win-x64.zip">下載 Windows x64 免安裝版 · 308 KiB</a></strong>
  · <a href="https://github.com/zaxchou/fermata/releases/tag/v2.2.2">版本資訊</a>
  · <a href="https://github.com/zaxchou/fermata/releases/download/v2.2.2/Fermata-2.2.2-SHA256.txt">SHA-256</a>
</p>

<p align="center">
  <img src="./native/screenshots/audio.png" width="424" alt="Fermata 在 Wine 的 預設輸出播放 −60 dBFS 粉紅噪音">
</p>

## 開始使用

1. 在 **Windows 10 22H2 或 Windows 11（x64）** 將 ZIP 解壓縮至固定資料夾。升級前請先結束舊版。
2. **先調低音量**，尤其是戴著耳機時。執行 `Fermata.exe`，首次啟動會透過預設輸出播放 **−60 dBFS 粉紅噪音**。目前的免安裝版尚未加上數位簽章。
3. 按一下頂端的裝置名稱，指定喇叭。之後即使將 Windows 輸出切換到耳機，訊號也會留在喇叭。關閉視窗後，程式預設會留在系統匣。

暫停其他音訊，等候超過裝置平常進入待機的時間，再播放一小段音樂，確認第一個音符是否完整。

## 適合常駐背景

- **節省記憶體。** 採用 Win32 與 WASAPI 共用模式，無須 Python 或 WebView2。在 44.1 或 48 kHz 下，預設的[粉紅噪音緩衝區](./native/src/signal.rs)僅占 32 KiB。啟用 **Settings → Start in tray** 可略過啟動時的視窗繪製。在 **Diagnostics** 可查看整個程式的記憶體用量。
- **依裝置儲存設定。** 可選粉紅噪音、白噪音或正弦波，分別儲存喇叭與耳機的訊號和音量設定。指定裝置中斷連線時會自動重試，也能選擇跟隨系統預設輸出。
- **播放時自動淡出。** 開啟此選項後，偵測到其他聲音時會降低訊號音量，安靜 3 秒後恢復。只讀取輸出峰值，不會錄音。
- **隨手操作。** 支援登入時自動啟動、系統匣暫停與繼續、淺色與深色主題。應用程式介面提供簡體中文與英文。
- **版本更新。** 若使用 2.1.0 或更早版本，或在 2.2.0、2.2.1 遇到解壓縮失敗，請先手動升級一次。自 2.2.2 起，解壓縮更新檔不再依賴系統的 tar。從設定頁或系統匣選單開啟 **About & updates**，即可查看版本、檢查更新或前往 GitHub。開啟 **Auto-update** 後，每天檢查一次，發現新正式版時會自動安裝並重新啟動。預設關閉。

## 適用哪些裝置？

適合**長時間沒有聲音就待機**的裝置。無法更改固定關機計時器、摘下耳機時的感應機制或低電量關機設定。讓藍牙耳機保持喚醒可能縮短續航時間。

如果仍然待機，可以一次調高一格音量，必要時再試定時脈衝。脈衝和正弦波可能聽得見。畫面擷取自 Wine 虛擬輸出，記憶體用量依系統而異。

---

[使用指南（簡中與英文）](./native/README.md) · [Python 1.x 舊版說明（簡中）](https://github.com/zaxchou/fermata/blob/v1.0.6/README.zh-CN.md) · [MIT](./LICENSE)
