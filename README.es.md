<p align="center">
  <a href="./README.md">English</a> · <a href="./README.zh-CN.md">简体中文</a> · <a href="./README.zh-TW.md">繁體中文</a> · <a href="./README.ja.md">日本語</a> · <a href="./README.ko.md">한국어</a> · <strong>Español</strong>
</p>

<p align="center">
  <img src="./assets/readme/fermata.svg" width="100%" alt="Fermata — Mantén activos tus altavoces y auriculares">
</p>

<h1 align="center">Mantén activos tus altavoces y auriculares</h1>

**Fermata** es una aplicación ligera para la bandeja del sistema de Windows. Si tus altavoces o auriculares entran en reposo durante las pausas, puedes perderte una notificación o el inicio de una canción. Fermata envía una señal de volumen muy bajo a la salida que elijas para mantenerla activa.

<p align="center">
  <strong><a href="https://github.com/zaxchou/fermata/releases/download/v2.2.2/Fermata-2.2.2-win-x64.zip">Descargar para Windows x64 · 308 KiB</a></strong>
  · <a href="https://github.com/zaxchou/fermata/releases/tag/v2.2.2">Notas de la versión</a>
  · <a href="https://github.com/zaxchou/fermata/releases/download/v2.2.2/Fermata-2.2.2-SHA256.txt">SHA-256</a>
</p>

<p align="center">
  <img src="./assets/readme/audio-en.png" width="424" alt="Fermata envía ruido rosa a −60 dBFS a la salida predeterminada en Wine">
</p>

## Primeros pasos

1. Descomprime el ZIP en una carpeta permanente en **Windows 10 22H2 o Windows 11 (x64)**. Cierra la versión anterior si está en uso.
2. **Baja el volumen**, sobre todo si llevas auriculares, y ejecuta `Fermata.exe`. La primera vez se reproduce **ruido rosa a −60 dBFS** en la salida predeterminada. La versión portátil no requiere instalación y carece de firma digital.
3. Haz clic en el nombre del dispositivo en la parte superior y elige tus altavoces. La señal seguirá en ellos aunque cambies la salida de Windows a los auriculares. Cierra la ventana para dejar la aplicación en la bandeja.

Para comprobarlo, detén las demás reproducciones y espera más de lo que suele tardar el dispositivo en entrar en reposo. Reproduce un sonido breve y comprueba si oyes el principio.

## Pensada para funcionar en segundo plano

- **Uso eficiente de memoria.** Fermata usa Win32 y WASAPI en modo compartido. No requiere Python ni WebView2. A 44,1 o 48 kHz, el [búfer de ruido rosa](./native/src/signal.rs) predeterminado ocupa 32 KiB. Activa **Settings → Start in tray** para evitar dibujar la ventana al iniciar. En **Diagnostics** puedes consultar la memoria total del proceso.
- **Un perfil por salida.** Elige ruido rosa, ruido blanco o un tono sinusoidal y guarda el nivel de cada dispositivo. Si se desconecta, Fermata intenta reconectarlo. También puedes seguir la salida predeterminada de Windows.
- **Atenuación automática opcional.** Al detectar otro sonido, reduce la señal y la recupera tras tres segundos de silencio. Solo lee el nivel de pico de la salida, sin grabar audio.
- **Control desde la bandeja.** Puedes iniciar la aplicación al entrar en Windows, pausar y reanudar la señal y elegir el tema claro u oscuro. La interfaz está disponible en inglés y chino simplificado.
- **Actualizaciones.** Actualiza manualmente una vez si usas la versión 2.1.0 o anterior, o si falla la descompresión en 2.2.0 o 2.2.1. Desde la versión 2.2.2, Fermata descomprime las actualizaciones sin usar el tar del sistema. Abre **About & updates** desde los ajustes o el menú de la bandeja para consultar la versión, buscar actualizaciones o visitar GitHub. Activa **Auto-update** para buscar nuevas versiones estables a diario, instalarlas y reiniciar la aplicación automáticamente. Esta opción está desactivada por defecto.

## Compatibilidad

Fermata ayuda si **el silencio activa el modo de reposo**. No anula temporizadores fijos de apagado, sensores de uso ni apagados por batería baja. Mantener activos los auriculares Bluetooth puede reducir su autonomía.

Si el dispositivo sigue entrando en reposo, sube el nivel paso a paso. Prueba los pulsos periódicos solo si hace falta. Los pulsos y tonos sinusoidales pueden oírse. La captura se tomó con una salida virtual en Wine. El consumo de memoria depende del sistema.

---

[Guía de uso (chino e inglés)](./native/README.md) · [Guía de Python 1.x (inglés)](https://github.com/zaxchou/fermata/blob/v1.0.6/README.md) · [MIT](./LICENSE)
