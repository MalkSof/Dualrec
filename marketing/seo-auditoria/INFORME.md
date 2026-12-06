# Auditoría SEO de dualrec.malkadigital.com

**Fecha:** 3 de diciembre de 2026
**Páginas revisadas:** 14 (inicio en español y en inglés, índices del blog y 10 notas)
**Tipo de sitio:** app de escritorio gratis con un blog bilingüe

## Puntaje general: 74/100

| Área | Peso | Puntaje |
|---|---|---|
| Técnico | 22% | 84 |
| Contenido | 23% | 74 |
| On-page (títulos y tipo de página) | 20% | 68 |
| Datos estructurados | 10% | 82 |
| Velocidad | 10% | 68 (solo laboratorio) |
| Búsqueda con IA | 10% | 68 |
| Imágenes | 5% | 70 |
| Enlaces entrantes | — | sin datos suficientes |

**Conclusión:** la parte técnica del sitio está bien. No hay errores que impidan que Google lo indexe. El problema es que **nadie enlaza al sitio y casi nadie lo conoce**:

- Dualrec no aparece en ninguna de las 6 búsquedas de prueba.
- El nombre choca con otras cosas que se llaman igual: un paper académico, un modo de cámara de JVC y una función de Bosch.
- La nota de Loom tiene otro formato que lo que Google premia para esa búsqueda.

## Lo que está bien

- Las 14 páginas responden sin errores. No hay enlaces rotos ni páginas sueltas fuera del sitemap. Cada página indica cuál es su dirección principal y enlaza correctamente su versión en el otro idioma.
- El HTML es estático, así que no hay riesgo de que Google o los buscadores con IA no puedan leer el contenido.
- `llms.txt` existe y está bien armado. robots.txt deja pasar a todos los buscadores de IA.
- Los datos estructurados son válidos: describen la app, el video y las notas del blog, con su ruta de navegación.
- La nota de Loom responde en la primera pantalla y trae el botón de descarga arriba de todo.
- Las notas no compiten entre sí por las mismas búsquedas. Los 16 casos que marcó el rastreo son traducciones o temas distintos que comparten palabras.

## Problemas, por prioridad

### Alta

1. **El sitio no obliga a usar HTTPS.** Si alguien entra por `http://`, la página carga sin candado. Lo verifiqué: GitHub Pages tiene apagado "Enforce HTTPS". Se arregla en un clic.
2. **La nota de Loom tiene un formato que no coincide con lo que la gente busca.**
   - Cuando alguien busca "free loom alternative", alrededor del 85% de los resultados son listados de varias herramientas: ClickUp, Tella, Movavi o AlternativeTo.
   - Nuestra nota compara solo Dualrec contra Loom. Eso explica las 20 impresiones sin ningún clic.
3. **Casi nadie conoce el sitio ni enlaza a él.**
   - Dualrec no aparece en Glama, mcp.so, awesome-mcp-servers ni AlternativeTo.
   - El repo tiene 0 estrellas y el README está solo en español.
   - El dominio todavía no aparece en Common Crawl, la base pública de rastreo de la web.

### Media

4. **Títulos y descripciones demasiado largos, que Google corta en los resultados.**
   - El título de la home tiene 73 caracteres y su descripción, 202.
   - El título de la nota de Loom en español tiene 86.
   - Las versiones propuestas están en `fixes/04-titles-and-descriptions.csv`.
5. **El autor figura solo como "Malka Digital".** Faltan una persona con nombre, una bio breve y enlaces a sus perfiles.
6. **Falta evidencia de primera mano:** capturas reales, un reel hecho de verdad con Claude y números medidos, como el peso de los archivos o el uso de CPU.
7. **Peso de las imágenes y los videos.**
   - Las imágenes están en PNG; en WebP pesarían bastante menos.
   - Los tres reels pesan unos 8,7 MB cada uno. No se cargan solos al abrir la página, pero conviene bajarlos a menos de 3 MB.
   - En celular, el botón de descarga queda bastante abajo: lo empujan el aviso de idioma y un subtítulo largo.

### Baja e informativa

- Agregar datos estructurados de Organization y WebSite. El bloque listo para pegar está en `fixes/01-organization-website-schema.jsonld`; el logo y los perfiles quedan para confirmar.
- Faltan textos alternativos en algunas imágenes.
- Solo la nota de Loom tiene fecha de actualización.
- GitHub Pages no permite agregar cabeceras de seguridad. No tiene solución en este hosting y no es grave.
- Las preguntas frecuentes marcadas con FAQPage ya no muestran resultados enriquecidos en Google desde mayo de 2026. No hay que hacer nada.

## Datos que corregí de los análisis

- Un análisis dijo que GitHub mostraba la 0.1.3 como última versión. Es incorrecto: la última es la 0.1.5.
- Otro dijo que la nota de Loom no tiene datos estructurados. Sí los tiene: los genera la plantilla del blog.
- Otro pensó que "duelrec" en GoatCounter era un error de tipeo. Es el nombre real de la cuenta, y las visitas se están registrando.

## Limitaciones

- No hay datos de volumen de búsqueda ni de posiciones en Google. Las dificultades son estimaciones según quién aparece en los resultados.
- La velocidad se midió solo en laboratorio, en una compu con poca memoria libre: Lighthouse dio 58 en la home y 70 en la nota, en versión celular. Para confirmarlo hay que medir en PageSpeed Insights.
- Sin claves de Moz o Bing no hay datos de qué sitios enlazan a Dualrec.

Los detalles de cada análisis están en la carpeta de la auditoría, `findings/*.md`.
