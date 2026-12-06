# Agent readiness: dualrec.malkadigital.com (checked 2026-12-03)

- Lighthouse Agentic Browsing: unavailable (PSI HTTP 429 quota, mobile and desktop). Re-run with a Google API key.
- Agent-UX heuristic: 100/100 (complete). 613 a11y nodes, 27 interactive, 0 unnamed, 13 landmarks. Separate from Lighthouse.
- Server rendering: pass (1241 words without JS). robots.txt 200, one `*` group, sitemap declared. 404s are real 404s.
- llms.txt: pass (5165 bytes, text/plain). llms-full.txt 404 (optional).

## Access policy (robots.txt, all via `*` group, nothing blocked)
- Training (GPTBot etc.): allowed
- Search (OAI-SearchBot etc.): allowed
- User-triggered (Claude-User, ChatGPT-User): allowed; vendors differ on honouring robots.txt

## Findings
- P3: llms.txt lines 33 and 42 have text after the link without ":" so it is not read as notes. Change to `- [Blog index](url): Blog index and RSS feed`.
- P3: No Content-Signal line (draft, checked 2026-09-23). Optional.
- P3: Form `wait-form` has no WebMCP annotation (W3C CG draft). Optional, opportunity only.
- Opportunity: no Markdown delivery (GitHub Pages cannot negotiate; `.md` siblings or a rel=alternate are possible). No ai-catalog.json or well-known documents: not applicable, no agent services offered.
- No P0 or P1 issues.

Rendering sandbox: no warning reported.
