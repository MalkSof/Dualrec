# Sitemap audit - dualrec.malkadigital.com (score 92/100)
- Valid XML, 14 URLs (<50k), no priority/changefreq, no duplicates. Crawl: 14 pages, all 200; uncrawled_sitemap_urls=[], orphans=[] -> 100% coverage both ways.
- robots.txt references the sitemap (absolute URL); Disallow /posts/ does not hit any sitemap URL.
- hreflang: all 14 entries carry es/en/x-default xhtml:link, reciprocal and self-referencing, matching ES<->EN pairs. x-default points to EN (acceptable; consider ES since the root is the ES version).
- lastmod: valid W3C dates. 2026-11-30 for 8 URLs (matches git last commit 2026-11-30 for every page); 3 older blog posts 11-22/11-23. Mild issue: the 11-30 lastmod is identical across home, blog indexes and loom post, and git shows all files touched 11-30 (likely a batch rebuild), so lastmod for pages whose content did not change may be inflated. ES/EN of same post differ by a day (editar-videos 11-22 vs 11-23) - minor.
- Sitemap URLs use trailing slash; crawler internal links show non-slash variants (/blog) - verify they redirect/canonicalise to the slash form (crawl reported no redirect chains).
- RSS: /blog/feed.xml and /en/blog/feed.xml both 200. Discoverable via <link rel=alternate type=application/rss+xml> on home, en home, blog indexes and ES posts (EN posts not verified beyond index). Not listed in robots.txt or sitemap (feeds are not required there; optional). Feed hrefs on home pages are relative - works, absolute preferred.
## Recommendations
1. Set lastmod from real content-change dates, not rebuild time. 2. Consider x-default = ES root or a language selector. 3. Use absolute feed hrefs on home pages.
