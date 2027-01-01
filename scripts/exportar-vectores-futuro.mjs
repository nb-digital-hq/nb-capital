#!/usr/bin/env node
/**
 * Los casos con los que se comprueba que «Tu futuro» da lo mismo en el PC y en el
 * teléfono: entradas y salidas calculadas con `src/lib/core/futuro.ts`.
 *
 * Uso: node scripts/exportar-vectores-futuro.mjs [--movil <raíz de NB_Capital_Mobile>] [--comprobar]
 */
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { cerca, proyectar } from '../src/lib/core/futuro.ts';

const RAIZ = resolve(import.meta.dirname, '..');
const base = {
  aMano: 845_321_00,
  ingreso: 420_000_000,
  gasto: 291_377_731,
  variacion: 38_411_907,
  rendimientoBp: 0,
  deudas: []
};
const deudas = [
  { id: 1, nombre: 'Carro', saldo: 1_845_000_000, tasaBp: 1689, cuota: 71_234_500 },
  { id: 2, nombre: 'Tarjeta', saldo: 312_450_017, tasaBp: 2795, cuota: 18_000_000 },
  { id: 3, nombre: 'Amistad', saldo: 40_000_000, tasaBp: 0, cuota: 7_500_000 }
];
const id = (n) => `n${n}`;
const casos = [
  ['sin decisiones', base, [], 36],
  ['con deudas y rendimiento', { ...base, rendimientoBp: 925, deudas }, [], 120],
  [
    'carro a plazos, trabajo nuevo y pausa',
    { ...base, deudas },
    [
      { id: id(1), tipo: 'compra', mes: 6, precio: 6_500_000_000, inicial: 1_300_000_000, tasaBp: 1850, plazo: 48, mensual: 35_000_000 },
      { id: id(2), tipo: 'trabajo', mes: 10, ingreso: 510_000_000 },
      { id: id(3), tipo: 'pausa', mes: 20, meses: 3, parteBp: 3333 }
    ],
    60
  ],
  [
    'hijo, recorte y abonos',
    { ...base, deudas },
    [
      { id: id(4), tipo: 'gasto', mes: 9, unico: 210_000_000, mensual: 84_000_000, meses: 0 },
      { id: id(5), tipo: 'recorte', mes: 1, mensual: 21_000_000 },
      { id: id(6), tipo: 'abono', mes: 2, deuda: 2, unico: 50_000_000, mensual: 9_000_000 },
      { id: id(7), tipo: 'gasto', mes: 3, unico: 0, mensual: 15_000_001, meses: 24 }
    ],
    36
  ],
  [
    'una deuda que no baja',
    { ...base, deudas: [{ id: 9, nombre: 'Rotativo', saldo: 900_000_000, tasaBp: 4200, cuota: 10_000_000 }] },
    [],
    12
  ],
  ['se queda sin nada', { ...base, ingreso: 0 }, [{ id: id(8), tipo: 'trabajo', mes: 5, ingreso: 700_000_000 }], 12]
];
const fechas = Array.from({ length: 61 }, (_, i) =>
  new Date(Date.UTC(2027, 0, 1 + i)).toISOString().slice(0, 10)
);
const dias = [
  [
    'alcanza justo',
    90_000_00,
    1_250_00,
    [
      { fecha: '2027-01-15', nombre: 'Ingreso', tipo: 'ingreso', monto: 120_000_00 },
      { fecha: '2026-12-28', nombre: 'Atrasada', tipo: 'suscripcion', monto: -4_500_00 },
      { fecha: '2027-01-15', nombre: 'Arriendo', tipo: 'deuda', monto: -80_000_00 },
      { fecha: '2027-02-05', nombre: 'Tarjeta', tipo: 'tarjeta', monto: -32_000_00 }
    ]
  ],
  [
    'no alcanza',
    20_000_00,
    900_00,
    [
      { fecha: '2027-01-08', nombre: 'Luz', tipo: 'suscripcion', monto: -9_000_00 },
      { fecha: '2027-01-08', nombre: 'Agua', tipo: 'suscripcion', monto: -9_000_00 },
      { fecha: '2027-01-30', nombre: 'Ingreso', tipo: 'ingreso', monto: 60_000_00 }
    ]
  ]
];

const contenido = `${JSON.stringify(
  {
    version: 1,
    meses: casos.map(([nombre, partida, decisiones, meses]) => ({
      nombre,
      partida,
      decisiones,
      meses,
      resultado: proyectar(partida, decisiones, meses)
    })),
    dias: dias.map(([nombre, saldo, diario, eventos]) => ({
      nombre,
      saldo,
      diario,
      fechas,
      eventos,
      resultado: cerca(saldo, diario, fechas, eventos)
    }))
  },
  null,
  1
)}\n`;

const destinos = [resolve(RAIZ, 'src/lib/core/futuro.vectores.json')];
const movil = process.argv.indexOf('--movil');
if (movil > 0) destinos.push(resolve(process.argv[movil + 1], 'test/contratos/futuro.json'));
if (process.argv.includes('--comprobar')) {
  // Se comparan los datos y no el sangrado: Biome le da el suyo al de src.
  const llano = (t) => JSON.stringify(JSON.parse(t));
  if (destinos.some((d) => llano(readFileSync(d, 'utf8')) !== llano(contenido))) {
    console.error('Los casos de «Tu futuro» no están al día: node scripts/exportar-vectores-futuro.mjs');
    process.exit(1);
  }
  console.log('Tu futuro: casos al día.');
} else {
  for (const d of destinos) {
    mkdirSync(dirname(d), { recursive: true });
    writeFileSync(d, contenido);
  }
  console.log(`Tu futuro: ${casos.length + dias.length} casos exportados.`);
}
