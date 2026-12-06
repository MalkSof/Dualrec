# Loop SEO — Dualrec

Ciclo **medir → mejorar → esperar → medir → aprender** para subir a Dualrec en Google con
datos reales de Search Console. Es el mismo loop que usa SyncProfit, adaptado a la landing
estática de Dualrec.

Se dispara a mano con `/seo-loop` en Claude Code. El agente mide, diagnostica, propone
cambios en una rama `seo-loop/<fecha>` y espera tu OK antes de subir (el push a `main`
publica la landing en GitHub Pages).

| Archivo | Qué es |
|---|---|
| `pull-gsc.mjs` | Baja los últimos 28 días de Search Console a `data/<fecha>.json`. Sin dependencias. |
| `data/*.json` | Snapshots por fecha. Se commitean: son la memoria cuantitativa. |
| `LOG.md` | Bitácora de cada iteración. No borrar entradas. |

## Acceso a Search Console

Usa el service account `seo-console@syncprofit.iam.gserviceaccount.com`, que ya tiene
permiso sobre la propiedad `https://dualrec.malkadigital.com/`. La clave **no se copia a
este repo**: el script la busca, en orden, en

1. la variable `GSC_SA_KEY`,
2. `marketing/seo-loop/.gsc-service-account.json` (gitignoreado),
3. `service_account_path` de `~/.config/claude-seo/google-api.json`, que apunta a la clave
   de SyncProfit.

Probar: `node marketing/seo-loop/pull-gsc.mjs`
