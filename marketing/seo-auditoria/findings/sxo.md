# SXO findings - dualrec.malkadigital.com (Loom alternative queries)

SXO Gap Score: 38/100 (separate from SEO Health Score)

## PRIMARY FINDING: page-type mismatch, severity HIGH
SERP consensus (EN "free loom alternative", ~20 results): ~85% multi-tool listicles / "best X alternatives" roundups (clickup, movavi, userguiding, tella, fixthephoto, thefusebase, tldv, thedigitalprojectmanager), ~15% directories (alternativeto, openalternative, peerpush, tooljunction) plus a few tiny free browser tools (Hacky Loom, "Loom Alternative free online no sign-up" tool page). Zero single-vendor "us vs Loom" pages.
Target page (/en/blog/free-loom-alternative-windows/) = single-product head-to-head comparison (Loom vs Dualrec) = vendor comparison / product-led article. Searcher intent is "show me several options and pick one"; page offers one. Home /en/ is a product page (worse fit).
"browser based loom alternative": Dualrec is a Windows desktop app, not browser-based. This is an intent/product mismatch, not fixable with copy; the post is honest about it ("Mac or browser: Loom"). Treat as low-priority/unwinnable query.
Spanish SERP "alternativa gratis a loom": same pattern, ClickUp es-ES, userguiding/es, tldv/es, thedigitalprojectmanager/es, filmora, alternativeto: all listicles, 10-12 tools, free plan limits per tool (OBS, Clipchamp, ScreenPal, tl;dv, Vidyard, ShareX). Same mismatch.

## SERP Features & Question Signals
| Feature | Observed | Note |
|---|---|---|
| AI Overview | Likely (WebSearch summary lists OBS, Hacky Loom, ScreenRec, Cursorful) - not verifiable live | Cites listicles; no Dualrec |
| Featured snippet | Not verifiable; list-style likely | |
| PAA | Hidden in WebSearch | fallback below |
| Video/Image packs | Not observed | |
| Local pack | None | |
| Discussions/forums | Not observed in top results | Reddit likely for "free" qualifier |
| Related searches | Not retrievable | |
Question-mining fallback (live Google PAA box hidden in WebSearch; inferred from result titles/snippets, not live PAA): Is there a free alternative to Loom with no time limit? What is the best free Loom alternative? Is OBS good as a Loom alternative? Which Loom alternatives work without an account? Loom free plan limits?

## User stories (signal -> story)
1. Awareness: "Loom free plan caps me at 5 min/25 videos, what else exists?" (signal: titles "Free & Paid, Tested by Use Case"; snippets cite free-tier limits). Needs a shortlist.
2. Consideration: "I need free, no sign-up, no watermark" (signal: Hacky Loom/"no sign-up" tool pages; ES snippets stress free-plan limits). Dualrec fits.
3. Consideration: "I want something that works in the browser" (signal: query itself; Clipchamp/Hacky Loom). Dualrec does not fit.
4. Decision: "Can I share a link like Loom?" (signal: Loom's core value). Dualrec: no link, honest but a deal-breaker for many.
5. Decision (ES): "Which is free for tutorials/classes in Windows?" (signal: ES snippets OBS/ScreenPal "formación y tutoriales"). Strong fit.

## Gap analysis (SXO Gap Score 38/100)
- Page type 5/15: single-vendor comparison vs listicle SERP.
- Content depth 8/15: ~600-word post, 9-row table, clear when-Loom/when-us; no coverage of OBS, ScreenPal, Clipchamp, ShareX, Tella, so can't satisfy "alternatives" (plural).
- UX 7/15: table above fold is good; no download CTA evidence above table, no screenshots/GIF seen in source.
- Schema 4/15: no Article/FAQ/SoftwareApplication evidence in source HTML (post is plain markup + metadata comment; verify rendered output).
- Media 3/15: no images/video in source.
- Authority 5/15: new domain, 10 posts, no third-party mentions; competitors are ClickUp/Movavi/Tella.
- Freshness 6/10: updated 2026-11-30, dated pricing note (good); titles are 2026-aware.
Total 38.

## Personas (R/C/T/A, 25 each)
- Free-plan-limit escapee (Windows): 20/20/14/14 = 68 -> add download CTA, screenshot.
- Wants a shortlist/comparer: 8/10/10/6 = 34 (weakest) -> add "other free options" section incl. OBS, ScreenPal, Clipchamp, ShareX.
- Browser-only / Mac user: 3/15/10/2 = 30 -> can't serve; state it in first paragraph.
- Needs share link/team: 8/18/12/4 = 42 -> recommend Loom honestly; fine.
- Creator editing for YouTube/Reels: 22/18/12/14 = 66.
- ES Windows teacher/tutorial maker: 18/16/10/12 = 56 (ES page unverified rendered).

## What earns the click
1. Title/snippet: the current title is a benefit statement ("no account, no 5-minute limit") which is good for CTR, but add "vs Loom" / "(2026)" and a number, e.g. "Free Loom alternative for Windows (2026): no account, no 5-min limit".
2. Reposition as a roundup with Dualrec as one honest pick: "5 free Loom alternatives (and when to use each)": OBS, ScreenPal, Clipchamp, ShareX, Dualrec, with free-limit column. Keep the existing Loom-vs-Dualrec table as section 1 to stay differentiated (separate tracks, no upload).
3. Add Article + FAQPage (the PAA questions above) + SoftwareApplication schema; screenshot/GIF; visible download CTA.
4. Drop/ignore "browser based" queries; don't dilute. Ensure /es/ counterpart gets the same restructure and hreflang.
5. Search Console 0 clicks with impressions likely = position well beyond page 1 plus listicle mismatch; backlinks/directory listings (alternativeto, openalternative, peerpush, tooljunction accept submissions) are cheap SERP-native routes.

## Limitations
Live SERP positions, PAA, AI Overview not observable via WebSearch; rendered target DOM, schema and ES page not fetched (used source posts in repo and cached homepage); no CTR/position data; persona scores are estimates; single-run SERP snapshot.
Cross-skill: /seo schema for Article/FAQ/SoftwareApplication; /seo content for E-E-A-T.
