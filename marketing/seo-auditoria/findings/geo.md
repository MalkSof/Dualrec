# GEO audit - dualrec.malkadigital.com (2026-12-03)
Heuristic GEO Readiness Score: 68/100 (not a predicted citation rate)
Citability 17/25 | Structure 15/20 | Multi-modal 9/15 | Authority/Brand 8/20 | Technical 19/20 (sum 68)

## Crawler access (robots.txt: User-agent * Allow /, Disallow /posts/ only)
OAI-SearchBot, Claude-SearchBot, PerplexityBot: allowed. GPTBot/ClaudeBot/CCBot/Google-Extended/Applebot-Extended: not blocked (training/grounding allowed by default; owner choice). Googlebot/Bingbot allowed.
llms.txt: present, well-formed, factual, bilingual links; no prompt-like instructions. No RSL. No Google ranking weight.
SSR: static HTML, content present in raw HTML.

## Schema
SoftwareApplication, FAQPage, VideoObject present. Gaps: no sameAs (no GitHub/Wikidata link), no Organization id, EN pages' schema not verified.

## Search & Entity Grounding Check (WebSearch Proxy) - point-in-time; results vary by model/session/location. Recheck 2027-01-02
| query | type | appeared | domain_cited | sources | factual_errors |
|---|---|---|---|---|---|
| Dualrec | brand | No | No | pure.psu.edu (DualRec recommender paper), JVC Kenwood manual, Bosch community | Name collision: academic recommender "DualRec", JVC/Bosch "Dual Rec" camera modes |
| Dualrec screen recorder webcam separate tracks MCP | brand+category | No | No | techsmith.com, github darkkaze/tutorialRecorder, DevStudio, DualShot Recorder | Search said no product named Dualrec found |
| free loom alternative windows | commercial | No | No | alternativeto.net, descript.com, movavi.com | none |
| screen recorder that records webcam as separate file | use-case | No | No | Clipchamp, Filmora, Descript, OBS forums | none |
| MCP server for video editing with Claude | use-case | No | No | burningion/video-editing-mcp, Kush36Agrawal, mcp-video (PyPI), opus.pro | none |
| grabar pantalla y cámara por separado | use-case (ES) | No | No | easeus, filmora.es, clipchamp.es, anymp4 | none |
0/6 appearances. Brand not yet indexed/known.

## Off-Site Entity Matrix
| platform | url | links_to_site | name_match | facts_status | notes |
|---|---|---|---|---|---|
| GitHub | github.com/MalkSof/Dualrec | Yes (website field) | Yes | partial | Topics good, MIT. README Spanish-only; 0 stars; fetch showed no releases and mentions 0.1.3 as latest vs site 0.1.5 (possibly stale cache) |
| Malka Digital | malkadigital.com | linked from site | Yes | unverified | |
| YouTube / Reddit / X / LinkedIn / Wikidata / Wikipedia | none found | - | - | - | absent |
| Glama / mcp.so / awesome-mcp-servers | not listed | - | - | - | |
| Directories (AlternativeTo, Softpedia etc.) | none found | - | - | - | |
fact_contradictions: GitHub version 0.1.3 vs site 0.1.5 (verify). Name ambiguity: DualRec (recommender paper), Dual Rec (JVC/Bosch).

## Platform readiness (qualitative; no paid-tool data)
Google AIO: crawlable, good schema; low authority. ChatGPT/Bing: allowed; absent from index results. Perplexity: allowed; no third-party corroboration. Claude: allowed; llms.txt helpful.

## Top 5 changes
1. Submit to Glama, mcp.so, awesome-mcp-servers, official MCP registry (Off-Site, 2h).
2. Add sameAs (GitHub, Malka Digital) + Organization @id to schema; add disambiguator "Dualrec screen recorder for Windows" in title/H1/H1 intro (Codebase, 1h).
3. English README on GitHub, link site, confirm release/version consistency; get first stars (Off-Site, 1h).
4. YouTube demo channel upload of the 19s reel + Reddit (r/davinciresolve, r/ClaudeAI) honest posts; strongest mention signal (Off-Site, 3h).
5. Add comparison/answer-first blocks ("Which recorder saves webcam as separate file?" vs OBS/Clipchamp/Filmora/Descript) in the EN pages with sources; list on AlternativeTo as Loom alternative (Codebase + Off-Site, 3h).
