Dualrec para Windows.

- Graba pantalla (o una ventana), cámara, micrófono y audio del sistema en archivos separados y sincronizados: `screen.mp4`, `camera.mp4`, `mic.m4a` y `system.m4a`.
- Burbuja de cámara siempre visible, pausa y atajos globales: Ctrl + Alt + R para grabar o cortar, Ctrl + Alt + P para pausar.
- Vista previa en vivo de la pantalla o ventana elegida, para ver qué se va a grabar.
- **Conector para Claude (MCP).** Desde la sección "Claude (IA)" se conecta con un botón a Claude Desktop (o con un comando a Claude Code). Claude puede listar tus grabaciones, detectar dónde hablás, mirar cuadros de la pantalla y la cámara, y exportar videos horizontales o reels verticales: cámara en burbuja, pantalla arriba y cámara abajo, zoom, cortes, silencios afuera, título y subtítulos. Todo se arma en tu computadora y queda en la subcarpeta `exports` de la grabación.
- **En español e inglés.** Se elige solo según el idioma de Windows y se cambia desde Ajustes → Idioma.
- **Nombre para cada grabación.** Antes de grabar escribís un nombre (por ejemplo "Clase 3") y la carpeta se llama así, en vez de llevar la fecha.
- **Corregido en 0.1.7:** la transcripción ya no pierde las últimas palabras de algunas frases. Si transcribiste con la 0.1.6, volvé a transcribir. / **Fixed in 0.1.7:** transcripts no longer lose the last words of some sentences.
- **Nuevo en 0.1.6: transcripción en tu compu.** Tocás "Transcribir" en una grabación y te deja el texto (`transcript.txt`) y los subtítulos con tiempos (`transcript.srt`). El audio no se sube. La primera vez baja el modelo de voz (190 MB) y después funciona sin internet. Claude puede leer esa transcripción para elegir los momentos y poner los subtítulos solo. Necesita un procesador con AVX2. / **New in 0.1.6: on-device transcription.** Click "Transcribe" to get the text and SRT captions. The audio is not uploaded. The first time it downloads the speech model (190 MB). Claude can read the transcript to pick the moments and add the captions.
- **Modo solo audio.** Arriba de todo elegís "Video" o "Solo audio". En solo audio se graba el micrófono (y si querés el sonido de la compu), con una onda en vivo mientras hablás. Después le pedís a Claude que lo convierta en video: arma un reel vertical, un video horizontal o uno cuadrado con fondo en degradé o la imagen que le pases, la onda de tu voz animada, título y subtítulos. Al terminar cada grabación, Dualrec te deja el pedido listo para copiar y pegar en Claude. / **Audio-only mode.** Pick "Audio only" to record just your voice, then ask Claude to turn it into a video with an animated waveform, a title and captions.
- Gratis, sin marca de agua y sin límite de tiempo.

**Instalación:** bajá `Dualrec-setup.exe` y ejecutalo. Windows puede mostrar el aviso de SmartScreen porque el instalador todavía no está firmado: "Más información" → "Ejecutar de todas formas".

Requiere Windows 10 u 11 de 64 bits.
