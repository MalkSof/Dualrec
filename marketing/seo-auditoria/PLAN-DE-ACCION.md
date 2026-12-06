# Plan de acción SEO de Dualrec (3 de diciembre de 2026)

Ordené las tareas por lo que más rinde para un dominio nuevo sin autoridad. Primero van los arreglos rápidos y después las inversiones más grandes.

Cada tarea dice:
- **Dónde:** qué parte del sitio o de afuera hay que tocar.
- **Esfuerzo:** cuánto lleva.
- **Depende de / destraba:** qué otras tareas necesita o habilita.
- **Cómo saber si falló:** qué tendría que pasar para darla por fallida.
- **Señal temprana:** qué mirar antes de que lleguen los resultados de fondo.

## Arreglos rápidos (esta semana)

### 1. Obligar a usar HTTPS
- **Dónde:** GitHub → Settings → Pages → "Enforce HTTPS".
- **Esfuerzo:** 1 minuto.
- **Depende de / destraba:** no depende de nada; habilita que el navegador fuerce siempre HTTPS (HSTS).
- **Cómo saber si falló:** si `curl -I http://dualrec.malkadigital.com/` sigue dando 200 en vez de 301.
- **Señal temprana:** la respuesta 301 de ese mismo comando.

### 2. Acortar títulos y descripciones
- **Dónde:**
  - `index.html`: líneas 6 y 7.
  - `build_en.py`: los pares de traducción de esas dos líneas.
  - El encabezado de `posts/alternativa-loom.*.html`.
- **Esfuerzo:** 20 minutos. Los textos propuestos están en `fixes/04-titles-and-descriptions.csv`.
- **Depende de / destraba:** nada.
- **Cómo saber si falló:** si el CTR de la nota de Loom sigue en 0% con más de 100 impresiones.
- **Señal temprana:** en Search Console, el CTR de las búsquedas "loom alternative".

### 3. Pedir la indexación de la nota de Loom y de la home
- **Dónde:** Search Console → Inspección de URLs.
- **Esfuerzo:** 5 minutos.
- **Depende de / destraba:** conviene hacerlo después de la tarea 2.
- **Cómo saber si falló:** si el título nuevo no aparece en Google a los 14 días.
- **Señal temprana:** la fecha de "Último rastreo" en la inspección de la URL.

### 4. Alta en Glama y mcp.so, y después el PR en awesome-mcp-servers
- **Dónde:** directorios externos. Los pasos están en `marketing/directorios-mcp.md`.
- **Esfuerzo:** 30 minutos con tu cuenta de GitHub. Del PR me encargo yo.
- **Depende de / destraba:** el PR necesita que Glama ya tenga la ficha. Destraba las tareas 7 y 8.
- **Cómo saber si falló:** si el PR no se aprueba en 3 semanas.
- **Señal temprana:** que la ficha de Glama esté publicada y lleguen visitas desde glama.ai en GoatCounter.

### 5. Ficha en AlternativeTo como alternativa a Loom y a OBS
- **Dónde:** alternativeto.net, con tu cuenta.
- **Esfuerzo:** 20 minutos.
- **Depende de / destraba:** destraba la tarea 8.
- **Cómo saber si falló:** si a los 30 días no aparece en la lista "Loom alternatives".
- **Señal temprana:** visitas desde alternativeto.net en GoatCounter.

## Inversiones de fondo (próximas 4 semanas)

### 6. Convertir la nota de Loom en un listado honesto: "5 alternativas gratis a Loom (2026)"
- **Qué lleva:** OBS, ShareX, Clipchamp, ScreenPal y Dualrec, con una columna de "límites del plan gratis". La tabla Dualrec vs Loom se mantiene como diferencial.
- **Dónde:** `posts/alternativa-loom.en.html` y `posts/alternativa-loom.es.html`, conservando la misma dirección.
- **Esfuerzo:** medio día. Lo puedo escribir yo.
- **Depende de / destraba:** depende de la tarea 2.
- **Cómo saber si falló:** si a las 4 semanas el CTR sigue en 0% y la posición media no mejora.
- **Señal temprana:** la posición media en Search Console.

### 7. Nota central en español: "Cómo convertir una clase grabada en reels" (nicho infoproductores)
- **Qué lleva:** una nota central y 3 o 4 notas satélite:
  - el paso a paso con Claude;
  - subtítulos automáticos;
  - cómo cortar los silencios;
  - de nota de voz a video, con el modo solo audio.
- **Dónde:** `posts/`, armado con `build_blog.py`.
- **Esfuerzo:** 2 o 3 días. Lo puedo escribir yo.
- **Depende de / destraba:** va de la mano del post de los 5 reels gratis, que sirve como validación real.
- **Cómo saber si falló:** si a las 6 semanas tiene menos de 10 impresiones.
- **Señal temprana:** búsquedas nuevas en Search Console que contengan "clase" o "reels".

### 8. Diferenciar la marca y unificar la identidad
- **Qué lleva:**
  - "Dualrec screen recorder" en el título y el H1;
  - datos estructurados de Organization con enlaces a los perfiles reales (`fixes/01-...jsonld`);
  - un README en inglés;
  - el reel de 19 segundos subido a YouTube.
- **Esfuerzo:** medio día.
- **Depende de / destraba:** necesita que confirmes qué perfiles reales tiene Malka Digital.
- **Cómo saber si falló:** si en la revisión del 2 de enero de 2027 Dualrec sigue sin aparecer en ninguna de las 6 búsquedas de prueba.
- **Señal temprana:** en Search Console, impresiones para "dualrec".

### 9. Autor con nombre y pruebas reales
- **Qué lleva:**
  - firma con tu nombre y bio en las notas;
  - capturas reales de la app;
  - un ejemplo de reel generado con Claude;
  - números medidos, como peso de archivos y uso de CPU.
- **Esfuerzo:** 1 día.
- **Depende de / destraba:** necesita fotos y datos tuyos.
- **Cómo saber si falló:** no se puede medir de forma aislada. Es una mejora de confianza.
- **Señal temprana:** el tiempo que la gente pasa en la página, según GoatCounter.

### 10. Velocidad
- **Qué lleva:** pasar las PNG a WebP, bajar los reels a menos de 3 MB y reservar el espacio del aviso de idioma para que no mueva la página.
- **Esfuerzo:** 2 horas.
- **Cómo saber si falló:** si PageSpeed Insights móvil da menos de 80 después de los cambios.
- **Señal temprana:** el puntaje de PageSpeed Insights.

## Revisión a los 30 días: 2 de enero de 2027

- **Search Console:** impresiones, clics y CTR de la nota de Loom y de la nota nueva sobre clases.
- **Búsquedas con IA:** volver a correr las 6 búsquedas de prueba.
- **Descargas:** comparar con las 18 de hoy.
- **Enlaces:** cuántos directorios aceptaron a Dualrec.
