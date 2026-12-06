# Technical SEO - dualrec.malkadigital.com (score 84/100)
Pass: crawlability (robots ok, sitemap 14 URLs = 14 crawled, all 200, no dupes/orphans/broken links), indexability (self canonicals, trailing-slash consistent, hreflang es/en/x-default reciprocal), TLS (LE, TLSv1.3, 76 days left), JSON-LD (3 blocks valid, BlogPosting/FAQPage/Breadcrumb), mobile viewport, static HTML (no JS rendering dependency), 404 returns real 404.
## Findings
1. HIGH - http:// does not redirect to https:// (curl http://dualrec.malkadigital.com/ -> 200 over HTTP). Fix: GitHub repo Settings > Pages > tick "Enforce HTTPS" (cert already issued).
2. MEDIUM - Home title 73 chars (truncates): "Dualrec - Grabador de pantalla y camara por separado, gratis para Windows". Shorten to <=60, e.g. "Dualrec: grabador de pantalla y camara gratis para Windows". File: apps/landing/index.html line 6.
3. MEDIUM - Home meta description 202 chars (cut at "sin marca de..."). Trim to <=155, keep "gratis, sin registro, sin marca de agua" up front. index.html line 7 (and build_en.py equivalent for /en/ if also long).
4. LOW - No security headers (HSTS, CSP, X-Content-Type-Options, Referrer-Policy); GitHub Pages cannot set headers. Optional: Cloudflare proxy. HSTS arrives once Enforce HTTPS is on.
5. LOW - www.dualrec.malkadigital.com has no DNS; cert SAN covers apex host only. Harmless unless www is linked anywhere.
6. LOW - GoatCounter endpoint "duelrec.goatcounter.com" (build_blog.py:370, index.html:107, 404.html:14) - verify it is the real account name (typo "duel" vs "dual"); if wrong, no analytics are recorded.
7. LOW - robots.txt Disallow: /posts/ fine; sitemap lastmod all 2026-11-30 - update per page only when content changes. Cache-Control max-age=600 is fine.
8. INFO - Crawl lists /blog and /en (no slash) at 200 with canonical to slash version; direct requests 301 to slash. Prefer linking to the slash form to avoid the hop.
## Loom page (Search Console context)
Technically sound: ES and EN pages indexable, canonical, hreflang pair, BlogPosting dateModified 2026-11-30, in sitemap, 7 inlinks. 21 impressions/0 clicks is a ranking/authority issue, not a technical block; retitle was 3 days ago, wait 2-4 weeks. Use URL Inspection > Request indexing on /en/blog/free-loom-alternative-windows/ and bump sitemap lastmod.
