#!/usr/bin/env node
// pull-gsc.mjs — Trae datos de Google Search Console (Search Analytics API)
// SIN dependencias externas: usa fetch + crypto nativos de Node 18+.
//
// Autentica con un service account (JWT RS256 -> access token) y baja los
// ultimos 28 dias de: queries, paginas y query+pagina (posicion, impresiones,
// clics, CTR). Guarda un snapshot JSON en ./data/YYYY-MM-DD.json que el loop
// (/seo-loop de Dualrec) lee para diagnosticar oportunidades e ir aprendiendo.
//
// Uso:   node marketing/seo-loop/pull-gsc.mjs
// Config (opcional, por env vars):
//   GSC_SA_KEY   ruta al JSON del service account. Si no está, prueba .gsc-service-account.json al lado
//                de este archivo y después service_account_path de ~/.config/claude-seo/google-api.json
//                (ahí apunta a la clave de SyncProfit: es el mismo service account, no hace falta copiarla).
//   GSC_SITE_URL propiedad de GSC (default: https://dualrec.malkadigital.com/)

import { readFileSync, writeFileSync, mkdirSync, existsSync } from 'node:fs';
import { createSign } from 'node:crypto';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { homedir } from 'node:os';

const HERE = dirname(fileURLToPath(import.meta.url));
function keyPath() {
  if (process.env.GSC_SA_KEY) return process.env.GSC_SA_KEY;
  const local = join(HERE, '.gsc-service-account.json');
  if (existsSync(local)) return local;
  const cfg = join(homedir(), '.config', 'claude-seo', 'google-api.json');
  if (existsSync(cfg)) {
    const p = JSON.parse(readFileSync(cfg, 'utf8')).service_account_path;
    if (p) return p;
  }
  return local;
}
const KEY_PATH = keyPath();
const SITE_URL = process.env.GSC_SITE_URL || 'https://dualrec.malkadigital.com/';
const DATA_DIR = join(HERE, 'data');

const b64url = (buf) =>
  Buffer.from(buf).toString('base64').replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');

async function getAccessToken(sa) {
  const now = Math.floor(Date.now() / 1000);
  const header = b64url(JSON.stringify({ alg: 'RS256', typ: 'JWT' }));
  const claim = b64url(JSON.stringify({
    iss: sa.client_email,
    scope: 'https://www.googleapis.com/auth/webmasters.readonly',
    aud: 'https://oauth2.googleapis.com/token',
    iat: now,
    exp: now + 3600,
  }));
  const signingInput = `${header}.${claim}`;
  const signer = createSign('RSA-SHA256');
  signer.update(signingInput);
  const jwt = `${signingInput}.${b64url(signer.sign(sa.private_key))}`;

  const res = await fetch('https://oauth2.googleapis.com/token', {
    method: 'POST',
    headers: { 'Content-Type': 'application/x-www-form-urlencoded' },
    body: new URLSearchParams({
      grant_type: 'urn:ietf:params:oauth:grant-type:jwt-bearer',
      assertion: jwt,
    }),
  });
  if (!res.ok) throw new Error(`No pude obtener el access token (${res.status}): ${await res.text()}`);
  return (await res.json()).access_token;
}

async function query(token, body) {
  const url = `https://www.googleapis.com/webmasters/v3/sites/${encodeURIComponent(SITE_URL)}/searchAnalytics/query`;
  const res = await fetch(url, {
    method: 'POST',
    headers: { Authorization: `Bearer ${token}`, 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
  });
  if (!res.ok) throw new Error(`Query a Search Analytics fallo (${res.status}): ${await res.text()}`);
  return (await res.json()).rows || [];
}

const ymd = (d) => d.toISOString().slice(0, 10);

async function main() {
  if (!existsSync(KEY_PATH)) {
    console.error(
      `\n✖ No encuentro la clave del service account en:\n  ${KEY_PATH}\n\n` +
      `Segui marketing/seo-loop/README.md (seccion "Setup: acceso a la API de GSC")\n` +
      `para crear el service account y descargar el JSON.\n`
    );
    process.exit(1);
  }

  const sa = JSON.parse(readFileSync(KEY_PATH, 'utf8'));
  const token = await getAccessToken(sa);

  const end = new Date(); end.setDate(end.getDate() - 1);
  const start = new Date(); start.setDate(start.getDate() - 28);
  const startDate = ymd(start);
  const endDate = ymd(end);
  const base = { startDate, endDate, rowLimit: 5000, dataState: 'all' };

  // La fila SIN dimensiones trae los totales REALES. No sumar desde byQuery:
  // con poco volumen Google anonimiza (oculta) las queries y byQuery vuelve
  // vacío, lo que daría totales 0 aunque haya clics/impresiones (falsearía toda
  // comparación del loop). Los totales verdaderos salen de acá.
  const [totalRow, byQuery, byPage, byQueryPage, byDate] = await Promise.all([
    query(token, { ...base }),
    query(token, { ...base, dimensions: ['query'] }),
    query(token, { ...base, dimensions: ['page'] }),
    query(token, { ...base, dimensions: ['query', 'page'] }),
    query(token, { ...base, dimensions: ['date'] }),
  ]);

  const t = totalRow[0] || {};
  const clicks = t.clicks || 0;
  const impressions = t.impressions || 0;

  // Google anonimiza las queries de los días más recientes: `byQuery` puede
  // quedar CONGELADO (idéntico al snapshot anterior) aunque las impresiones
  // totales hayan crecido. Sin esta métrica el loop lee "ninguna query se movió"
  // y concluye estancamiento donde en realidad no hay dato todavía.
  const queryImpressions = byQuery.reduce((a, r) => a + (r.impressions || 0), 0);
  const queryCoverage = impressions ? +(queryImpressions / impressions).toFixed(3) : 0;

  const snapshot = {
    site: SITE_URL,
    startDate,
    endDate,
    pulledAt: new Date().toISOString(),
    totals: {
      clicks,
      impressions,
      ctr: t.ctr != null ? +t.ctr.toFixed(4) : (impressions ? +(clicks / impressions).toFixed(4) : 0),
      position: t.position != null ? +t.position.toFixed(2) : null,
      // queries visibles (no anonimizadas) y páginas con datos.
      queries: byQuery.length,
      pages: byPage.length,
      // Qué porción de las impresiones tiene query visible. Si es baja (<0,3),
      // NO sacar conclusiones de byQuery: la mayor parte del tráfico es anónimo.
      queryCoverage,
      queryImpressions,
    },
    byQuery,      // dimensions: [query]        -> keys: [query]
    byPage,       // dimensions: [page]         -> keys: [page]
    byQueryPage,  // dimensions: [query, page]  -> keys: [query, page]
    byDate,       // dimensions: [date]         -> serie diaria, para ver tendencia real
  };

  mkdirSync(DATA_DIR, { recursive: true });
  const out = join(DATA_DIR, `${endDate}.json`);
  writeFileSync(out, JSON.stringify(snapshot, null, 2));

  console.log(`✔ GSC guardado: ${out}`);
  console.log(
    `  ${startDate} → ${endDate} | ${clicks} clicks, ${impressions} impresiones, ` +
    `CTR ${(snapshot.totals.ctr * 100).toFixed(1)}% | ${byQuery.length} queries, ${byPage.length} paginas`
  );
  console.log(
    `  Cobertura de query: ${(queryCoverage * 100).toFixed(0)}% ` +
    `(${queryImpressions}/${impressions} impresiones tienen query visible)` +
    (queryCoverage < 0.3 ? '  ⚠ baja: no diagnostiques striking-distance sólo con byQuery' : '')
  );
}

main().catch((e) => {
  console.error('✖', e.message);
  process.exit(1);
});
