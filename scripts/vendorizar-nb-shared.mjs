#!/usr/bin/env node
/**
 * Vendoriza en `src-tauri/vendor/nb-shared` las bibliotecas compartidas de NB Hub con su
 * exportador canónico (`scripts/shared-export.mjs`, perfil `copias`): `nb-protocol`,
 * `nb-capability`, `nb-backup` y `nb-suite` solo con la característica `copias`.
 * NB Capital no abre su propio nodo de NB Mesh (habla con NB Hub), no carga modelos
 * (ADR-002) y no controla la entrada del sistema.
 *
 * Uso: node scripts/vendorizar-nb-shared.mjs <ruta-de-NB_Hub> [--check]
 */

import { spawnSync } from 'node:child_process';
import { rmSync } from 'node:fs';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = resolve(fileURLToPath(new URL('../', import.meta.url)));
const DESTINO = resolve(ROOT, 'src-tauri/vendor/nb-shared');

const [hubArg, modo] = process.argv.slice(2);
if (!hubArg || (modo && modo !== '--check')) {
  console.error('USO: vendorizar-nb-shared.mjs <ruta-de-NB_Hub> [--check]');
  process.exit(1);
}
// El exportador escribe en una carpeta nueva: se reemplaza la copia anterior completa.
if (modo !== '--check') rmSync(DESTINO, { recursive: true, force: true });
const exportador = resolve(hubArg, 'scripts/shared-export.mjs');
const r = spawnSync(
  process.execPath,
  [exportador, modo === '--check' ? '--check' : '--output', DESTINO, '--perfil', 'copias'],
  { stdio: 'inherit' },
);
process.exit(r.status ?? 1);
