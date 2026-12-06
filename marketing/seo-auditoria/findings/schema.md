# Schema audit - dualrec.malkadigital.com
Score: 82/100

Detected (all JSON-LD, all parse valid, https://schema.org context):
- Home ES and /en/: SoftwareApplication, FAQPage (7 Q), VideoObject
- Blog index (ES/EN): Blog + BlogPosting list, BreadcrumbList
- Posts: BlogPosting, BreadcrumbList, FAQPage (some posts)

Validation: PASS on all blocks. SoftwareApplication has name, offers (price 0), applicationCategory, operatingSystem. VideoObject has name, thumbnailUrl, uploadDate (ISO 8601 with offset), description. BlogPosting has headline, dates, image, author, publisher.

Info: FAQPage present on home and posts. Rich results retired 2026-05-07; no SERP benefit, no action needed.

Opportunities (low priority):
1. Organization/WebSite entities with @id (fixes/01-organization-website-schema.jsonld) and reference them from SoftwareApplication/BlogPosting via publisher @id. Add to the Spanish and English homes.
2. Organization author/publisher has no logo; add only when a verified logo URL exists (TO CONFIRM).
3. Blog index BlogPosting items lack dateModified/image (optional).
4. Posts could set `about` to the SoftwareApplication @id (optional).
5. SoftwareApplication: no aggregateRating/review (correct, none verified). Google software rich result requires one, so no rich result is expected.

TO CONFIRM: Malka Digital logo URL; sameAs profiles (GitHub org, socials).
