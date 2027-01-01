/** Los comandos de dominio de NB Capital. Generado por `scripts/generar-ordenes.mjs`. */

import type {
  Activo,
  Acuerdo,
  Amortizacion,
  Articulo,
  Bolsillo,
  Caja,
  Candidata,
  Categoria,
  Cdt,
  Cierre,
  Cliente,
  CostoAvance,
  CostoCuotas,
  Crecimiento,
  Cuenta,
  DecisionFutura,
  Deseo,
  Deuda,
  EstadoPuente,
  Estrategia,
  Filtro,
  Grupo,
  ImpactoAbono,
  ImpactoAbonoCapital,
  Inversion,
  LugarDeRama,
  Meta,
  Negocio,
  NuevaCategoria,
  NuevaCuenta,
  NuevaDeuda,
  NuevaInversion,
  NuevaMeta,
  NuevaOperacion,
  NuevaSuscripcion,
  NuevaVenta,
  NuevoActivo,
  NuevoAcuerdo,
  NuevoArticulo,
  NuevoBolsillo,
  NuevoCdt,
  NuevoCliente,
  NuevoDeseo,
  NuevoGastoGrupal,
  NuevoGrupo,
  NuevoMovimiento,
  NuevoPrecio,
  Pagina,
  Panel,
  PartidaFuturo,
  Plan,
  PorCategoria,
  Producto,
  Regla,
  ResumenDeVentas,
  Rio,
  Sugerencia,
  SupuestosFuturo,
  Suscripcion,
  Tarjeta,
  Tasa,
  Vencimiento,
  Venta,
  Wrapped
} from '#lib/bindings/index.ts';
import { call } from './index';

export { COMANDOS_DE_DOMINIO_QUE_CAMBIAN } from './capitalCambios';

export function cuentasListar(conArchivadas: boolean): Promise<Array<Cuenta>> {
  return call<Array<Cuenta>>('cuentas_listar', { conArchivadas });
}

export function cuentaCrear(cuenta: NuevaCuenta): Promise<number> {
  return call<number>('cuenta_crear', { cuenta });
}

export function cuentaEditar(id: number, cuenta: NuevaCuenta): Promise<void> {
  return call<void>('cuenta_editar', { id, cuenta });
}

export function cuentaArchivar(id: number, archivar: boolean): Promise<void> {
  return call<void>('cuenta_archivar', { id, archivar });
}

export function cuentaBorrar(id: number): Promise<void> {
  return call<void>('cuenta_borrar', { id });
}

export function cuentasOrdenar(ids: Array<number>): Promise<void> {
  return call<void>('cuentas_ordenar', { ids });
}

export function categoriasListar(): Promise<Array<Categoria>> {
  return call<Array<Categoria>>('categorias_listar');
}

export function categoriaCrear(categoria: NuevaCategoria): Promise<number> {
  return call<number>('categoria_crear', { categoria });
}

export function categoriaEditar(id: number, categoria: NuevaCategoria): Promise<void> {
  return call<void>('categoria_editar', { id, categoria });
}

export function categoriaArchivar(id: number, archivar: boolean): Promise<void> {
  return call<void>('categoria_archivar', { id, archivar });
}

export function movimientosListar(filtro: Filtro): Promise<Pagina> {
  return call<Pagina>('movimientos_listar', { filtro });
}

export function movimientoCrear(movimiento: NuevoMovimiento): Promise<number> {
  return call<number>('movimiento_crear', { movimiento });
}

export function movimientoEditar(id: number, movimiento: NuevoMovimiento): Promise<void> {
  return call<void>('movimiento_editar', { id, movimiento });
}

export function movimientosBorrar(ids: Array<number>): Promise<void> {
  return call<void>('movimientos_borrar', { ids });
}

export function movimientosRecategorizar(
  ids: Array<number>,
  categoria: number | null
): Promise<void> {
  return call<void>('movimientos_recategorizar', { ids, categoria });
}

export function bolsillosListar(): Promise<Array<Bolsillo>> {
  return call<Array<Bolsillo>>('bolsillos_listar');
}

export function bolsillosPorAsignar(): Promise<number> {
  return call<number>('bolsillos_por_asignar');
}

export function bolsilloCrear(bolsillo: NuevoBolsillo): Promise<number> {
  return call<number>('bolsillo_crear', { bolsillo });
}

export function bolsilloEditar(id: number, bolsillo: NuevoBolsillo): Promise<void> {
  return call<void>('bolsillo_editar', { id, bolsillo });
}

export function bolsilloArchivar(id: number, archivar: boolean): Promise<void> {
  return call<void>('bolsillo_archivar', { id, archivar });
}

export function bolsillosMover(
  desde: number | null,
  hacia: number | null,
  monto: number,
  nota: string | null
): Promise<void> {
  return call<void>('bolsillos_mover', { desde, hacia, monto, nota });
}

export function bolsillosReglas(): Promise<Array<Regla>> {
  return call<Array<Regla>>('bolsillos_reglas');
}

export function bolsillosGuardarReglas(reglas: Array<Regla>): Promise<void> {
  return call<void>('bolsillos_guardar_reglas', { reglas });
}

export function bolsillosVistaReparto(total: number): Promise<Array<[number, number]>> {
  return call<Array<[number, number]>>('bolsillos_vista_reparto', { total });
}

export function bolsillosDistribuir(total: number): Promise<void> {
  return call<void>('bolsillos_distribuir', { total });
}

export function bolsillosSugerencias(): Promise<Array<Sugerencia>> {
  return call<Array<Sugerencia>>('bolsillos_sugerencias');
}

export function metasListar(): Promise<Array<Meta>> {
  return call<Array<Meta>>('metas_listar');
}

export function metaCrear(meta: NuevaMeta): Promise<number> {
  return call<number>('meta_crear', { meta });
}

export function metaEditar(id: number, meta: NuevaMeta): Promise<void> {
  return call<void>('meta_editar', { id, meta });
}

export function metaMover(id: number, x: number, y: number): Promise<void> {
  return call<void>('meta_mover', { id, x, y });
}

export function metaLograr(id: number, lograda: boolean): Promise<void> {
  return call<void>('meta_lograr', { id, lograda });
}

export function metaBorrar(id: number): Promise<void> {
  return call<void>('meta_borrar', { id });
}

export function hitoCrear(
  meta: number,
  titulo: string,
  monto: number,
  fecha: string | null
): Promise<number> {
  return call<number>('hito_crear', { meta, titulo, monto, fecha });
}

export function hitoMarcar(id: number, hecho: boolean): Promise<void> {
  return call<void>('hito_marcar', { id, hecho });
}

export function hitoBorrar(id: number): Promise<void> {
  return call<void>('hito_borrar', { id });
}

export function deseosListar(): Promise<Array<Deseo>> {
  return call<Array<Deseo>>('deseos_listar');
}

export function deseoCrear(deseo: NuevoDeseo): Promise<number> {
  return call<number>('deseo_crear', { deseo });
}

export function deseoEditar(id: number, deseo: NuevoDeseo): Promise<void> {
  return call<void>('deseo_editar', { id, deseo });
}

export function deseoCerrar(id: number, como: string | null): Promise<void> {
  return call<void>('deseo_cerrar', { id, como });
}

export function deseoBorrar(id: number): Promise<void> {
  return call<void>('deseo_borrar', { id });
}

export function deudasListar(): Promise<Array<Deuda>> {
  return call<Array<Deuda>>('deudas_listar');
}

export function deudaCrear(deuda: NuevaDeuda): Promise<number> {
  return call<number>('deuda_crear', { deuda });
}

export function deudaEditar(id: number, deuda: NuevaDeuda): Promise<void> {
  return call<void>('deuda_editar', { id, deuda });
}

export function deudaBorrar(id: number): Promise<void> {
  return call<void>('deuda_borrar', { id });
}

export function deudaAbonar(
  deuda: number,
  monto: number,
  extra: number,
  fecha: string,
  cuenta: number | null
): Promise<void> {
  return call<void>('deuda_abonar', { deuda, monto, extra, fecha, cuenta });
}

export function deudaDeshacerAbono(deuda: number): Promise<void> {
  return call<void>('deuda_deshacer_abono', { deuda });
}

export function deudasSimular(presupuesto: number, estrategia: Estrategia): Promise<Plan> {
  return call<Plan>('deudas_simular', { presupuesto, estrategia });
}

export function deudaImpactoAbono(id: number, extraMensual: number): Promise<ImpactoAbono> {
  return call<ImpactoAbono>('deuda_impacto_abono', { id, extraMensual });
}

export function tarjetasListar(): Promise<Array<Tarjeta>> {
  return call<Array<Tarjeta>>('tarjetas_listar');
}

export function tarjetaCostoAvance(
  monto: number,
  cuotas: number,
  eaBp: number,
  comision: number
): Promise<CostoAvance> {
  return call<CostoAvance>('tarjeta_costo_avance', { monto, cuotas, eaBp, comision });
}

export function tarjetaCostoCuotas(
  monto: number,
  cuotas: number,
  eaBp: number
): Promise<CostoCuotas> {
  return call<CostoCuotas>('tarjeta_costo_cuotas', { monto, cuotas, eaBp });
}

export function cdtsListar(): Promise<Array<Cdt>> {
  return call<Array<Cdt>>('cdts_listar');
}

export function cdtCrear(cdt: NuevoCdt): Promise<number> {
  return call<number>('cdt_crear', { cdt });
}

export function cdtCerrar(id: number, cerrar: boolean): Promise<void> {
  return call<void>('cdt_cerrar', { id, cerrar });
}

export function cdtBorrar(id: number): Promise<void> {
  return call<void>('cdt_borrar', { id });
}

export function inversionesListar(): Promise<Array<Inversion>> {
  return call<Array<Inversion>>('inversiones_listar');
}

export function inversionCrear(inversion: NuevaInversion): Promise<number> {
  return call<number>('inversion_crear', { inversion });
}

export function inversionEditar(id: number, inversion: NuevaInversion): Promise<void> {
  return call<void>('inversion_editar', { id, inversion });
}

export function inversionArchivar(id: number, archivar: boolean): Promise<void> {
  return call<void>('inversion_archivar', { id, archivar });
}

export function inversionBorrar(id: number): Promise<void> {
  return call<void>('inversion_borrar', { id });
}

export function inversionOperar(operacion: NuevaOperacion): Promise<number> {
  return call<number>('inversion_operar', { operacion });
}

export function inversionBorrarOperacion(id: number): Promise<void> {
  return call<void>('inversion_borrar_operacion', { id });
}

export function inversionFijarPrecio(id: number, precio: string): Promise<void> {
  return call<void>('inversion_fijar_precio', { id, precio });
}

export function activosListar(): Promise<Array<Activo>> {
  return call<Array<Activo>>('activos_listar');
}

export function activoCrear(activo: NuevoActivo): Promise<number> {
  return call<number>('activo_crear', { activo });
}

export function activoEditar(id: number, activo: NuevoActivo): Promise<void> {
  return call<void>('activo_editar', { id, activo });
}

export function activoBorrar(id: number): Promise<void> {
  return call<void>('activo_borrar', { id });
}

export function activoRegistrar(
  activo: number,
  tipo: string,
  monto: number,
  fecha: string,
  nota: string | null
): Promise<number> {
  return call<number>('activo_registrar', { activo, tipo, monto, fecha, nota });
}

export function activoBorrarRegistro(id: number): Promise<void> {
  return call<void>('activo_borrar_registro', { id });
}

export function cuadernoClientes(): Promise<Array<Cliente>> {
  return call<Array<Cliente>>('cuaderno_clientes');
}

export function cuadernoAcuerdos(cliente: number | null): Promise<Array<Acuerdo>> {
  return call<Array<Acuerdo>>('cuaderno_acuerdos', { cliente });
}

export function cuadernoClienteCrear(cliente: NuevoCliente): Promise<number> {
  return call<number>('cuaderno_cliente_crear', { cliente });
}

export function cuadernoClienteEditar(id: number, cliente: NuevoCliente): Promise<void> {
  return call<void>('cuaderno_cliente_editar', { id, cliente });
}

export function cuadernoClienteArchivar(id: number, archivar: boolean): Promise<void> {
  return call<void>('cuaderno_cliente_archivar', { id, archivar });
}

export function cuadernoAcuerdoCrear(acuerdo: NuevoAcuerdo): Promise<number> {
  return call<number>('cuaderno_acuerdo_crear', { acuerdo });
}

export function cuadernoAcuerdoBorrar(id: number): Promise<void> {
  return call<void>('cuaderno_acuerdo_borrar', { id });
}

export function cuadernoAbonar(
  acuerdo: number,
  monto: number,
  fecha: string,
  nota: string | null
): Promise<void> {
  return call<void>('cuaderno_abonar', { acuerdo, monto, fecha, nota });
}

export function cuadernoAbonoBorrar(id: number): Promise<void> {
  return call<void>('cuaderno_abono_borrar', { id });
}

export function cuadernoReciboTexto(id: number): Promise<string> {
  return call<string>('cuaderno_recibo_texto', { id });
}

export function gruposListar(): Promise<Array<Grupo>> {
  return call<Array<Grupo>>('grupos_listar');
}

export function grupoCrear(grupo: NuevoGrupo): Promise<number> {
  return call<number>('grupo_crear', { grupo });
}

export function grupoIntegrante(grupo: number, nombre: string): Promise<number> {
  return call<number>('grupo_integrante', { grupo, nombre });
}

export function grupoCerrar(id: number, cerrar: boolean): Promise<void> {
  return call<void>('grupo_cerrar', { id, cerrar });
}

export function grupoBorrar(id: number): Promise<void> {
  return call<void>('grupo_borrar', { id });
}

export function grupoGastar(gasto: NuevoGastoGrupal): Promise<number> {
  return call<number>('grupo_gastar', { gasto });
}

export function grupoBorrarGasto(id: number): Promise<void> {
  return call<void>('grupo_borrar_gasto', { id });
}

export function grupoResumen(id: number): Promise<string> {
  return call<string>('grupo_resumen', { id });
}

export function suscripcionesListar(): Promise<Array<Suscripcion>> {
  return call<Array<Suscripcion>>('suscripciones_listar');
}

export function suscripcionesDetectar(): Promise<Array<Candidata>> {
  return call<Array<Candidata>>('suscripciones_detectar');
}

export function suscripcionCrear(suscripcion: NuevaSuscripcion): Promise<number> {
  return call<number>('suscripcion_crear', { suscripcion });
}

export function suscripcionEditar(id: number, suscripcion: NuevaSuscripcion): Promise<void> {
  return call<void>('suscripcion_editar', { id, suscripcion });
}

export function suscripcionCancelar(id: number, cancelar: boolean): Promise<void> {
  return call<void>('suscripcion_cancelar', { id, cancelar });
}

export function suscripcionBorrar(id: number): Promise<void> {
  return call<void>('suscripcion_borrar', { id });
}

export function suscripcionCobrar(id: number): Promise<void> {
  return call<void>('suscripcion_cobrar', { id });
}

export function mercadoBuscar(texto: string | null): Promise<Array<Producto>> {
  return call<Array<Producto>>('mercado_buscar', { texto });
}

export function mercadoRegistrar(precio: NuevoPrecio): Promise<number> {
  return call<number>('mercado_registrar', { precio });
}

export function mercadoBorrarPrecio(id: number): Promise<void> {
  return call<void>('mercado_borrar_precio', { id });
}

export function puentePreciosEstado(): Promise<EstadoPuente> {
  return call<EstadoPuente>('puente_precios_estado');
}

export function puentePreciosFijar(activo: boolean): Promise<EstadoPuente> {
  return call<EstadoPuente>('puente_precios_fijar', { activo });
}

export function mercadoBorrarProducto(id: number): Promise<void> {
  return call<void>('mercado_borrar_producto', { id });
}

export function labAmortizar(
  capital: number,
  eaBp: number,
  plazo: number,
  extraMensual: number
): Promise<Amortizacion> {
  return call<Amortizacion>('lab_amortizar', { capital, eaBp, plazo, extraMensual });
}

export function labInteresCompuesto(
  inicial: number,
  aporteMensual: number,
  eaBp: number,
  anos: number
): Promise<Crecimiento> {
  return call<Crecimiento>('lab_interes_compuesto', { inicial, aporteMensual, eaBp, anos });
}

export function labAbonoCapital(
  saldo: number,
  eaBp: number,
  meses: number,
  abono: number
): Promise<ImpactoAbonoCapital> {
  return call<ImpactoAbonoCapital>('lab_abono_capital', { saldo, eaBp, meses, abono });
}

export function labCdt(capital: number, eaBp: number, dias: number): Promise<number> {
  return call<number>('lab_cdt', { capital, eaBp, dias });
}

export function tasasListar(): Promise<Array<Tasa>> {
  return call<Array<Tasa>>('tasas_listar');
}

export function tasaFijar(moneda: string, base: string, tasa: number): Promise<void> {
  return call<void>('tasa_fijar', { moneda, base, tasa });
}

export function convertir(monto: number, de: string, a: string): Promise<number | null> {
  return call<number | null>('convertir', { monto, de, a });
}

export function futuroPartida(): Promise<PartidaFuturo> {
  return call<PartidaFuturo>('futuro_partida');
}

export function futuroDecisiones(): Promise<Array<DecisionFutura>> {
  return call<Array<DecisionFutura>>('futuro_decisiones');
}

export function futuroGuardarDecision(decision: DecisionFutura): Promise<number> {
  return call<number>('futuro_guardar_decision', { decision });
}

export function futuroBorrarDecision(id: number): Promise<void> {
  return call<void>('futuro_borrar_decision', { id });
}

export function futuroGuardarSupuestos(supuestos: SupuestosFuturo): Promise<void> {
  return call<void>('futuro_guardar_supuestos', { supuestos });
}

export function rio(ano: number): Promise<Rio> {
  return call<Rio>('rio', { ano });
}

export function rioRama(clave: string, desde: string, hasta: string): Promise<Array<LugarDeRama>> {
  return call<Array<LugarDeRama>>('rio_rama', { clave, desde, hasta });
}

export function cierreVer(mes: string | null): Promise<Cierre> {
  return call<Cierre>('cierre_ver', { mes });
}

export function cierreMarcarPaso(mes: string, paso: string, hecho: boolean): Promise<void> {
  return call<void>('cierre_marcar_paso', { mes, paso, hecho });
}

export function cierreCerrar(mes: string, cerrado: boolean): Promise<void> {
  return call<void>('cierre_cerrar', { mes, cerrado });
}

export function hallazgoMarcarRevisado(huella: string): Promise<void> {
  return call<void>('hallazgo_marcar_revisado', { huella });
}

export function mostradorNegocio(): Promise<Negocio | null> {
  return call<Negocio | null>('mostrador_negocio');
}

export function mostradorGuardarNegocio(negocio: Negocio): Promise<void> {
  return call<void>('mostrador_guardar_negocio', { negocio });
}

export function mostradorArticulos(): Promise<Array<Articulo>> {
  return call<Array<Articulo>>('mostrador_articulos');
}

export function mostradorCrearArticulo(articulo: NuevoArticulo): Promise<number> {
  return call<number>('mostrador_crear_articulo', { articulo });
}

export function mostradorEditarArticulo(id: number, articulo: NuevoArticulo): Promise<void> {
  return call<void>('mostrador_editar_articulo', { id, articulo });
}

export function mostradorArchivarArticulo(id: number, archivar: boolean): Promise<void> {
  return call<void>('mostrador_archivar_articulo', { id, archivar });
}

export function mostradorRegistrarEntrada(
  articulo: number,
  cantidad: number,
  costo: number | null,
  nota: string | null
): Promise<void> {
  return call<void>('mostrador_registrar_entrada', { articulo, cantidad, costo, nota });
}

export function mostradorRegistrarVenta(venta: NuevaVenta): Promise<number> {
  return call<number>('mostrador_registrar_venta', { venta });
}

export function mostradorMarcarAnulada(id: number): Promise<void> {
  return call<void>('mostrador_marcar_anulada', { id });
}

export function mostradorVentas(desde: string, hasta: string): Promise<Array<Venta>> {
  return call<Array<Venta>>('mostrador_ventas', { desde, hasta });
}

export function mostradorResumen(desde: string, hasta: string): Promise<ResumenDeVentas> {
  return call<ResumenDeVentas>('mostrador_resumen', { desde, hasta });
}

export function mostradorCaja(dia: string): Promise<Caja> {
  return call<Caja>('mostrador_caja', { dia });
}

export function mostradorCerrarCaja(
  dia: string,
  base: number,
  contado: number,
  nota: string | null
): Promise<void> {
  return call<void>('mostrador_cerrar_caja', { dia, base, contado, nota });
}

export function panel(): Promise<Panel> {
  return call<Panel>('panel');
}

export function panelWrapped(ano: number): Promise<Wrapped> {
  return call<Wrapped>('panel_wrapped', { ano });
}

export function panelPorCategoria(desde: string, hasta: string): Promise<Array<PorCategoria>> {
  return call<Array<PorCategoria>>('panel_por_categoria', { desde, hasta });
}

export function panelInflacion(): Promise<Array<[string, number]>> {
  return call<Array<[string, number]>>('panel_inflacion');
}

export function agendaProximos(dias: number): Promise<Array<Vencimiento>> {
  return call<Array<Vencimiento>>('agenda_proximos', { dias });
}
