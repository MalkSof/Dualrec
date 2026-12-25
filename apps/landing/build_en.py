"""Genera en/index.html (inglés) a partir de index.html (español).

La página en español es la fuente: se edita index.html a mano y después se corre
    python build_en.py
Si un texto de index.html cambia y no tiene traducción acá, el script falla y
dice cuál falta, para que las dos versiones no se desfasen.
"""
import io
import re
import sys

SITE = "https://dualrec.malkadigital.com/"

# (español, inglés). Se reemplazan en este orden; cada uno tiene que aparecer.
PAIRS = [
    # Instalación por comando
    ("<b>Instalalo en segundos</b> con un comando:", "<b>Install it in seconds</b> with one command:"),
    ("Pegá esto en <b>PowerShell</b>:", "Paste this into <b>PowerShell</b>:"),
    ('data-goatcounter-title="Copió el comando de instalación">Copiar</button>',
     'data-goatcounter-title="Copied the install command">Copy</button>'),
    ("Tocá la tecla <b>Windows</b>, escribí <b>PowerShell</b> y abrilo. Pegá el comando y apretá Enter: se instala y se abre solo, sin avisos de Windows.",
     "Press the <b>Windows</b> key, type <b>PowerShell</b> and open it. Paste the command and press Enter: it installs and opens by itself, with no Windows warnings."),
    ("¿Sin PowerShell? <a", "No PowerShell? <a"),
    (">Bajá el instalador</a> (Windows va a avisar que no está firmado: “Más información” → “Ejecutar de todas formas”).",
     ">Download the installer</a> (Windows will warn that it isn't signed: “More info” → “Run anyway”)."),
    ("Gratis · sin cuenta ni registro · las grabaciones quedan en tu computadora · <a href=\"https://github.com/MalkSof/Dualrec\">código abierto</a>",
     "Free · no account or sign-up · recordings stay on your computer · app in English and Spanish · <a href=\"https://github.com/MalkSof/Dualrec\">open source</a>"),
    ('<a class="link install" href="#comando">Instalar</a>', '<a class="link install" href="#comando">Install</a>'),
    ('b.textContent = "¡Copiado!";', 'b.textContent = "Copied!";'),
    ('b.textContent = "Copiar"; }', 'b.textContent = "Copy"; }'),
    ('<html lang="es">', '<html lang="en">'),
    ("<title>Dualrec: grabador de pantalla y cámara gratis para Windows</title>",
     "<title>Dualrec: free screen and webcam recorder for Windows</title>"),
    ("Grabador gratis para Windows que guarda pantalla, cámara, micrófono y audio del sistema en archivos separados. Sin registro ni marca de agua.",
     "Free Windows recorder that saves screen, webcam, microphone and system audio as separate files. No sign-up, no watermark."),
    (f'<link rel="canonical" href="{SITE}" />', f'<link rel="canonical" href="{SITE}en/" />'),
    ('content="Dualrec — Grabar pantalla y cámara por separado"', 'content="Dualrec — Record your screen and webcam as separate files"'),
    ("Una grabación, cuatro archivos sincronizados: pantalla, cámara, micrófono y audio del sistema. Gratis para Windows.",
     "One recording, four synced files: screen, camera, microphone and system audio. Free for Windows."),
    ('<meta property="og:locale" content="es_AR" />\n    <meta property="og:locale:alternate" content="en_US" />',
     '<meta property="og:locale" content="en_US" />\n    <meta property="og:locale:alternate" content="es_AR" />'),
    (f'<meta property="og:url" content="{SITE}" />', f'<meta property="og:url" content="{SITE}en/" />'),
    ("assets/og-es.png", "assets/og-en.png"),
    ("Dualrec: pantalla, cámara, micrófono y audio del sistema en cuatro archivos separados", "Dualrec: screen, camera, microphone and system audio in four separate files"),
    ("Grabador de pantalla y cámara que guarda pantalla, cámara, micrófono y audio del sistema en archivos separados y sincronizados.",
     "Screen and webcam recorder that saves screen, camera, microphone and system audio as separate, synced files."),
    ("<!-- Datos estructurados: le dicen a Google qué es Dualrec y habilitan las preguntas frecuentes en los resultados. -->",
     "<!-- Structured data: tells search engines what Dualrec is and enables FAQ rich results. -->"),
    ('"inLanguage": "es"', '"inLanguage": "en"'),
    (f'"url": "{SITE}",', f'"url": "{SITE}en/",'),
    # Preguntas frecuentes (aparecen en los datos estructurados y en la página)
    ("¿Cómo grabo la pantalla y la cámara por separado?", "How do I record my screen and webcam separately?"),
    ("Abrí Dualrec, elegí la pantalla o ventana y la cámara, y apretá Grabar. Al cortar quedan dos videos distintos, screen.mp4 y camera.mp4, además del audio del micrófono y del sistema en archivos aparte.",
     "Open Dualrec, pick the screen or window and the camera, and press Record. When you stop you get two separate videos, screen.mp4 and camera.mp4, plus the microphone and system audio as their own files."),
    ("Abrí Dualrec, elegí la pantalla o ventana y la cámara, y apretá Grabar. Al cortar quedan dos videos distintos, <code>screen.mp4</code> y <code>camera.mp4</code>, además del audio del micrófono y del sistema en archivos aparte.",
     "Open Dualrec, pick the screen or window and the camera, and press Record. When you stop you get two separate videos, <code>screen.mp4</code> and <code>camera.mp4</code>, plus the microphone and system audio as their own files."),
    ("¿Dualrec es gratis?", "Is Dualrec free?"),
    ("Sí. Grabar en tu computadora es gratis, sin registro y sin marca de agua.", "Yes. Recording on your computer is free, with no sign-up and no watermark."),
    ("¿Las pistas quedan sincronizadas?", "Do the tracks stay in sync?"),
    ("Sí. Todas las pistas comparten el mismo reloj: arrancan en el mismo instante y duran lo mismo, así que en el editor se alinean poniéndolas al inicio de la línea de tiempo.",
     "Yes. All tracks share one clock: they start at the same instant and have the same length, so in your editor you just drop them at the start of the timeline and they line up."),
    ("¿Es una alternativa a Loom o a OBS?", "Is it an alternative to Loom or OBS?"),
    ('Sirve para lo mismo que usás un grabador de pantalla con cámara, pero con otro resultado: en vez de un solo video con la cámara pegada, te deja cada fuente en su archivo. Es más simple que OBS (no hay escenas que configurar) y, a diferencia de Loom, graba en tu computadora sin cuenta ni límite de tiempo. <a href="blog/alternativa-gratis-a-loom-windows/">Comparación completa con Loom</a>.</p>',
     'It covers the same job as a screen recorder with a webcam overlay, with a different result: instead of one video with the camera burned in, you get each source as its own file. It is simpler than OBS (no scenes to set up) and, unlike Loom, it records on your computer with no account and no time limit. <a href="blog/free-loom-alternative-windows/">Full comparison with Loom</a>.</p>'),
    ("Sirve para lo mismo que usás un grabador de pantalla con cámara, pero con otro resultado: en vez de un solo video con la cámara pegada, te deja cada fuente en su archivo. Es más simple que OBS (no hay escenas que configurar) y, a diferencia de Loom, graba en tu computadora sin cuenta.",
     "It covers the same job as a screen recorder with a webcam overlay, with a different result: instead of one video with the camera burned in, you get each source as its own file. It is simpler than OBS (no scenes to set up) and, unlike Loom, it records on your computer with no account."),
    ("¿En qué se diferencia de otros grabadores de pantalla?", "How is it different from other screen recorders?"),
    ("La mayoría entrega un solo video con la cámara ya pegada encima de la pantalla. Dualrec entrega cada fuente en su archivo, para que decidas en la edición dónde va la cámara, cuándo se ve y cómo suena cada audio.",
     "Most of them give you a single video with the camera already burned on top of the screen. Dualrec gives you each source as its own file, so you decide in the edit where the camera goes, when it shows and how each audio sounds."),
    ("¿Funciona en Mac?", "Does it work on Mac?"),
    ("Por ahora Dualrec funciona en Windows 10 y 11. La versión para macOS está planeada.", "For now Dualrec runs on Windows 10 and 11. A macOS version is planned."),
    ("¿Necesito internet para grabar?", "Do I need internet to record?"),
    ("No. Dualrec graba sin conexión y los archivos quedan en tu computadora.", "No. Dualrec records offline and the files stay on your computer."),
    ("¿Con qué programas puedo editar las grabaciones?", "Which editors can open the recordings?"),
    ("Con cualquier editor de video. Los videos son MP4 con H.264 y los audios M4A con AAC, formatos que abren DaVinci Resolve, Premiere, CapCut y el resto de los editores habituales.",
     "Any video editor. Videos are MP4 with H.264 and audio is M4A with AAC, formats that DaVinci Resolve, Premiere, CapCut and every common editor can open."),
    # Rutas: la versión en inglés vive en /en/
    ('href="assets/', 'href="../assets/'),
    ('src="assets/', 'src="../assets/'),
    ('<a class="link lang keep" href="en/" hreflang="en" lang="en">English</a>', '<a class="link lang keep" href="../" hreflang="es" lang="es">Español</a>'),
    # Blog: los enlaces href="blog/" y href="blog/feed.xml" son relativos y no se tocan,
    # así que en /en/ apuntan solos a /en/blog/ (el blog en inglés lo genera build_blog.py).
    ('title="Blog de Dualrec"', 'title="Dualrec blog"'),
    # Menú
    ('<a class="link" href="#pistas">Pistas</a>', '<a class="link" href="#pistas">Tracks</a>'),
    ('<a class="link" href="#funciones">Funciones</a>', '<a class="link" href="#funciones">Features</a>'),
    ('<a class="link" href="#proximamente">Lo que viene</a>', '<a class="link" href="#proximamente">Roadmap</a>'),
    ('<a class="link" href="#preguntas">Preguntas</a>', '<a class="link" href="#preguntas">FAQ</a>'),
    # Portada
    ("Gratis para Windows 10 y 11", "Free for Windows 10 and 11"),
    ("<h1>Grabá tu pantalla y tu cámara <em>por separado</em>.</h1>", "<h1>Record your screen and webcam <em>as separate files</em>.</h1>"),
    ("Dualrec graba pantalla, cámara, micrófono y audio del sistema en cuatro archivos", "Dualrec records screen, camera, microphone and system audio as four synced"),
    ("sincronizados. Editás cada uno como quieras, sin la cámara pegada encima del video.", "files. Edit each one however you like, with no camera burned on top of the video."),
    # Mini editor de la portada
    ("Probá cómo se acomoda la cámara", "Try where the camera goes"),
    (">Burbuja</button>", ">Bubble</button>"),
    (">Reel vertical</button>", ">Vertical Reel</button>"),
    (">Sin cámara</button>", ">No camera</button>"),
    ("Arrastrá la cámara: es un archivo aparte, así que la ponés donde quieras después de grabar.",
     "Drag the camera: it is its own file, so you put it wherever you want after recording."),
    ("// Mini editor de la portada: cambia el formato y deja arrastrar la cámara.", "// Hero mini editor: switches the layout and lets you drag the camera."),
    # Barra flotante
    ("Siempre sabés cuánto vas", "Always know how long you have been recording"),
    ("Mientras grabás, una barra chica queda por encima de todo con el tiempo, la pausa y el corte. La ves aunque Dualrec esté minimizado, y no aparece en el video.",
     "While you record, a small bar stays on top of everything with the time, pause and stop. You see it even with Dualrec minimized, and it does not show up in the video."),
    ("Si el micrófono no capta nada, te avisa en el momento y no cuando ya terminaste la clase.",
     "If the microphone is not picking anything up, it tells you right then, not after you finish the class."),
    ("<small>Clase 3</small>", "<small>Lesson 3</small>"),
    # Pistas
    ("Una grabación, cuatro archivos", "One recording, four files"),
    ("Cada fuente se guarda en su propio archivo, en una carpeta por grabación. Todos arrancan en", "Each source is saved to its own file, in one folder per recording. They all start at"),
    ("el mismo instante y duran lo mismo: en el editor los ponés al inicio de la línea de tiempo", "the same instant and have the same length: drop them at the start of your timeline"),
    ("y ya están alineados.", "and they are already aligned."),
    ("Una pantalla entera o una sola ventana, hasta 60 cuadros por segundo.", "A full screen or a single window, at up to 60 frames per second."),
    ("Tu cámara a resolución completa, para ubicarla y recortarla donde quieras.", "Your camera at full resolution, to place and crop wherever you want."),
    ("Tu voz sola, para limpiarla o subirle el volumen sin tocar el resto.", "Your voice on its own, to clean it up or boost it without touching the rest."),
    ("Lo que suena en la computadora, separado del micrófono.", "Whatever plays on the computer, separate from the microphone."),
    # Para qué sirve
    ("Para qué sirve", "What people use it for"),
    ("<h3>Tutoriales y cursos</h3>", "<h3>Tutorials and courses</h3>"),
    ("Mostrás la pantalla completa cuando explicás un paso y tu cara cuando hablás. Lo decidís al editar, no al grabar.", "Show the full screen when you explain a step and your face when you talk. You decide in the edit, not while recording."),
    ("<h3>Demos de producto</h3>", "<h3>Product demos</h3>"),
    ("Grabás una vez y armás la versión horizontal para YouTube y la vertical para reels con la cámara en otro lugar.", "Record once and cut a horizontal version for YouTube and a vertical one for shorts, with the camera somewhere else."),
    ("<h3>Clases y presentaciones</h3>", "<h3>Classes and presentations</h3>"),
    ("Si la cámara tapa algo de la diapositiva, la movés o la sacás en ese tramo sin volver a grabar.", "If the camera covers part of a slide, move it or remove it for that part without recording again."),
    ("<h3>Videos con buen audio</h3>", "<h3>Videos with clean audio</h3>"),
    ("Tu voz y el sonido de la computadora van en archivos distintos: le bajás el volumen a uno sin arruinar el otro.", "Your voice and the computer sound are separate files: lower one without ruining the other."),
    # Claude / IA
    ('<a class="link" href="#ia">IA</a>', '<a class="link" href="#ia">AI</a>'),
    ("<h2>Pedile el video a Claude</h2>", "<h2>Ask Claude for the video</h2>"),
    ("Dualrec trae un conector MCP para Claude. Como cada fuente está en su archivo, la IA arma el video por vos: le escribís qué querés y exporta el MP4 en tu computadora.",
     "Dualrec ships with an MCP connector for Claude. Because each source is its own file, the AI builds the video for you: write what you want and it exports the MP4 on your computer."),
    ("Ejemplo de pedido a Claude", "Example request to Claude"),
    ("Hacé un reel vertical con la parte donde muestro el panel. Pantalla arriba, cámara abajo y sacá los silencios.",
     "Make a vertical Reel from the part where I show the dashboard. Screen on top, camera below, and cut the silences."),
    ("Listo: <code>reel.mp4</code>, 28 segundos, 1080 × 1920. Quedó en la carpeta <code>exports</code> de la grabación.",
     "Done: <code>reel.mp4</code>, 28 seconds, 1080 × 1920. It is in the recording's <code>exports</code> folder."),
    ("<b>Videos largos</b><span>Horizontal para YouTube, con la cámara en una burbuja o al costado y los silencios afuera.</span>",
     "<b>Long videos</b><span>Horizontal for YouTube, with the camera in a bubble or on the side and the silences removed.</span>"),
    ("<b>Reels, Shorts y TikToks</b><span>Vertical, con la pantalla arriba y la cámara abajo, y zoom para que el texto se lea en el celular.</span>",
     "<b>Reels, Shorts and TikToks</b><span>Vertical, with the screen on top and the camera below, zoomed so text is readable on a phone.</span>"),
    ("<b>Título, subtítulos y audio</b><span>Título de gancho, subtítulos pegados y el volumen nivelado para redes.</span>",
     "<b>Title, captions and audio</b><span>A hook title, burned-in captions and loudness leveled for social networks.</span>"),
    ('<b>Transcripción incluida</b><span>Pasa tu voz a texto y a subtítulos sin subir el audio. <a href="blog/transcribir-audio-a-texto-gratis-windows/">Cómo transcribir gratis</a>',
     '<b>Transcription included</b><span>Turns your speech into text and captions without uploading the audio. <a href="blog/transcribe-recording-free-offline-windows/">How to transcribe for free</a>'),
    ("<b>Todo en tu computadora</b><span>Se conecta con un botón desde la app. Los videos no se suben a ningún lado.</span>",
     "<b>All on your computer</b><span>It connects with one button from the app. Videos are not uploaded anywhere.</span>"),
    ('<a href="blog/editar-videos-con-claude-ia-mcp/">Cómo conectarlo y qué le podés pedir →</a>',
     '<a href="blog/edit-videos-with-claude-ai-mcp/">How to connect it and what you can ask for →</a>'),
    # Funciones
    ("Hecho para grabar sin pensar en la grabación", "Built so you can record without thinking about recording"),
    ("Burbuja de cámara flotante", "Floating camera bubble"),
    ("Te ves mientras grabás, la movés a donde no moleste y cambia de tamaño con doble clic.", "See yourself while you record, move it out of the way and resize it with a double click."),
    ("La app no sale en el video", "The app stays out of the video"),
    ("Dualrec y la burbuja quedan fuera de la grabación de pantalla. Se puede desactivar.", "Dualrec and the bubble are left out of the screen recording. You can turn this off."),
    ("Atajos desde cualquier programa", "Shortcuts from any app"),
    ("graba o corta y <kbd>Ctrl</kbd>", "starts or stops and <kbd>Ctrl</kbd>"),
    ("pausa, sin volver a la ventana de Dualrec.", "pauses, without going back to the Dualrec window."),
    ("Pausa que no desincroniza", "Pause that keeps everything in sync"),
    ("Al pausar, las cuatro pistas saltan el mismo tramo. Siguen alineadas al reanudar.", "When you pause, all four tracks skip the same stretch. They are still aligned when you resume."),
    ("Usa tu placa de video", "Uses your graphics card"),
    ("Codifica en H.264 por hardware con NVIDIA, Intel o AMD, y por procesador si no hay.", "Encodes H.264 in hardware with NVIDIA, Intel or AMD, and on the CPU when there is none."),
    ("Si se cierra, no perdés lo grabado", "If it closes, you keep what you recorded"),
    ("Cada pista se escribe en disco desde el primer segundo y se puede reproducir aunque la app se cierre a la mitad.", "Each track is written to disk from the first second and still plays even if the app closes halfway."),
    # Cómo se usa
    ("<h2>Cómo se usa</h2>", "<h2>How it works</h2>"),
    ("<b>Elegí qué grabar</b><span>Pantalla o ventana, cámara, micrófono y audio del sistema. Cada uno se prende o se apaga por separado.</span>",
     "<b>Pick what to record</b><span>Screen or window, camera, microphone and system audio. Each one turns on or off on its own.</span>"),
    ("<b>Cortá y abrí la carpeta</b><span>Los archivos quedan en <code>Videos\\Dualrec</code>, una carpeta por grabación, listos para tu editor.</span>",
     "<b>Stop and open the folder</b><span>The files are in <code>Videos\\Dualrec</code>, one folder per recording, ready for your editor.</span>"),
    ("<b>Apretá Grabar</b><span>Una cuenta regresiva te da tiempo para acomodarte. Podés pausar las veces que quieras.</span>", "<b>Press Record</b><span>A countdown gives you time to get ready. Pause as many times as you want.</span>"),
    ("Dualrec grabando: indicador REC con el tiempo y botones de pausar y cortar", "Dualrec while recording: REC indicator with the elapsed time and pause and stop buttons"),
    # Lista de espera
    ("<!-- Lista de espera. Queda oculta hasta que data-action y data-field apunten a un formulario. -->", "<!-- Waitlist. Hidden until data-action and data-field point to a form. -->"),
    ("<small>Lista de espera</small>", "<small>Waitlist</small>"),
    ("<h3>Compartí tu grabación con un link</h3>", "<h3>Share your recording with a link</h3>"),
    ("Estamos armando la versión para compartir: cortás la grabación y tenés un link para mandar. Dejá tu mail y te avisamos cuando esté lista.",
     "We are building the sharing version: stop the recording and get a link to send. Leave your email and we will tell you when it is ready."),
    ("¡Listo! Te avisamos apenas esté.", "Done! We will email you as soon as it is ready."),
    ("No se pudo enviar. Probá de nuevo en un rato.", "It could not be sent. Please try again in a while."),
    ('<label for="wait-mail">Tu mail</label>', '<label for="wait-mail">Your email</label>'),
    ("vos@ejemplo.com", "you@example.com"),
    ('<button class="btn primary" type="submit">Avisame</button>', '<button class="btn primary" type="submit">Notify me</button>'),
    ("Un solo mail cuando salga. Nada de spam.", "One email when it launches. No spam."),
    # Lo que viene
    ("<h2>Lo que viene</h2>", "<h2>Roadmap</h2>"),
    ("Dualrec empieza como grabador. El plan es que cada video se pueda compartir y consultar.", "Dualrec starts as a recorder. The plan is for every video to be shareable and searchable."),
    ("<small>En desarrollo</small>", "<small>In progress</small>"),
    ("<small>Planeado</small>", "<small>Planned</small>"),
    ("Link para compartir", "Share link"),
    ("La grabación se sube mientras grabás y al cortar tenés un link con reproductor web, con la cámara en una burbuja que se puede ocultar.",
     "The recording uploads while you record, and when you stop you get a link with a web player, with the camera in a bubble you can hide."),
    ("Resumen y capítulos", "Summary and chapters"),
    ("Cada video con un resumen y capítulos generados automáticamente.", "Every video with an automatically generated summary and chapters."),
    ("Preguntale a tus videos", "Ask your videos"),
    ("Buscá en lenguaje natural y saltá al minuto exacto donde lo explicaste.", "Search in plain language and jump to the exact minute where you explained it."),
    ("<h2>Preguntas frecuentes</h2>", "<h2>Frequently asked questions</h2>"),
    # Descarga y pie
    ("<h2>Probalo ahora</h2>", "<h2>Try it now</h2>"),
    ("Gratis, sin registro. Para Windows 10 y 11.", "Free, no sign-up. For Windows 10 and 11."),
    ("El estudio que hace Dualrec", "The studio behind Dualrec"),
    ("<h2>¿Tu negocio necesita su propio sistema?</h2>", "<h2>Does your business need its own software?</h2>"),
    ("Diseñamos y desarrollamos software a medida que automatiza tus procesos, te ahorra tiempo y te ayuda a crecer.",
     "We design and build custom software that automates your processes, saves you time and helps you grow."),
    ("<h3>Software a medida</h3>", "<h3>Custom software</h3>"),
    ("Sistemas de gestión, plataformas y aplicaciones hechas para la forma en que trabajás.", "Management systems, platforms and apps built around the way you work."),
    ("<h3>Tiendas online</h3>", "<h3>Online stores</h3>"),
    ("Tiendas listas para vender, con la experiencia de compra cuidada en cada detalle.", "Stores that are ready to sell, with a carefully crafted shopping experience."),
    ("<h3>Sitios web</h3>", "<h3>Websites</h3>"),
    ("Sitios modernos que comunican tu marca y convierten visitantes en clientes.", "Modern sites that present your brand and turn visitors into customers."),
    ("Primera reunión sin costo", "Free first meeting"),
    ("Respuesta rápida y trato directo", "Fast replies, direct contact"),
    ("Te asesoramos aunque tu idea recién empiece", "We advise you even if your idea is just starting"),
    ("Contanos tu proyecto", "Tell us about your project"),
    ("Ver proyectos", "See our work"),
    ("Dualrec · hecho por <a", "Dualrec · made by <a"),
    ('<a href="blog/convertir-clase-grabada-en-reels/">De clase grabada a reels</a>', '<a href="blog/turn-recorded-class-into-reels/">Recorded class to reels</a>'),
    ('<a href="blog/alternativa-gratis-a-loom-windows/">Alternativa gratis a Loom</a>', '<a href="blog/free-loom-alternative-windows/">Free Loom alternative</a>'),
    ("Código en GitHub", "Code on GitHub"),
    (">Versiones<", ">Releases<"),
]

# Letras que solo deberían quedar si algo no se tradujo.
LEFTOVER = re.compile(r"[áéíóúñ¿¡]", re.I)


def main() -> int:
    src = io.open("index.html", encoding="utf-8").read()
    # Lo que está entre estas marcas es solo para la versión en español (el video está en español).
    out = re.sub(r"\s*<!-- solo-es -->.*?<!-- /solo-es -->", "", src, flags=re.S)
    missing = []
    for es, en in PAIRS:
        if es not in out:
            missing.append(es)
        out = out.replace(es, en)
    left = sorted({line.strip() for line in out.splitlines() if LEFTOVER.search(line) and 'lang="es"' not in line})
    if missing or left:
        for m in missing:
            print("No aparece en index.html:", m[:90])
        for line in left:
            print("Quedó sin traducir:", line[:110])
        return 1
    io.open("en/index.html", "w", encoding="utf-8", newline="\n").write(out)
    print("en/index.html generado")
    return 0


if __name__ == "__main__":
    sys.exit(main())
