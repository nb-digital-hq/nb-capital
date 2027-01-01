#!/usr/bin/env node
/**
 * Genera `src-tauri/src/ordenes.rs`: los comandos de dominio que solo leen o
 * escriben la base, y la lista que va a `generate_handler!` (entre las marcas
 * de `lib.rs`).
 *
 * Cada entrada: [nombre, argumentos, tipo devuelto, cuerpo]. El cuerpo ve `db`
 * y, si empieza por `conn: `, también `conn`, una conexión abierta.
 *
 * Uso: node scripts/generar-ordenes.mjs
 */
import { readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

const RAIZ = resolve(import.meta.dirname, '..');
const MAX = 5000;

const C = [
  ["cuentas_listar", "con_archivadas: bool", "Vec<crate::cuentas::Cuenta>", "conn: crate::cuentas::listar(&conn, con_archivadas)"],
  ["cuenta_crear", "cuenta: crate::cuentas::NuevaCuenta", "i64", "crate::cuentas::crear(db, &cuenta)"],
  ["cuenta_editar", "id: i64, cuenta: crate::cuentas::NuevaCuenta", "()", "crate::cuentas::editar(db, id, &cuenta)"],
  ["cuenta_archivar", "id: i64, archivar: bool", "()", "crate::cuentas::archivar(db, id, archivar)"],
  ["cuenta_borrar", "id: i64", "()", "crate::cuentas::borrar(db, id)"],
  ["cuentas_ordenar", "ids: Vec<i64>", "()", "crate::cuentas::ordenar(db, &ids)"],
  ["categorias_listar", "", "Vec<crate::categorias::Categoria>", "conn: crate::categorias::listar(&conn)"],
  ["categoria_crear", "categoria: crate::categorias::NuevaCategoria", "i64", "crate::categorias::crear(db, &categoria)"],
  ["categoria_editar", "id: i64, categoria: crate::categorias::NuevaCategoria", "()", "crate::categorias::editar(db, id, &categoria)"],
  ["categoria_archivar", "id: i64, archivar: bool", "()", "crate::categorias::archivar(db, id, archivar)"],
  ["movimientos_listar", "filtro: crate::movimientos::Filtro", "crate::movimientos::Pagina", "conn: crate::movimientos::listar(&conn, &filtro)"],
  ["movimiento_crear", "movimiento: crate::movimientos::NuevoMovimiento", "i64", "crate::movimientos::crear(db, &movimiento)"],
  ["movimiento_editar", "id: i64, movimiento: crate::movimientos::NuevoMovimiento", "()", "crate::movimientos::editar(db, id, &movimiento)"],
  ["movimientos_borrar", "ids: Vec<i64>", "()", "crate::movimientos::borrar(db, &ids)"],
  ["movimientos_recategorizar", "ids: Vec<i64>, categoria: Option<i64>", "()", "crate::movimientos::recategorizar(db, &ids, categoria)"],
  ["bolsillos_listar", "", "Vec<crate::bolsillos::Bolsillo>", "conn: crate::bolsillos::listar(&conn)"],
  ["bolsillos_por_asignar", "", "i64", "conn: crate::bolsillos::por_asignar(&conn)"],
  ["bolsillo_crear", "bolsillo: crate::bolsillos::NuevoBolsillo", "i64", "crate::bolsillos::crear(db, &bolsillo)"],
  ["bolsillo_editar", "id: i64, bolsillo: crate::bolsillos::NuevoBolsillo", "()", "crate::bolsillos::editar(db, id, &bolsillo)"],
  ["bolsillo_archivar", "id: i64, archivar: bool", "()", "crate::bolsillos::archivar(db, id, archivar)"],
  ["bolsillos_mover", "desde: Option<i64>, hacia: Option<i64>, monto: i64, nota: Option<String>", "()", "crate::bolsillos::mover(db, desde, hacia, monto, nota)"],
  ["bolsillos_reglas", "", "Vec<crate::bolsillos::Regla>", "conn: crate::bolsillos::reglas(&conn)"],
  ["bolsillos_guardar_reglas", "reglas: Vec<crate::bolsillos::Regla>", "()", "crate::bolsillos::guardar_reglas(db, &reglas)"],
  ["bolsillos_vista_reparto", "total: i64", "Vec<(i64, i64)>", "conn: Ok(crate::bolsillos::repartir(total, &crate::bolsillos::reglas(&conn)?))"],
  ["bolsillos_distribuir", "total: i64", "()", "crate::bolsillos::distribuir(db, total).map(|_| ())"],
  ["bolsillos_sugerencias", "", "Vec<crate::bolsillos::Sugerencia>", "conn: crate::bolsillos::sugerencias(&conn)"],
  ["metas_listar", "", "Vec<crate::metas::Meta>", "conn: crate::metas::listar(&conn, &rutas)"],
  ["meta_crear", "meta: crate::metas::NuevaMeta", "i64", "crate::metas::crear(db, &meta)"],
  ["meta_editar", "id: i64, meta: crate::metas::NuevaMeta", "()", "crate::metas::editar(db, id, &meta)"],
  ["meta_mover", "id: i64, x: f64, y: f64", "()", "crate::metas::mover(db, id, x, y)"],
  ["meta_lograr", "id: i64, lograda: bool", "()", "crate::metas::lograr(db, id, lograda)"],
  ["meta_borrar", "id: i64", "()", "crate::metas::borrar(db, &rutas, id)"],
  ["hito_crear", "meta: i64, titulo: String, monto: i64, fecha: Option<String>", "i64", "crate::metas::crear_hito(db, meta, &titulo, monto, fecha.as_deref())"],
  ["hito_marcar", "id: i64, hecho: bool", "()", "crate::metas::marcar_hito(db, id, hecho)"],
  ["hito_borrar", "id: i64", "()", "crate::metas::borrar_hito(db, id)"],
  ["deseos_listar", "", "Vec<crate::deseos::Deseo>", "conn: crate::deseos::listar(&conn)"],
  ["deseo_crear", "deseo: crate::deseos::NuevoDeseo", "i64", "crate::deseos::crear(db, &deseo)"],
  ["deseo_editar", "id: i64, deseo: crate::deseos::NuevoDeseo", "()", "crate::deseos::editar(db, id, &deseo)"],
  ["deseo_cerrar", "id: i64, como: Option<String>", "()", "crate::deseos::cerrar(db, id, como.as_deref())"],
  ["deseo_borrar", "id: i64", "()", "crate::deseos::borrar(db, id)"],
  ["deudas_listar", "", "Vec<crate::deudas::Deuda>", "conn: crate::deudas::listar(&conn)"],
  ["deuda_crear", "deuda: crate::deudas::NuevaDeuda", "i64", "crate::deudas::crear(db, &deuda)"],
  ["deuda_editar", "id: i64, deuda: crate::deudas::NuevaDeuda", "()", "crate::deudas::editar(db, id, &deuda)"],
  ["deuda_borrar", "id: i64", "()", "crate::deudas::borrar(db, id)"],
  ["deuda_abonar", "deuda: i64, monto: i64, extra: i64, fecha: String, cuenta: Option<i64>", "()", "crate::deudas::abonar(db, deuda, monto, extra, &fecha, cuenta)"],
  ["deuda_deshacer_abono", "deuda: i64", "()", "crate::deudas::deshacer_abono(db, deuda)"],
  ["deudas_simular", "presupuesto: i64, estrategia: crate::deudas::Estrategia", "crate::deudas::Plan", "conn: crate::deudas::plan(&conn, presupuesto, estrategia)"],
  ["deuda_impacto_abono", "id: i64, extra_mensual: i64", "crate::deudas::ImpactoAbono", "conn: { let d = crate::deudas::listar(&conn)?.into_iter().find(|d| d.id == id).ok_or(ScError::NotFound)?; Ok(crate::deudas::impacto_abono(&d, extra_mensual)) }"],
  ["tarjetas_listar", "", "Vec<crate::productos::Tarjeta>", "conn: crate::productos::tarjetas(&conn)"],
  ["tarjeta_costo_avance", "monto: i64, cuotas: u16, ea_bp: u32, comision: i64", "crate::productos::CostoAvance", "Ok(crate::productos::costo_avance(monto, cuotas, ea_bp, comision))"],
  ["tarjeta_costo_cuotas", "monto: i64, cuotas: u16, ea_bp: u32", "crate::productos::CostoCuotas", "Ok(crate::productos::costo_cuotas(monto, cuotas, ea_bp))"],
  ["cdts_listar", "", "Vec<crate::productos::Cdt>", "conn: crate::productos::cdts(&conn)"],
  ["cdt_crear", "cdt: crate::productos::NuevoCdt", "i64", "crate::productos::crear_cdt(db, &cdt)"],
  ["cdt_cerrar", "id: i64, cerrar: bool", "()", "crate::productos::cerrar_cdt(db, id, cerrar)"],
  ["cdt_borrar", "id: i64", "()", "crate::productos::borrar_cdt(db, id)"],
  ["inversiones_listar", "", "Vec<crate::inversiones::Inversion>", "conn: crate::inversiones::listar(&conn)"],
  ["inversion_crear", "inversion: crate::inversiones::NuevaInversion", "i64", "crate::inversiones::crear(db, &inversion)"],
  ["inversion_editar", "id: i64, inversion: crate::inversiones::NuevaInversion", "()", "crate::inversiones::editar(db, id, &inversion)"],
  ["inversion_archivar", "id: i64, archivar: bool", "()", "crate::inversiones::archivar(db, id, archivar)"],
  ["inversion_borrar", "id: i64", "()", "crate::inversiones::borrar(db, id)"],
  ["inversion_operar", "operacion: crate::inversiones::NuevaOperacion", "i64", "crate::inversiones::operar(db, &operacion)"],
  ["inversion_borrar_operacion", "id: i64", "()", "crate::inversiones::borrar_operacion(db, id)"],
  ["inversion_fijar_precio", "id: i64, precio: String", "()", "conn: crate::inversiones::fijar_precio(&conn, id, &precio)"],
  ["activos_listar", "", "Vec<crate::activos::Activo>", "conn: crate::activos::listar(&conn)"],
  ["activo_crear", "activo: crate::activos::NuevoActivo", "i64", "crate::activos::crear(db, &activo)"],
  ["activo_editar", "id: i64, activo: crate::activos::NuevoActivo", "()", "crate::activos::editar(db, id, &activo)"],
  ["activo_borrar", "id: i64", "()", "crate::activos::borrar(db, id)"],
  ["activo_registrar", "activo: i64, tipo: String, monto: i64, fecha: String, nota: Option<String>", "i64", "crate::activos::registrar(db, activo, &tipo, monto, &fecha, nota)"],
  ["activo_borrar_registro", "id: i64", "()", "crate::activos::borrar_registro(db, id)"],
  ["cuaderno_clientes", "", "Vec<crate::cuaderno::Cliente>", "conn: crate::cuaderno::clientes(&conn)"],
  ["cuaderno_acuerdos", "cliente: Option<i64>", "Vec<crate::cuaderno::Acuerdo>", "conn: crate::cuaderno::acuerdos(&conn, cliente)"],
  ["cuaderno_cliente_crear", "cliente: crate::cuaderno::NuevoCliente", "i64", "crate::cuaderno::crear_cliente(db, &cliente)"],
  ["cuaderno_cliente_editar", "id: i64, cliente: crate::cuaderno::NuevoCliente", "()", "crate::cuaderno::editar_cliente(db, id, &cliente)"],
  ["cuaderno_cliente_archivar", "id: i64, archivar: bool", "()", "crate::cuaderno::archivar_cliente(db, id, archivar)"],
  ["cuaderno_acuerdo_crear", "acuerdo: crate::cuaderno::NuevoAcuerdo", "i64", "crate::cuaderno::crear_acuerdo(db, &acuerdo)"],
  ["cuaderno_acuerdo_borrar", "id: i64", "()", "crate::cuaderno::borrar_acuerdo(db, id)"],
  ["cuaderno_abonar", "acuerdo: i64, monto: i64, fecha: String, nota: Option<String>", "()", "crate::cuaderno::abonar(db, acuerdo, monto, &fecha, nota).map(|_| ())"],
  ["cuaderno_abono_borrar", "id: i64", "()", "crate::cuaderno::borrar_abono(db, id)"],
  ["cuaderno_recibo_texto", "id: i64", "String", "conn: crate::recibos::texto(&conn, id)"],
  ["grupos_listar", "", "Vec<crate::grupos::Grupo>", "conn: crate::grupos::listar(&conn)"],
  ["grupo_crear", "grupo: crate::grupos::NuevoGrupo", "i64", "conn: { let yo = crate::perfil::exigir(&conn)?.nombre; drop(conn); crate::grupos::crear(db, &grupo, &yo) }"],
  ["grupo_integrante", "grupo: i64, nombre: String", "i64", "crate::grupos::agregar_integrante(db, grupo, &nombre)"],
  ["grupo_cerrar", "id: i64, cerrar: bool", "()", "crate::grupos::cerrar(db, id, cerrar)"],
  ["grupo_borrar", "id: i64", "()", "crate::grupos::borrar(db, id)"],
  ["grupo_gastar", "gasto: crate::grupos::NuevoGastoGrupal", "i64", "crate::grupos::gastar(db, &gasto)"],
  ["grupo_borrar_gasto", "id: i64", "()", "crate::grupos::borrar_gasto(db, id)"],
  ["grupo_resumen", "id: i64", "String", "conn: { let g = crate::grupos::listar(&conn)?.into_iter().find(|g| g.id == id).ok_or(ScError::NotFound)?; Ok(crate::grupos::resumen(&g)) }"],
  ["suscripciones_listar", "", "Vec<crate::suscripciones::Suscripcion>", "conn: crate::suscripciones::listar(&conn)"],
  ["suscripciones_detectar", "", "Vec<crate::suscripciones::Candidata>", "conn: crate::suscripciones::detectar(&conn)"],
  ["suscripcion_crear", "suscripcion: crate::suscripciones::NuevaSuscripcion", "i64", "crate::suscripciones::crear(db, &suscripcion)"],
  ["suscripcion_editar", "id: i64, suscripcion: crate::suscripciones::NuevaSuscripcion", "()", "crate::suscripciones::editar(db, id, &suscripcion)"],
  ["suscripcion_cancelar", "id: i64, cancelar: bool", "()", "crate::suscripciones::cancelar(db, id, cancelar)"],
  ["suscripcion_borrar", "id: i64", "()", "crate::suscripciones::borrar(db, id)"],
  ["suscripcion_cobrar", "id: i64", "()", "crate::suscripciones::cobrar(db, id).map(|_| ())"],
  ["mercado_buscar", "texto: Option<String>", "Vec<crate::mercado::Producto>", "conn: crate::mercado::buscar(&conn, texto.as_deref())"],
  ["mercado_registrar", "precio: crate::mercado::NuevoPrecio", "i64", "{ let id = crate::mercado::registrar(db, &precio)?; crate::puente_precios::tras_cambio(db); Ok(id) }"],
  ["mercado_borrar_precio", "id: i64", "()", "{ crate::mercado::borrar_precio(db, id)?; crate::puente_precios::tras_cambio(db); Ok(()) }"],
  ["puente_precios_estado", "", "crate::puente_precios::EstadoPuente", "{ let actual = crate::puente_precios::sincronizar(db)?; Ok(actual) }"],
  ["puente_precios_fijar", "activo: bool", "crate::puente_precios::EstadoPuente", "crate::puente_precios::fijar(db, activo)"],
  ["mercado_borrar_producto", "id: i64", "()", "{ crate::mercado::borrar_producto(db, id)?; crate::puente_precios::tras_cambio(db); Ok(()) }"],
  ["lab_amortizar", "capital: i64, ea_bp: u32, plazo: u16, extra_mensual: i64", "crate::laboratorio::Amortizacion", "Ok(crate::laboratorio::amortizar(capital, ea_bp, plazo, extra_mensual))"],
  ["lab_interes_compuesto", "inicial: i64, aporte_mensual: i64, ea_bp: u32, anos: u16", "crate::laboratorio::Crecimiento", "Ok(crate::laboratorio::interes_compuesto(inicial, aporte_mensual, ea_bp, anos.min(80)))"],
  ["lab_abono_capital", "saldo: i64, ea_bp: u32, meses: u16, abono: i64", "crate::laboratorio::ImpactoAbonoCapital", "Ok(crate::laboratorio::abono_a_capital(saldo, ea_bp, meses, abono))"],
  ["lab_cdt", "capital: i64, ea_bp: u32, dias: u16", "i64", "Ok(crate::productos::rendimiento_cdt(capital, ea_bp, dias))"],
  ["tasas_listar", "", "Vec<crate::laboratorio::Tasa>", "conn: crate::laboratorio::tasas(&conn)"],
  ["tasa_fijar", "moneda: String, base: String, tasa: f64", "()", "conn: crate::laboratorio::fijar_tasa(&conn, &moneda, &base, tasa, \"manual\")"],
  ["convertir", "monto: i64, de: String, a: String", "Option<i64>", "conn: crate::laboratorio::convertir(&conn, monto, &de, &a)"],
  ["futuro_partida", "", "crate::futuro::PartidaFuturo", "conn: crate::futuro::partida(&conn)"],
  ["futuro_decisiones", "", "Vec<crate::futuro::DecisionFutura>", "conn: crate::futuro::decisiones(&conn)"],
  ["futuro_guardar_decision", "decision: crate::futuro::DecisionFutura", "i64", "crate::futuro::guardar_decision(db, &decision)"],
  ["futuro_borrar_decision", "id: i64", "()", "crate::futuro::borrar_decision(db, id)"],
  ["futuro_guardar_supuestos", "supuestos: crate::futuro::SupuestosFuturo", "()", "crate::futuro::guardar_supuestos(db, &supuestos)"],
  ["rio", "ano: i32", "crate::rio::Rio", "conn: crate::rio::rio(&conn, ano)"],
  ["rio_rama", "clave: String, desde: String, hasta: String", "Vec<crate::rio::LugarDeRama>", "conn: crate::rio::rama(&conn, &clave, &desde, &hasta)"],
  ["cierre_ver", "mes: Option<String>", "crate::cierre::Cierre", "conn: crate::cierre::cierre(&conn, mes.as_deref())"],
  ["cierre_marcar_paso", "mes: String, paso: String, hecho: bool", "()", "crate::cierre::marcar_paso(db, &mes, &paso, hecho)"],
  ["cierre_cerrar", "mes: String, cerrado: bool", "()", "crate::cierre::cerrar(db, &mes, cerrado)"],
  ["hallazgo_marcar_revisado", "huella: String", "()", "crate::cierre::marcar_revisado(db, &huella)"],
  ["mostrador_negocio", "", "Option<crate::mostrador::Negocio>", "conn: crate::mostrador::negocio(&conn)"],
  ["mostrador_guardar_negocio", "negocio: crate::mostrador::Negocio", "()", "crate::mostrador::guardar_negocio(db, &negocio)"],
  ["mostrador_articulos", "", "Vec<crate::mostrador::Articulo>", "conn: crate::mostrador::articulos(&conn)"],
  ["mostrador_crear_articulo", "articulo: crate::mostrador::NuevoArticulo", "i64", "crate::mostrador::crear_articulo(db, &articulo)"],
  ["mostrador_editar_articulo", "id: i64, articulo: crate::mostrador::NuevoArticulo", "()", "crate::mostrador::editar_articulo(db, id, &articulo)"],
  ["mostrador_archivar_articulo", "id: i64, archivar: bool", "()", "crate::mostrador::archivar_articulo(db, id, archivar)"],
  ["mostrador_registrar_entrada", "articulo: i64, cantidad: i64, costo: Option<i64>, nota: Option<String>", "()", "crate::mostrador::registrar_entrada(db, articulo, cantidad, costo, nota)"],
  ["mostrador_registrar_venta", "venta: crate::mostrador::NuevaVenta", "i64", "crate::mostrador::registrar_venta(db, &venta)"],
  ["mostrador_marcar_anulada", "id: i64", "()", "crate::mostrador::marcar_anulada(db, id)"],
  ["mostrador_ventas", "desde: String, hasta: String", "Vec<crate::mostrador::Venta>", "conn: crate::mostrador::ventas(&conn, &desde, &hasta)"],
  ["mostrador_resumen", "desde: String, hasta: String", "crate::mostrador::ResumenDeVentas", "conn: crate::mostrador::resumen(&conn, &desde, &hasta)"],
  ["mostrador_caja", "dia: String", "crate::mostrador::Caja", "conn: crate::mostrador::caja(&conn, &dia)"],
  ["mostrador_cerrar_caja", "dia: String, base: i64, contado: i64, nota: Option<String>", "()", "crate::mostrador::cerrar_caja(db, &dia, base, contado, nota)"],
  ["panel", "", "crate::panel::Panel", "conn: crate::panel::panel(&conn)"],
  ["panel_wrapped", "ano: i32", "crate::panel::Wrapped", "conn: crate::panel::wrapped(&conn, ano)"],
  ["panel_por_categoria", "desde: String, hasta: String", "Vec<crate::panel::PorCategoria>", "conn: { let m = crate::perfil::moneda(&conn)?; crate::panel::por_categoria(&conn, &m, &desde, &hasta) }"],
  ["panel_inflacion", "", "Vec<(String, i32)>", "conn: crate::panel::inflacion_por_categoria(&conn)"],
  ["agenda_proximos", "dias: i64", "Vec<crate::agenda::Vencimiento>", "conn: crate::agenda::proximos(&conn, crate::fechas::hoy(), dias.clamp(1, 366))"]
];

const salida = [
  '//! Los comandos de dominio de NB Capital.',
  '//!',
  '//! Generado por `scripts/generar-ordenes.mjs`: no editar a mano. Los comandos',
  '//! con diálogos o red viven en `comandos.rs`.',
  '',
  '#![allow(clippy::needless_pass_by_value)]',
  '',
  'use crate::comandos::en_db;',
  '#[allow(unused_imports)]',
  'use crate::error::{ScError, ScResult};',
  'use crate::Estado;',
  ''
];
for (const [nombre, args, ret, cuerpo] of C) {
  const firma = `estado: tauri::State<'_, Estado>${args ? `, ${args}` : ''}`;
  const pre = cuerpo.includes('&rutas') ? '    let rutas = estado.rutas.clone();\n' : '';
  let interior = cuerpo.startsWith('conn: ')
    ? `let conn = db.conexion()?;\n        ${cuerpo.slice(6)}`
    : cuerpo;
  let doc = '';
  if (ret.startsWith('Vec<')) {
    if (nombre === 'mercado_buscar') doc = '/// Cota: 300 productos, en la consulta.\n';
    else if (nombre === 'bolsillos_vista_reparto' || nombre === 'bolsillos_reglas')
      doc = '/// Cota: una entrada por bolsillo, que la propia lista de bolsillos acota.\n';
    else {
      doc = `/// Cota: ${MAX} elementos, recortada aquí; muy por encima del uso personal.\n`;
      interior = `let mut v = { ${interior} }?;\n        v.truncate(${MAX});\n        Ok(v)`;
    }
  }
  const param = /\bdb\b/.test(interior) ? 'db' : '_db';
  salida.push(
    `${doc}#[tauri::command]\npub async fn ${nombre}(${firma}) -> ScResult<${ret}> {\n${pre}    en_db(&estado, move |${param}| {\n        ${interior}\n    })\n    .await\n}\n`
  );
}
writeFileSync(join(RAIZ, 'src-tauri', 'src', 'ordenes.rs'), salida.join('\n'));

const lib = join(RAIZ, 'src-tauri', 'src', 'lib.rs');
const texto = readFileSync(lib, 'utf8');
const inicio = '            // ordenes: inicio (generado)\n';
const fin = '            // ordenes: fin\n';
const lista = C.map(([n]) => `            ordenes::${n},\n`).join('');
const a = texto.indexOf(inicio);
const b = texto.indexOf(fin);
if (a < 0 || b < a) throw new Error('lib.rs no tiene las marcas de ordenes');
writeFileSync(lib, texto.slice(0, a + inicio.length) + lista + texto.slice(b));
console.log(`Generados ${C.length} comandos de dominio.`);

// --- Envoltorios TypeScript ---------------------------------------------------

const ESCRIBE =
  /(crear|editar|archivar|borrar|ordenar|recategorizar|mover|guardar|distribuir|lograr|marcar|cerrar|abonar|deshacer|operar|fijar|registrar|integrante|gastar|cancelar|cobrar)/;
const camel = (s) => s.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());

function partir(texto) {
  const partes = [];
  let nivel = 0;
  let actual = '';
  for (const c of texto) {
    if (c === '<' || c === '(') nivel++;
    if (c === '>' || c === ')') nivel--;
    if (c === ',' && nivel === 0) {
      partes.push(actual.trim());
      actual = '';
    } else actual += c;
  }
  if (actual.trim()) partes.push(actual.trim());
  return partes;
}

const tipos = new Set();
function ts(rust) {
  const t = rust.trim();
  if (/^(i64|i32|u32|u16|u8|f64|usize)$/.test(t)) return 'number';
  if (t === 'bool') return 'boolean';
  if (t === 'String') return 'string';
  if (t === '()') return 'void';
  let m = t.match(/^Option<(.*)>$/);
  if (m) return `${ts(m[1])} | null`;
  m = t.match(/^Vec<(.*)>$/);
  if (m) return `Array<${ts(m[1])}>`;
  m = t.match(/^\((.*)\)$/);
  if (m) return `[${partir(m[1]).map(ts).join(', ')}]`;
  m = t.match(/^crate::\w+::(\w+)$/);
  if (m) {
    tipos.add(m[1]);
    return m[1];
  }
  throw new Error(`tipo sin traducir: ${t}`);
}

const funciones = [];
const escriben = [];
for (const [nombre, args, ret] of C) {
  const ps = args ? partir(args).map((a) => { const i = a.indexOf(':'); return [a.slice(0, i).trim(), a.slice(i + 1).trim()]; }) : [];
  const firma = ps.map(([n, t]) => `${camel(n)}: ${ts(t)}`).join(', ');
  const cuerpo = ps.length ? `, { ${ps.map(([n]) => camel(n)).join(', ')} }` : '';
  const r = ts(ret);
  funciones.push(
    `export function ${camel(nombre)}(${firma}): Promise<${r}> {\n  return call<${r}>('${nombre}'${cuerpo});\n}\n`
  );
  if (ESCRIBE.test(nombre)) escriben.push(nombre);
}
const ordenados = [...tipos].sort();
writeFileSync(
  join(RAIZ, 'src', 'lib', 'core', 'ipc', 'capital.ts'),
  [
    '/** Los comandos de dominio de NB Capital. Generado por `scripts/generar-ordenes.mjs`. */',
    '',
    `import type {\n${ordenados.map((t) => `  ${t}`).join(',\n')}\n} from '#lib/bindings/index.ts';`,
    "import { call } from './index';",
    "export { COMANDOS_DE_DOMINIO_QUE_CAMBIAN } from './capitalCambios';",
    '',
    ...funciones
  ].join('\n')
);
// Aparte y sin importaciones: `cambios.svelte.ts` lo lee al cargar y el puente lo
// importa a él, así que no puede depender de `capital.ts` sin formar un ciclo.
writeFileSync(
  join(RAIZ, 'src', 'lib', 'core', 'ipc', 'capitalCambios.ts'),
  [
    '/** Los comandos de dominio que escriben: invalidan las lecturas al terminar. Generado por `scripts/generar-ordenes.mjs`. */',
    `export const COMANDOS_DE_DOMINIO_QUE_CAMBIAN: readonly string[] = [\n${escriben.map((n) => `  '${n}'`).join(',\n')}\n];`,
    ''
  ].join('\n')
);
console.log(`Generados ${funciones.length} envoltorios TypeScript.`);
