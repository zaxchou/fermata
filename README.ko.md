<p align="center">
  <a href="./README.md">English</a> · <a href="./README.zh-CN.md">简体中文</a> · <a href="./README.zh-TW.md">繁體中文</a> · <a href="./README.ja.md">日本語</a> · <strong>한국어</strong> · <a href="./README.es.md">Español</a>
</p>

<p align="center">
  <img src="./assets/readme/fermata.svg" width="100%" alt="Fermata — 스피커와 헤드폰의 자동 절전 방지">
</p>

<h1 align="center">스피커와 헤드폰의 자동 절전 방지</h1>

**Fermata**는 Windows 시스템 트레이에서 실행되는 가벼운 도구입니다. 한동안 소리가 없으면 스피커나 헤드폰이 절전 모드로 들어가서 다음 알림음이나 노래의 첫 부분을 놓칠 때 유용합니다. 선택한 장치에 아주 작은 소리를 보내 다음 재생에 대비합니다.

<p align="center">
  <strong><a href="https://github.com/zaxchou/fermata/releases/download/v2.2.2/Fermata-2.2.2-win-x64.zip">Windows x64 다운로드 · 308 KiB</a></strong>
  · <a href="https://github.com/zaxchou/fermata/releases/tag/v2.2.2">릴리스 노트</a>
  · <a href="https://github.com/zaxchou/fermata/releases/download/v2.2.2/Fermata-2.2.2-SHA256.txt">SHA-256</a>
</p>

<p align="center">
  <img src="./assets/readme/audio-en.png" width="424" alt="Wine에서 기본 출력 장치로 −60 dBFS 핑크 노이즈를 보내는 Fermata">
</p>

## 시작하기

1. **Windows 10 22H2 또는 Windows 11(x64)** 에서 ZIP 파일을 사용할 폴더에 풉니다. 이전 버전이 실행 중이면 먼저 종료하세요.
2. **볼륨을 낮춘 뒤** `Fermata.exe` 를 실행하세요. 헤드폰을 착용했다면 특히 주의하세요. 처음 실행하면 기본 출력 장치에서 **−60 dBFS 핑크 노이즈** 가 재생됩니다. 설치가 필요 없으며 실행 파일에는 디지털 서명이 없습니다.
3. 상단의 장치 이름을 클릭해 스피커를 선택하세요. Windows 출력을 헤드폰으로 바꿔도 신호는 스피커로만 전송됩니다. 창을 닫으면 트레이에서 계속 실행됩니다.

다른 소리를 모두 멈추고 평소 장치가 절전 모드로 들어가는 시간보다 더 기다려 보세요. 짧은 소리를 재생해서 처음부터 들리는지 확인하면 됩니다.

## 백그라운드 실행에 적합한 이유

- **메모리 절약.** Win32와 WASAPI 공유 모드를 사용하며 Python이나 WebView2가 필요 없습니다. 44.1 또는 48 kHz에서 기본 [핑크 노이즈 버퍼](./native/src/signal.rs)는 32 KiB입니다. **Settings → Start in tray** 를 켜면 시작할 때 창을 그리지 않습니다. **Diagnostics** 에서 전체 프로세스의 메모리 사용량을 확인할 수 있습니다.
- **장치별 설정.** 핑크 노이즈, 화이트 노이즈, 사인파 중 하나를 선택하고 레벨을 저장하세요. 지정한 장치의 연결이 끊기면 재연결을 시도합니다. Windows 기본 출력을 따라갈 수도 있습니다.
- **재생 중 자동 페이드아웃.** 이 기능을 켜면 다른 소리가 감지될 때 신호를 줄이고 3초간 조용하면 다시 복원합니다. 출력의 피크 값만 읽으며 녹음하지 않습니다.
- **트레이 제어.** 로그인 시 자동 실행, 일시 정지와 재개, 밝은 테마와 어두운 테마를 지원합니다. 앱 표시 언어는 영어와 중국어 간체입니다.
- **업데이트.** 2.1.0 이하를 사용하거나 2.2.0 또는 2.2.1에서 압축 해제에 실패하면 한 번 수동으로 업데이트하세요. 2.2.2부터는 시스템의 tar 없이 업데이트 파일의 압축을 풉니다. 설정 또는 트레이 메뉴에서 **About & updates** 를 열면 버전과 업데이트를 확인하거나 GitHub로 이동할 수 있습니다. **Auto-update** 를 켜면 매일 새 정식 버전을 확인하고 자동으로 설치한 뒤 다시 시작합니다. 기본값은 꺼짐입니다.

## 어떤 장치에 효과가 있나요?

**소리가 없을 때 절전 모드로 들어가는 장치**에 적합합니다. 고정 종료 타이머, 착용 감지 센서, 배터리 부족으로 인한 전원 꺼짐은 막을 수 없습니다. 블루투스 헤드폰의 배터리 사용 시간이 짧아질 수 있습니다.

계속 절전 모드로 들어간다면 레벨을 한 단계씩 높이고 필요할 때만 주기적 펄스를 사용하세요. 펄스와 사인파는 귀에 들릴 수 있습니다. 화면은 Wine 가상 출력 환경에서 캡처했으며 실제 메모리 사용량은 환경에 따라 다릅니다.

---

[사용 안내 및 문제 해결 (중국어·영어)](./native/README.md) · [Python 1.x 안내 (영어)](https://github.com/zaxchou/fermata/blob/v1.0.6/README.md) · [MIT](./LICENSE)
