# Visual audit (screenshots only; DOM metrics script not runnable under managed runner)
Screenshots: screenshots/{home-es,home-en,loom}_{desktop,laptop,tablet,mobile}.png

## Home ES mobile (375x812)
- H1 "Graba tu pantalla y tu camara por separado." + subcopy + full-width coral "Descargar para Windows" button (~54px tall) all visible; button sits near y~550 CSS px, inside the fold.
- Weakness: the "also available in English" banner plus logo and a 3-line H1 and 5-line subcopy push the CTA to ~2/3 of the fold. No nav visible on mobile home (no hamburger seen).
- Secondary "Ver el codigo" button and microcopy (30 MB, no account, local) clear. No horizontal overflow seen.
## Home EN desktop
- H1, subcopy, Download + View the code, trust microcopy and app screenshot all above the fold. Strong. Microcopy is small (~13px) and low contrast. App screenshot shows Spanish UI text (minor mismatch for EN page).
## Loom article mobile
- H1 "Free Loom alternative for Windows: no account, no 5-minute limit" then answer box: "Dualrec is a free recorder for Windows 10 and 11..." with Download button, all above the fold. Answers intent immediately. Nav shows Blog and language switch (Espanol pill ~44px tall).
- Body text ~18px, good readability. Meta line and microcopy gray on dark, lower contrast.
- Does not name Loom limits/comparison table above fold (table is lower, per git log).
## Not verified
Tap target sizes of footer/nav links, horizontal overflow numerically, contrast ratios.
