# Bitácora del Loop SEO — Dualrec

Memoria del loop. Cada iteración de `/seo-loop` agrega una entrada: qué se midió, qué se
cambió, qué hipótesis se planteó y qué revisar la próxima vez. **No borrar entradas.**

## Formato de cada entrada

```
## Iteración N — YYYY-MM-DD
**Métricas (28 días)** → data/YYYY-MM-DD.json
**Verificación de la iteración anterior**
**Oportunidades**
**Cambios** (rama seo-loop/YYYY-MM-DD)
**Hipótesis**
**Para revisar la próxima**
```

---

## Iteración 1 — 2026-12-06 (línea de base)

**Métricas (2026-11-08 → 2026-12-05)** → `data/2026-12-05.json`
- Clics **0** · Impresiones **92** · Pos. media **25,5** · 12 queries, 8 páginas.
- `queryCoverage` **0,60**: se puede diagnosticar por query.
- Impresiones diarias: 0 hasta el 24/11, después entre 4 y 13 por día. El sitio recién empieza a aparecer.
- Descargas en GitHub: 19 en total.

**Por página**
| Página | Imp. | Pos. |
|---|---|---|
| /en/blog/free-loom-alternative-windows/ | 67 | 24,1 |
| /en/blog/why-record-separate-tracks/ | 8 | 53,1 |
| /en/blog/record-screen-and-webcam-separately-windows/ | 6 | 30,5 |
| /en/blog/vertical-shorts-reels-tiktok-from-screen-recording/ | 6 | 15,7 |
| resto | ≤ 3 | — |

**Queries:** todas del cluster Loom y todas a la nota de Loom en inglés: "loom alternative"
(18 imp, pos 23), "free loom alternative" (9, 23), "free alternative to loom" (8, 26),
"loom alternatives" (5, 23), "loom alternatives free" (4, 10).

**Indexación (inspección de URL)**
- Las dos notas de Loom: indexadas, pero **último rastreo 24/11**. Google todavía tiene la versión
  anterior al listado de 5 alternativas (publicado el 3/12).
- Clase a reels EN: indexada (5/12). Clase a reels ES: **rastreada, sin indexar**.

**Oportunidades**
1. **Striking distance: cluster Loom en pos. 21–25.** Es el único lugar donde Google nos está
   probando. La página se reescribió el 3/12 y no se volvió a rastrear: **congelada** (regla 3).
2. **Enlazado interno:** la nota de Loom tenía **0 enlaces entrantes** desde otras notas.
3. **Contenido nuevo** alrededor del cluster que ya tracciona, y una búsqueda grande donde Dualrec
   resuelve un problema real.

**Cambios** (rama `seo-loop/2026-12-05`)
- Nota nueva `loom-vs-obs` (ES y EN): intención "versus", no la cubre el listado. Linkea al listado.
- Nota nueva `grabar-google-meet` (ES `grabar-reunion-google-meet-gratis-windows`, EN
  `record-google-meet-free-windows`): Meet no graba en cuentas gratis; Dualrec sí, con audio del
  sistema aparte.
- `posts/grabar-separado.{es,en}.html`, sección de opciones en Windows: enlaces a `loom-vs-obs` y a
  `alternativa-loom` (primer entrante de esa nota).
- `posts/clase-a-reels.{es,en}.html`, paso 1: enlace a la nota de Meet (su entrante).
- `llms.txt`: las dos notas nuevas.
- No se tocó title, H1 ni cuerpo de las notas de Loom.

**Hipótesis**
- Con el rastreo de la versión nueva + enlaces entrantes + `loom-vs-obs` al lado, la nota de Loom
  en inglés baja de pos. ~24 a menos de 15 en 2–4 semanas.
- La nota de Meet empieza a juntar impresiones propias en 2–3 semanas (EN y ES).

**Para revisar la próxima (correr desde ~2026-12-20)**
- [ ] ¿Google rastreó la versión nueva de la nota de Loom? (inspección de URL)
- [ ] Posición del cluster "loom alternative": ¿bajó de 23?
- [ ] ¿Indexaron `loom-vs-obs` y la nota de Meet? ¿Y clase a reels en español?
- [ ] ¿Primer clic? ¿Subieron las descargas desde 19?

---

## Fuera de ciclo — 2026-12-08 (versión 0.1.6, transcripción)

No es una iteración: se publica por el lanzamiento. Datos en `data/2026-12-07.json` (107 impresiones, 0 clics).

**Cambios**
- Nota nueva `transcribir-local` (ES `transcribir-audio-a-texto-gratis-windows`, EN
  `transcribe-recording-free-offline-windows`), con enlaces desde la home, `editar-con-claude` y `clase-a-reels`.
- `editar-con-claude` y `clase-a-reels`: corregido lo que decía que Dualrec no transcribe. Title y H1 iguales.
- `alternativa-loom`: solo se sacó "no transcribe" de la lista de faltantes. Sigue congelada.

**Para revisar la próxima**
- [ ] ¿Indexaron la nota de transcripción? ¿Trae impresiones propias?
