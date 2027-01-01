<p align="center">
  <a href="./README.md">English</a> · <a href="./README.zh-CN.md">简体中文</a> · <a href="./README.zh-TW.md">繁體中文</a> · <strong>日本語</strong> · <a href="./README.ko.md">한국어</a> · <a href="./README.es.md">Español</a>
</p>

<p align="center">
  <img src="./assets/readme/fermata.svg" width="100%" alt="Fermata — スピーカーやヘッドホンの自動スリープを防ぐ">
</p>

<h1 align="center">スピーカーやヘッドホンの自動スリープを防ぐ</h1>

**Fermata** は Windows の通知領域で動く軽量ツールです。無音が続くと機器がスリープして、次の通知音や曲の出だしが聞こえないときに役立ちます。選んだ出力にごく小さな音を送り、すぐに再生できる状態を保ちます。

<p align="center">
  <strong><a href="https://github.com/zaxchou/fermata/releases/download/v2.2.2/Fermata-2.2.2-win-x64.zip">Windows x64 版をダウンロード · 308 KiB</a></strong>
  · <a href="https://github.com/zaxchou/fermata/releases/tag/v2.2.2">リリースノート</a>
  · <a href="https://github.com/zaxchou/fermata/releases/download/v2.2.2/Fermata-2.2.2-SHA256.txt">SHA-256</a>
</p>

<p align="center">
  <img src="./assets/readme/audio-en.png" width="424" alt="Wine 上の Fermata で既定の出力に −60 dBFS のピンクノイズを送信中">
</p>

## 使い方

1. **Windows 10 22H2 または Windows 11（x64）** で ZIP を展開します。旧版を使っている場合は先に終了してください。
2. **音量を下げてから** `Fermata.exe` を実行します。ヘッドホン使用時は特にご注意ください。初回起動時は既定の出力に **−60 dBFS のピンクノイズ** が流れます。インストール不要で、実行ファイルは未署名です。
3. 上部のデバイス名をクリックしてスピーカーを指定します。Windows の出力をヘッドホンに切り替えても、信号はスピーカーに送られます。ウィンドウを閉じると通知領域に常駐します。

動作を確認するには、ほかの音声を止め、普段スリープに入る時間より長く待ちます。短い音を再生して、冒頭から聞こえるか確認してください。

## 常駐に適した設計

- **メモリを節約。** Win32 と WASAPI 共有モードを使用し、Python や WebView2 は不要です。44.1 kHz と 48 kHz では既定の[ピンクノイズ用バッファ](./native/src/signal.rs)は 32 KiB です。**Settings → Start in tray** を有効にすると起動時のウィンドウ描画を省けます。プロセス全体のメモリ使用量は **Diagnostics** で確認できます。
- **機器ごとに設定。** ピンクノイズ、ホワイトノイズ、正弦波から選び、音量と一緒に保存できます。指定した機器が切断されると再接続を試みます。既定の出力に追従することもできます。
- **再生時にフェードアウト。** この機能を有効にすると、ほかの音声を検出したときに信号を弱め、静かな状態が 3 秒続くと元に戻します。出力のピーク値だけを読み取り、録音はしません。
- **通知領域から操作。** サインイン時の自動起動、一時停止と再開、ライト・ダークテーマに対応。アプリの表示言語は英語と簡体字中国語です。
- **アップデート。** 2.1.0 以前をお使いの場合や、2.2.0 または 2.2.1 で展開に失敗した場合は、一度手動で更新してください。2.2.2 からはシステムの tar を使わずに更新ファイルを展開します。設定画面または通知領域のメニューから **About & updates** を開くと、バージョンと更新の確認や GitHub へのアクセスができます。**Auto-update** を有効にすると毎日更新を確認し、新しい正式版を自動でインストールして再起動します。初期設定はオフです。

## 対応する機器

**無音を検知して待機状態になる機器**が対象です。固定タイマーや装着センサー、バッテリー残量による電源オフは防げません。Bluetooth ヘッドホンでは電池の消耗が早くなる場合があります。

スリープが続く場合はレベルを一段ずつ上げ、必要な場合だけ定期パルスを試してください。パルスや正弦波は聞こえることがあります。画面は Wine の仮想出力で撮影したもので、メモリ使用量は環境によって異なります。

---

[使い方（中国語・英語）](./native/README.md) · [旧 Python 版の説明（英語）](https://github.com/zaxchou/fermata/blob/v1.0.6/README.md) · [MIT](./LICENSE)
