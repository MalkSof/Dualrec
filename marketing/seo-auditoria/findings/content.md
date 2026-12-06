# Content quality / E-E-A-T: dualrec.malkadigital.com (2026-12-03)
Score 74/100. E-E-A-T: Experience 14/20, Expertise 17/25, Authoritativeness 11/25, Trust 21/30.
Tools: content_quality.py (Loom EN: overall 79, filler 0, AI-pattern 0, density .29; pistas ES: 74, low-density flag, repetition 11) is advisory. metadata_template.py: no templated metadata, site_risk low (0 templated).
## Findings
1. MEDIUM - Authorship is org-only (BlogPosting author = Organization "Malka Digital"); no named person, no About/author page, no bio, no Person schema. Fix: add byline + short bio (real name, role, link to GitHub/LinkedIn), Person schema with sameAs, and an /about section stating the Argentina studio.
2. MEDIUM - Experience signals are thin: no screenshots of real output, benchmarks, real recording-folder tree, or a worked Claude-to-reel example with the result. Fix: add 1 real screenshot/GIF per post plus measured numbers (CPU, file size/min).
3. MEDIUM - Only the Loom pair (2 of 10 posts) has `updated`; the other 8 lack dateModified. Loom post updated 2026-11-30 is good; add "Last verified for v0.1.5" to feature posts.
4. LOW - Competitor claims (Loom 5 min / 25 videos) are dated and caveated: good. Add source link to Loom pricing page (no outbound citations anywhere: 0 external URLs in posts).
5. LOW - 2 images per page missing alt (all 14 pages). Fix alt text.
6. LOW - Titles >60 chars on 9 pages (Loom ES 86, home 73-74): truncated in SERP. Fix examples in CSV.
7. LOW - Home meta descriptions 202 chars (truncation). Trim to <=160.
8. INFO - Unsigned installer/SmartScreen is disclosed in llms.txt; ensure on-page too (trust).
## Loom article (relevant to 0-click)
Content is strong and honest (table, "when Loom wins", missing-features). 20 impressions/0 clicks is a SERP/visibility issue, not content: title is 74-86 chars (cut off), starts with the keyword (good) but the tail "no 5-minute limit" is likely truncated. Shorten; wait 2-4 weeks for recrawl after 2026-11-30 update before judging. 1183 words fine for a comparison. Consider Loom-specific long-tails (Loom free limit, Loom without account).
## Cannibalization (16 candidates)
None are real cannibalization. 16 are shared n-grams from title/H1. Classification: 2 are ES/EN cross-language pairs (claude dualrec, windows dualrec) = expected, hreflang present (es/en/x-default). 11 are home vs a how-to post sharing "pantalla cámara por separado" / "separate files"; different intent (product vs tutorial): low risk, only watch home vs grabar-pantalla-y-camara-por-separado-windows (ES) and /en vs record-screen-and-webcam-separately-windows (EN), which share the head term; differentiate by keeping home on "grabador/recorder" and post on "how to". 3 are /blog index vs post (listing page, harmless). Action: none required; monitor in GSC by query->URL.
## Fact consistency
No contradictions found in sampled data (4 files, Windows 10/11, free, MIT, no Mac, no share link all consistent across llms.txt, home and Loom post). Verify the "audio-only mode" (v0.1.5) is reflected on home and llms.txt (llms.txt key facts omit audio-only and "does not transcribe" is consistent). Minor: llms.txt says "since 0.1.2" MCP; confirm home says same.
## AI citation readiness: 72/100
Strengths: llms.txt, FAQPage schema everywhere, tables, direct Q&A. Gaps: no named author, no external citations, no dateModified on most.
