# Performance findings (lab only, no CrUX/PSI key)

Method: local Lighthouse 13.5.0 mobile (lighthouse_agentic.py --local), one browser at a time. The wrapper returns only the category score, not per-metric values. lcp_subparts.py and pagespeed_check.py need a Google API key. LCP, INP and CLS are therefore NOT measured. Statements about them are inferred from the source and marked as such.

| Page | Lighthouse perf (mobile, lab) |
|---|---|
| / | 58 |
| /en/blog/free-loom-alternative-windows/ | 70 |

Field CWV: unavailable (no CrUX). Pass/fail per metric: not determinable.

## Observed facts
- Server: GitHub Pages / Fastly, HTTP/1.1, Cache-Control max-age=600 on HTML and CSS (short, cannot be changed on GH Pages; a CDN like Cloudflare would allow longer asset caching).
- Homepage HTML 27 KB, single CSS (site.css 19 KB, render-blocking), no web fonts, no render-blocking JS. One inline script, one async GoatCounter script (third-party gc.zgo.at).
- Hero image assets/app.png (568x997, 144 KB PNG) has width/height and fetchpriority=high. Likely LCP element (inferred).
- Reel video: single <video preload="none" poster=reel-poster.jpg (29 KB)>, width/height set. Good: the 8.5-8.7 MB MP4s are not downloaded on load. Since preload="none", they only cost bytes when the user presses play.
- grabando.png (146 KB) is loading="lazy" with dimensions.
- Blog post: 19 KB HTML, 2 images (logo, malka.png lazy), no video.
- Dimensions are set on all images (low CLS risk, inferred). The langbar div is display:none then shown via JS for non-es browsers. It is in-flow at the top, so it may cause a CLS shift for those visitors (inferred, verify).

## Bottlenecks / recommendations (by expected impact)
1. Homepage score 58 is low for a static page. Obtain the full Lighthouse JSON (run lighthouse CLI directly or add a PSI key) to see which of LCP/TBT is the cause. Likely suspects: the PNG hero under mobile throttling, the render-blocking CSS, and the GoatCounter script.
2. Convert app.png and grabando.png to WebP/AVIF (about 60-80% smaller), serve with <picture> and responsive srcset (the displayed width on mobile is below 568 px). Add <link rel="preload" as="image" fetchpriority="high"> for the hero.
3. Inline critical CSS (above-the-fold) and load the rest of site.css non-blocking, or minify it (19 KB). Gzip/br is applied by GitHub Pages.
4. Compress the MP4 reels (8.5-8.7 MB each for a short vertical reel): re-encode H.264 at CRF 26-28 / H.265 or AV1, target below 3 MB, and add a faststart flag. Improves play start and data use. There are 3 files; only one is on the homepage.
5. Reserve space for the langbar (or use a CSS-only approach with min-height) to avoid CLS for non-Spanish browsers.
6. GoatCounter is async and tiny; leave as is. Add defer-style idle loading if TBT appears in the trace.
7. INP: minimal JS (one tiny form handler), so INP risk is low (inferred, not measured).
