//! Los comandos de dominio de NB Capital.
//!
//! Generado por `scripts/generar-ordenes.mjs`: no editar a mano. Los comandos
//! con diálogos o red viven en `comandos.rs`.

#![allow(clippy::needless_pass_by_value)]

use crate::comandos::en_db;
#[allow(unused_imports)]
use crate::error::{ScError, ScResult};
use crate::Estado;

/// Cota: 5000 elementos, recortada aquí; muy por encima del uso personal.
#[tauri::command]
pub async fn cuentas_listar(
    estado: tauri::State<'_, Estado>,
    con_archivadas: bool,
) -> ScResult<Vec<crate::cuentas::Cuenta>> {
    en_db(&estado, move |db| {
        let mut v = {
            let conn = db.conexion()?;
            crate::cuentas::listar(&conn, con_archivadas)
        }?;
        v.truncate(5000);
        Ok(v)
    })
    .await
}

#[tauri::command]
pub async fn cuenta_crear(
    estado: tauri::State<'_, Estado>,
    cuenta: crate::cuentas::NuevaCuenta,
) -> ScResult<i64> {
    en_db(&estado, move |db| crate::cuentas::crear(db, &cuenta)).await
}

#[tauri::command]
pub async fn cuenta_editar(
    estado: tauri::State<'_, Estado>,
    id: i64,
    cuenta: crate::cuentas::NuevaCuenta,
) -> ScResult<()> {
    en_db(&estado, move |db| crate::cuentas::editar(db, id, &cuenta)).await
}

#[tauri::command]
pub async fn cuenta_archivar(
    estado: tauri::State<'_, Estado>,
    id: i64,
    archivar: bool,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::cuentas::archivar(db, id, archivar)
    })
    .await
}

#[tauri::command]
pub async fn cuenta_borrar(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| crate::cuentas::borrar(db, id)).await
}

#[tauri::command]
pub async fn cuentas_ordenar(estado: tauri::State<'_, Estado>, ids: Vec<i64>) -> ScResult<()> {
    en_db(&estado, move |db| crate::cuentas::ordenar(db, &ids)).await
}

/// Cota: 5000 elementos, recortada aquí; muy por encima del uso personal.
#[tauri::command]
pub async fn categorias_listar(
    estado: tauri::State<'_, Estado>,
) -> ScResult<Vec<crate::categorias::Categoria>> {
    en_db(&estado, move |db| {
        let mut v = {
            let conn = db.conexion()?;
            crate::categorias::listar(&conn)
        }?;
        v.truncate(5000);
        Ok(v)
    })
    .await
}

#[tauri::command]
pub async fn categoria_crear(
    estado: tauri::State<'_, Estado>,
    categoria: crate::categorias::NuevaCategoria,
) -> ScResult<i64> {
    en_db(&estado, move |db| crate::categorias::crear(db, &categoria)).await
}

#[tauri::command]
pub async fn categoria_editar(
    estado: tauri::State<'_, Estado>,
    id: i64,
    categoria: crate::categorias::NuevaCategoria,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::categorias::editar(db, id, &categoria)
    })
    .await
}

#[tauri::command]
pub async fn categoria_archivar(
    estado: tauri::State<'_, Estado>,
    id: i64,
    archivar: bool,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::categorias::archivar(db, id, archivar)
    })
    .await
}

#[tauri::command]
pub async fn movimientos_listar(
    estado: tauri::State<'_, Estado>,
    filtro: crate::movimientos::Filtro,
) -> ScResult<crate::movimientos::Pagina> {
    en_db(&estado, move |db| {
        let conn = db.conexion()?;
        crate::movimientos::listar(&conn, &filtro)
    })
    .await
}

#[tauri::command]
pub async fn movimiento_crear(
    estado: tauri::State<'_, Estado>,
    movimiento: crate::movimientos::NuevoMovimiento,
) -> ScResult<i64> {
    en_db(&estado, move |db| {
        crate::movimientos::crear(db, &movimiento)
    })
    .await
}

#[tauri::command]
pub async fn movimiento_editar(
    estado: tauri::State<'_, Estado>,
    id: i64,
    movimiento: crate::movimientos::NuevoMovimiento,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::movimientos::editar(db, id, &movimiento)
    })
    .await
}

#[tauri::command]
pub async fn movimientos_borrar(estado: tauri::State<'_, Estado>, ids: Vec<i64>) -> ScResult<()> {
    en_db(&estado, move |db| crate::movimientos::borrar(db, &ids)).await
}

#[tauri::command]
pub async fn movimientos_recategorizar(
    estado: tauri::State<'_, Estado>,
    ids: Vec<i64>,
    categoria: Option<i64>,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::movimientos::recategorizar(db, &ids, categoria)
    })
    .await
}

/// Cota: 5000 elementos, recortada aquí; muy por encima del uso personal.
#[tauri::command]
pub async fn bolsillos_listar(
    estado: tauri::State<'_, Estado>,
) -> ScResult<Vec<crate::bolsillos::Bolsillo>> {
    en_db(&estado, move |db| {
        let mut v = {
            let conn = db.conexion()?;
            crate::bolsillos::listar(&conn)
        }?;
        v.truncate(5000);
        Ok(v)
    })
    .await
}

#[tauri::command]
pub async fn bolsillos_por_asignar(estado: tauri::State<'_, Estado>) -> ScResult<i64> {
    en_db(&estado, move |db| {
        let conn = db.conexion()?;
        crate::bolsillos::por_asignar(&conn)
    })
    .await
}

#[tauri::command]
pub async fn bolsillo_crear(
    estado: tauri::State<'_, Estado>,
    bolsillo: crate::bolsillos::NuevoBolsillo,
) -> ScResult<i64> {
    en_db(&estado, move |db| crate::bolsillos::crear(db, &bolsillo)).await
}

#[tauri::command]
pub async fn bolsillo_editar(
    estado: tauri::State<'_, Estado>,
    id: i64,
    bolsillo: crate::bolsillos::NuevoBolsillo,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::bolsillos::editar(db, id, &bolsillo)
    })
    .await
}

#[tauri::command]
pub async fn bolsillo_archivar(
    estado: tauri::State<'_, Estado>,
    id: i64,
    archivar: bool,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::bolsillos::archivar(db, id, archivar)
    })
    .await
}

#[tauri::command]
pub async fn bolsillos_mover(
    estado: tauri::State<'_, Estado>,
    desde: Option<i64>,
    hacia: Option<i64>,
    monto: i64,
    nota: Option<String>,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::bolsillos::mover(db, desde, hacia, monto, nota)
    })
    .await
}

/// Cota: una entrada por bolsillo, que la propia lista de bolsillos acota.
#[tauri::command]
pub async fn bolsillos_reglas(
    estado: tauri::State<'_, Estado>,
) -> ScResult<Vec<crate::bolsillos::Regla>> {
    en_db(&estado, move |db| {
        let conn = db.conexion()?;
        crate::bolsillos::reglas(&conn)
    })
    .await
}

#[tauri::command]
pub async fn bolsillos_guardar_reglas(
    estado: tauri::State<'_, Estado>,
    reglas: Vec<crate::bolsillos::Regla>,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::bolsillos::guardar_reglas(db, &reglas)
    })
    .await
}

/// Cota: una entrada por bolsillo, que la propia lista de bolsillos acota.
#[tauri::command]
pub async fn bolsillos_vista_reparto(
    estado: tauri::State<'_, Estado>,
    total: i64,
) -> ScResult<Vec<(i64, i64)>> {
    en_db(&estado, move |db| {
        let conn = db.conexion()?;
        Ok(crate::bolsillos::repartir(
            total,
            &crate::bolsillos::reglas(&conn)?,
        ))
    })
    .await
}

#[tauri::command]
pub async fn bolsillos_distribuir(estado: tauri::State<'_, Estado>, total: i64) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::bolsillos::distribuir(db, total).map(|_| ())
    })
    .await
}

/// Cota: 5000 elementos, recortada aquí; muy por encima del uso personal.
#[tauri::command]
pub async fn bolsillos_sugerencias(
    estado: tauri::State<'_, Estado>,
) -> ScResult<Vec<crate::bolsillos::Sugerencia>> {
    en_db(&estado, move |db| {
        let mut v = {
            let conn = db.conexion()?;
            crate::bolsillos::sugerencias(&conn)
        }?;
        v.truncate(5000);
        Ok(v)
    })
    .await
}

/// Cota: 5000 elementos, recortada aquí; muy por encima del uso personal.
#[tauri::command]
pub async fn metas_listar(estado: tauri::State<'_, Estado>) -> ScResult<Vec<crate::metas::Meta>> {
    let rutas = estado.rutas.clone();
    en_db(&estado, move |db| {
        let mut v = {
            let conn = db.conexion()?;
            crate::metas::listar(&conn, &rutas)
        }?;
        v.truncate(5000);
        Ok(v)
    })
    .await
}

#[tauri::command]
pub async fn meta_crear(
    estado: tauri::State<'_, Estado>,
    meta: crate::metas::NuevaMeta,
) -> ScResult<i64> {
    en_db(&estado, move |db| crate::metas::crear(db, &meta)).await
}

#[tauri::command]
pub async fn meta_editar(
    estado: tauri::State<'_, Estado>,
    id: i64,
    meta: crate::metas::NuevaMeta,
) -> ScResult<()> {
    en_db(&estado, move |db| crate::metas::editar(db, id, &meta)).await
}

#[tauri::command]
pub async fn meta_mover(estado: tauri::State<'_, Estado>, id: i64, x: f64, y: f64) -> ScResult<()> {
    en_db(&estado, move |db| crate::metas::mover(db, id, x, y)).await
}

#[tauri::command]
pub async fn meta_lograr(estado: tauri::State<'_, Estado>, id: i64, lograda: bool) -> ScResult<()> {
    en_db(&estado, move |db| crate::metas::lograr(db, id, lograda)).await
}

#[tauri::command]
pub async fn meta_borrar(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    let rutas = estado.rutas.clone();
    en_db(&estado, move |db| crate::metas::borrar(db, &rutas, id)).await
}

#[tauri::command]
pub async fn hito_crear(
    estado: tauri::State<'_, Estado>,
    meta: i64,
    titulo: String,
    monto: i64,
    fecha: Option<String>,
) -> ScResult<i64> {
    en_db(&estado, move |db| {
        crate::metas::crear_hito(db, meta, &titulo, monto, fecha.as_deref())
    })
    .await
}

#[tauri::command]
pub async fn hito_marcar(estado: tauri::State<'_, Estado>, id: i64, hecho: bool) -> ScResult<()> {
    en_db(&estado, move |db| crate::metas::marcar_hito(db, id, hecho)).await
}

#[tauri::command]
pub async fn hito_borrar(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| crate::metas::borrar_hito(db, id)).await
}

/// Cota: 5000 elementos, recortada aquí; muy por encima del uso personal.
#[tauri::command]
pub async fn deseos_listar(
    estado: tauri::State<'_, Estado>,
) -> ScResult<Vec<crate::deseos::Deseo>> {
    en_db(&estado, move |db| {
        let mut v = {
            let conn = db.conexion()?;
            crate::deseos::listar(&conn)
        }?;
        v.truncate(5000);
        Ok(v)
    })
    .await
}

#[tauri::command]
pub async fn deseo_crear(
    estado: tauri::State<'_, Estado>,
    deseo: crate::deseos::NuevoDeseo,
) -> ScResult<i64> {
    en_db(&estado, move |db| crate::deseos::crear(db, &deseo)).await
}

#[tauri::command]
pub async fn deseo_editar(
    estado: tauri::State<'_, Estado>,
    id: i64,
    deseo: crate::deseos::NuevoDeseo,
) -> ScResult<()> {
    en_db(&estado, move |db| crate::deseos::editar(db, id, &deseo)).await
}

#[tauri::command]
pub async fn deseo_cerrar(
    estado: tauri::State<'_, Estado>,
    id: i64,
    como: Option<String>,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::deseos::cerrar(db, id, como.as_deref())
    })
    .await
}

#[tauri::command]
pub async fn deseo_borrar(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| crate::deseos::borrar(db, id)).await
}

/// Cota: 5000 elementos, recortada aquí; muy por encima del uso personal.
#[tauri::command]
pub async fn deudas_listar(
    estado: tauri::State<'_, Estado>,
) -> ScResult<Vec<crate::deudas::Deuda>> {
    en_db(&estado, move |db| {
        let mut v = {
            let conn = db.conexion()?;
            crate::deudas::listar(&conn)
        }?;
        v.truncate(5000);
        Ok(v)
    })
    .await
}

#[tauri::command]
pub async fn deuda_crear(
    estado: tauri::State<'_, Estado>,
    deuda: crate::deudas::NuevaDeuda,
) -> ScResult<i64> {
    en_db(&estado, move |db| crate::deudas::crear(db, &deuda)).await
}

#[tauri::command]
pub async fn deuda_editar(
    estado: tauri::State<'_, Estado>,
    id: i64,
    deuda: crate::deudas::NuevaDeuda,
) -> ScResult<()> {
    en_db(&estado, move |db| crate::deudas::editar(db, id, &deuda)).await
}

#[tauri::command]
pub async fn deuda_borrar(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| crate::deudas::borrar(db, id)).await
}

#[tauri::command]
pub async fn deuda_abonar(
    estado: tauri::State<'_, Estado>,
    deuda: i64,
    monto: i64,
    extra: i64,
    fecha: String,
    cuenta: Option<i64>,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::deudas::abonar(db, deuda, monto, extra, &fecha, cuenta)
    })
    .await
}

#[tauri::command]
pub async fn deuda_deshacer_abono(estado: tauri::State<'_, Estado>, deuda: i64) -> ScResult<()> {
    en_db(&estado, move |db| crate::deudas::deshacer_abono(db, deuda)).await
}

#[tauri::command]
pub async fn deudas_simular(
    estado: tauri::State<'_, Estado>,
    presupuesto: i64,
    estrategia: crate::deudas::Estrategia,
) -> ScResult<crate::deudas::Plan> {
    en_db(&estado, move |db| {
        let conn = db.conexion()?;
        crate::deudas::plan(&conn, presupuesto, estrategia)
    })
    .await
}

#[tauri::command]
pub async fn deuda_impacto_abono(
    estado: tauri::State<'_, Estado>,
    id: i64,
    extra_mensual: i64,
) -> ScResult<crate::deudas::ImpactoAbono> {
    en_db(&estado, move |db| {
        let conn = db.conexion()?;
        {
            let d = crate::deudas::listar(&conn)?
                .into_iter()
                .find(|d| d.id == id)
                .ok_or(ScError::NotFound)?;
            Ok(crate::deudas::impacto_abono(&d, extra_mensual))
        }
    })
    .await
}

/// Cota: 5000 elementos, recortada aquí; muy por encima del uso personal.
#[tauri::command]
pub async fn tarjetas_listar(
    estado: tauri::State<'_, Estado>,
) -> ScResult<Vec<crate::productos::Tarjeta>> {
    en_db(&estado, move |db| {
        let mut v = {
            let conn = db.conexion()?;
            crate::productos::tarjetas(&conn)
        }?;
        v.truncate(5000);
        Ok(v)
    })
    .await
}

#[tauri::command]
pub async fn tarjeta_costo_avance(
    estado: tauri::State<'_, Estado>,
    monto: i64,
    cuotas: u16,
    ea_bp: u32,
    comision: i64,
) -> ScResult<crate::productos::CostoAvance> {
    en_db(&estado, move |_db| {
        Ok(crate::productos::costo_avance(
            monto, cuotas, ea_bp, comision,
        ))
    })
    .await
}

#[tauri::command]
pub async fn tarjeta_costo_cuotas(
    estado: tauri::State<'_, Estado>,
    monto: i64,
    cuotas: u16,
    ea_bp: u32,
) -> ScResult<crate::productos::CostoCuotas> {
    en_db(&estado, move |_db| {
        Ok(crate::productos::costo_cuotas(monto, cuotas, ea_bp))
    })
    .await
}

/// Cota: 5000 elementos, recortada aquí; muy por encima del uso personal.
#[tauri::command]
pub async fn cdts_listar(estado: tauri::State<'_, Estado>) -> ScResult<Vec<crate::productos::Cdt>> {
    en_db(&estado, move |db| {
        let mut v = {
            let conn = db.conexion()?;
            crate::productos::cdts(&conn)
        }?;
        v.truncate(5000);
        Ok(v)
    })
    .await
}

#[tauri::command]
pub async fn cdt_crear(
    estado: tauri::State<'_, Estado>,
    cdt: crate::productos::NuevoCdt,
) -> ScResult<i64> {
    en_db(&estado, move |db| crate::productos::crear_cdt(db, &cdt)).await
}

#[tauri::command]
pub async fn cdt_cerrar(estado: tauri::State<'_, Estado>, id: i64, cerrar: bool) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::productos::cerrar_cdt(db, id, cerrar)
    })
    .await
}

#[tauri::command]
pub async fn cdt_borrar(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| crate::productos::borrar_cdt(db, id)).await
}

/// Cota: 5000 elementos, recortada aquí; muy por encima del uso personal.
#[tauri::command]
pub async fn inversiones_listar(
    estado: tauri::State<'_, Estado>,
) -> ScResult<Vec<crate::inversiones::Inversion>> {
    en_db(&estado, move |db| {
        let mut v = {
            let conn = db.conexion()?;
            crate::inversiones::listar(&conn)
        }?;
        v.truncate(5000);
        Ok(v)
    })
    .await
}

#[tauri::command]
pub async fn inversion_crear(
    estado: tauri::State<'_, Estado>,
    inversion: crate::inversiones::NuevaInversion,
) -> ScResult<i64> {
    en_db(&estado, move |db| crate::inversiones::crear(db, &inversion)).await
}

#[tauri::command]
pub async fn inversion_editar(
    estado: tauri::State<'_, Estado>,
    id: i64,
    inversion: crate::inversiones::NuevaInversion,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::inversiones::editar(db, id, &inversion)
    })
    .await
}

#[tauri::command]
pub async fn inversion_archivar(
    estado: tauri::State<'_, Estado>,
    id: i64,
    archivar: bool,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::inversiones::archivar(db, id, archivar)
    })
    .await
}

#[tauri::command]
pub async fn inversion_borrar(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| crate::inversiones::borrar(db, id)).await
}

#[tauri::command]
pub async fn inversion_operar(
    estado: tauri::State<'_, Estado>,
    operacion: crate::inversiones::NuevaOperacion,
) -> ScResult<i64> {
    en_db(&estado, move |db| {
        crate::inversiones::operar(db, &operacion)
    })
    .await
}

#[tauri::command]
pub async fn inversion_borrar_operacion(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::inversiones::borrar_operacion(db, id)
    })
    .await
}

#[tauri::command]
pub async fn inversion_fijar_precio(
    estado: tauri::State<'_, Estado>,
    id: i64,
    precio: String,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        let conn = db.conexion()?;
        crate::inversiones::fijar_precio(&conn, id, &precio)
    })
    .await
}

/// Cota: 5000 elementos, recortada aquí; muy por encima del uso personal.
#[tauri::command]
pub async fn activos_listar(
    estado: tauri::State<'_, Estado>,
) -> ScResult<Vec<crate::activos::Activo>> {
    en_db(&estado, move |db| {
        let mut v = {
            let conn = db.conexion()?;
            crate::activos::listar(&conn)
        }?;
        v.truncate(5000);
        Ok(v)
    })
    .await
}

#[tauri::command]
pub async fn activo_crear(
    estado: tauri::State<'_, Estado>,
    activo: crate::activos::NuevoActivo,
) -> ScResult<i64> {
    en_db(&estado, move |db| crate::activos::crear(db, &activo)).await
}

#[tauri::command]
pub async fn activo_editar(
    estado: tauri::State<'_, Estado>,
    id: i64,
    activo: crate::activos::NuevoActivo,
) -> ScResult<()> {
    en_db(&estado, move |db| crate::activos::editar(db, id, &activo)).await
}

#[tauri::command]
pub async fn activo_borrar(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| crate::activos::borrar(db, id)).await
}

#[tauri::command]
pub async fn activo_registrar(
    estado: tauri::State<'_, Estado>,
    activo: i64,
    tipo: String,
    monto: i64,
    fecha: String,
    nota: Option<String>,
) -> ScResult<i64> {
    en_db(&estado, move |db| {
        crate::activos::registrar(db, activo, &tipo, monto, &fecha, nota)
    })
    .await
}

#[tauri::command]
pub async fn activo_borrar_registro(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| crate::activos::borrar_registro(db, id)).await
}

/// Cota: 5000 elementos, recortada aquí; muy por encima del uso personal.
#[tauri::command]
pub async fn cuaderno_clientes(
    estado: tauri::State<'_, Estado>,
) -> ScResult<Vec<crate::cuaderno::Cliente>> {
    en_db(&estado, move |db| {
        let mut v = {
            let conn = db.conexion()?;
            crate::cuaderno::clientes(&conn)
        }?;
        v.truncate(5000);
        Ok(v)
    })
    .await
}

/// Cota: 5000 elementos, recortada aquí; muy por encima del uso personal.
#[tauri::command]
pub async fn cuaderno_acuerdos(
    estado: tauri::State<'_, Estado>,
    cliente: Option<i64>,
) -> ScResult<Vec<crate::cuaderno::Acuerdo>> {
    en_db(&estado, move |db| {
        let mut v = {
            let conn = db.conexion()?;
            crate::cuaderno::acuerdos(&conn, cliente)
        }?;
        v.truncate(5000);
        Ok(v)
    })
    .await
}

#[tauri::command]
pub async fn cuaderno_cliente_crear(
    estado: tauri::State<'_, Estado>,
    cliente: crate::cuaderno::NuevoCliente,
) -> ScResult<i64> {
    en_db(&estado, move |db| {
        crate::cuaderno::crear_cliente(db, &cliente)
    })
    .await
}

#[tauri::command]
pub async fn cuaderno_cliente_editar(
    estado: tauri::State<'_, Estado>,
    id: i64,
    cliente: crate::cuaderno::NuevoCliente,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::cuaderno::editar_cliente(db, id, &cliente)
    })
    .await
}

#[tauri::command]
pub async fn cuaderno_cliente_archivar(
    estado: tauri::State<'_, Estado>,
    id: i64,
    archivar: bool,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::cuaderno::archivar_cliente(db, id, archivar)
    })
    .await
}

#[tauri::command]
pub async fn cuaderno_acuerdo_crear(
    estado: tauri::State<'_, Estado>,
    acuerdo: crate::cuaderno::NuevoAcuerdo,
) -> ScResult<i64> {
    en_db(&estado, move |db| {
        crate::cuaderno::crear_acuerdo(db, &acuerdo)
    })
    .await
}

#[tauri::command]
pub async fn cuaderno_acuerdo_borrar(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| crate::cuaderno::borrar_acuerdo(db, id)).await
}

#[tauri::command]
pub async fn cuaderno_abonar(
    estado: tauri::State<'_, Estado>,
    acuerdo: i64,
    monto: i64,
    fecha: String,
    nota: Option<String>,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::cuaderno::abonar(db, acuerdo, monto, &fecha, nota).map(|_| ())
    })
    .await
}

#[tauri::command]
pub async fn cuaderno_abono_borrar(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| crate::cuaderno::borrar_abono(db, id)).await
}

#[tauri::command]
pub async fn cuaderno_recibo_texto(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<String> {
    en_db(&estado, move |db| {
        let conn = db.conexion()?;
        crate::recibos::texto(&conn, id)
    })
    .await
}

/// Cota: 5000 elementos, recortada aquí; muy por encima del uso personal.
#[tauri::command]
pub async fn grupos_listar(
    estado: tauri::State<'_, Estado>,
) -> ScResult<Vec<crate::grupos::Grupo>> {
    en_db(&estado, move |db| {
        let mut v = {
            let conn = db.conexion()?;
            crate::grupos::listar(&conn)
        }?;
        v.truncate(5000);
        Ok(v)
    })
    .await
}

#[tauri::command]
pub async fn grupo_crear(
    estado: tauri::State<'_, Estado>,
    grupo: crate::grupos::NuevoGrupo,
) -> ScResult<i64> {
    en_db(&estado, move |db| {
        let conn = db.conexion()?;
        {
            let yo = crate::perfil::exigir(&conn)?.nombre;
            drop(conn);
            crate::grupos::crear(db, &grupo, &yo)
        }
    })
    .await
}

#[tauri::command]
pub async fn grupo_integrante(
    estado: tauri::State<'_, Estado>,
    grupo: i64,
    nombre: String,
) -> ScResult<i64> {
    en_db(&estado, move |db| {
        crate::grupos::agregar_integrante(db, grupo, &nombre)
    })
    .await
}

#[tauri::command]
pub async fn grupo_cerrar(estado: tauri::State<'_, Estado>, id: i64, cerrar: bool) -> ScResult<()> {
    en_db(&estado, move |db| crate::grupos::cerrar(db, id, cerrar)).await
}

#[tauri::command]
pub async fn grupo_borrar(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| crate::grupos::borrar(db, id)).await
}

#[tauri::command]
pub async fn grupo_gastar(
    estado: tauri::State<'_, Estado>,
    gasto: crate::grupos::NuevoGastoGrupal,
) -> ScResult<i64> {
    en_db(&estado, move |db| crate::grupos::gastar(db, &gasto)).await
}

#[tauri::command]
pub async fn grupo_borrar_gasto(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| crate::grupos::borrar_gasto(db, id)).await
}

#[tauri::command]
pub async fn grupo_resumen(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<String> {
    en_db(&estado, move |db| {
        let conn = db.conexion()?;
        {
            let g = crate::grupos::listar(&conn)?
                .into_iter()
                .find(|g| g.id == id)
                .ok_or(ScError::NotFound)?;
            Ok(crate::grupos::resumen(&g))
        }
    })
    .await
}

/// Cota: 5000 elementos, recortada aquí; muy por encima del uso personal.
#[tauri::command]
pub async fn suscripciones_listar(
    estado: tauri::State<'_, Estado>,
) -> ScResult<Vec<crate::suscripciones::Suscripcion>> {
    en_db(&estado, move |db| {
        let mut v = {
            let conn = db.conexion()?;
            crate::suscripciones::listar(&conn)
        }?;
        v.truncate(5000);
        Ok(v)
    })
    .await
}

/// Cota: 5000 elementos, recortada aquí; muy por encima del uso personal.
#[tauri::command]
pub async fn suscripciones_detectar(
    estado: tauri::State<'_, Estado>,
) -> ScResult<Vec<crate::suscripciones::Candidata>> {
    en_db(&estado, move |db| {
        let mut v = {
            let conn = db.conexion()?;
            crate::suscripciones::detectar(&conn)
        }?;
        v.truncate(5000);
        Ok(v)
    })
    .await
}

#[tauri::command]
pub async fn suscripcion_crear(
    estado: tauri::State<'_, Estado>,
    suscripcion: crate::suscripciones::NuevaSuscripcion,
) -> ScResult<i64> {
    en_db(&estado, move |db| {
        crate::suscripciones::crear(db, &suscripcion)
    })
    .await
}

#[tauri::command]
pub async fn suscripcion_editar(
    estado: tauri::State<'_, Estado>,
    id: i64,
    suscripcion: crate::suscripciones::NuevaSuscripcion,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::suscripciones::editar(db, id, &suscripcion)
    })
    .await
}

#[tauri::command]
pub async fn suscripcion_cancelar(
    estado: tauri::State<'_, Estado>,
    id: i64,
    cancelar: bool,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::suscripciones::cancelar(db, id, cancelar)
    })
    .await
}

#[tauri::command]
pub async fn suscripcion_borrar(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| crate::suscripciones::borrar(db, id)).await
}

#[tauri::command]
pub async fn suscripcion_cobrar(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::suscripciones::cobrar(db, id).map(|_| ())
    })
    .await
}

/// Cota: 300 productos, en la consulta.
#[tauri::command]
pub async fn mercado_buscar(
    estado: tauri::State<'_, Estado>,
    texto: Option<String>,
) -> ScResult<Vec<crate::mercado::Producto>> {
    en_db(&estado, move |db| {
        let conn = db.conexion()?;
        crate::mercado::buscar(&conn, texto.as_deref())
    })
    .await
}

#[tauri::command]
pub async fn mercado_registrar(
    estado: tauri::State<'_, Estado>,
    precio: crate::mercado::NuevoPrecio,
) -> ScResult<i64> {
    en_db(&estado, move |db| {
        let id = crate::mercado::registrar(db, &precio)?;
        crate::puente_precios::tras_cambio(db);
        Ok(id)
    })
    .await
}

#[tauri::command]
pub async fn mercado_borrar_precio(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::mercado::borrar_precio(db, id)?;
        crate::puente_precios::tras_cambio(db);
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn puente_precios_estado(
    estado: tauri::State<'_, Estado>,
) -> ScResult<crate::puente_precios::EstadoPuente> {
    en_db(&estado, move |db| {
        let actual = crate::puente_precios::sincronizar(db)?;
        Ok(actual)
    })
    .await
}

#[tauri::command]
pub async fn puente_precios_fijar(
    estado: tauri::State<'_, Estado>,
    activo: bool,
) -> ScResult<crate::puente_precios::EstadoPuente> {
    en_db(&estado, move |db| crate::puente_precios::fijar(db, activo)).await
}

#[tauri::command]
pub async fn mercado_borrar_producto(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::mercado::borrar_producto(db, id)?;
        crate::puente_precios::tras_cambio(db);
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn lab_amortizar(
    estado: tauri::State<'_, Estado>,
    capital: i64,
    ea_bp: u32,
    plazo: u16,
    extra_mensual: i64,
) -> ScResult<crate::laboratorio::Amortizacion> {
    en_db(&estado, move |_db| {
        Ok(crate::laboratorio::amortizar(
            capital,
            ea_bp,
            plazo,
            extra_mensual,
        ))
    })
    .await
}

#[tauri::command]
pub async fn lab_interes_compuesto(
    estado: tauri::State<'_, Estado>,
    inicial: i64,
    aporte_mensual: i64,
    ea_bp: u32,
    anos: u16,
) -> ScResult<crate::laboratorio::Crecimiento> {
    en_db(&estado, move |_db| {
        Ok(crate::laboratorio::interes_compuesto(
            inicial,
            aporte_mensual,
            ea_bp,
            anos.min(80),
        ))
    })
    .await
}

#[tauri::command]
pub async fn lab_abono_capital(
    estado: tauri::State<'_, Estado>,
    saldo: i64,
    ea_bp: u32,
    meses: u16,
    abono: i64,
) -> ScResult<crate::laboratorio::ImpactoAbonoCapital> {
    en_db(&estado, move |_db| {
        Ok(crate::laboratorio::abono_a_capital(
            saldo, ea_bp, meses, abono,
        ))
    })
    .await
}

#[tauri::command]
pub async fn lab_cdt(
    estado: tauri::State<'_, Estado>,
    capital: i64,
    ea_bp: u32,
    dias: u16,
) -> ScResult<i64> {
    en_db(&estado, move |_db| {
        Ok(crate::productos::rendimiento_cdt(capital, ea_bp, dias))
    })
    .await
}

/// Cota: 5000 elementos, recortada aquí; muy por encima del uso personal.
#[tauri::command]
pub async fn tasas_listar(
    estado: tauri::State<'_, Estado>,
) -> ScResult<Vec<crate::laboratorio::Tasa>> {
    en_db(&estado, move |db| {
        let mut v = {
            let conn = db.conexion()?;
            crate::laboratorio::tasas(&conn)
        }?;
        v.truncate(5000);
        Ok(v)
    })
    .await
}

#[tauri::command]
pub async fn tasa_fijar(
    estado: tauri::State<'_, Estado>,
    moneda: String,
    base: String,
    tasa: f64,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        let conn = db.conexion()?;
        crate::laboratorio::fijar_tasa(&conn, &moneda, &base, tasa, "manual")
    })
    .await
}

#[tauri::command]
pub async fn convertir(
    estado: tauri::State<'_, Estado>,
    monto: i64,
    de: String,
    a: String,
) -> ScResult<Option<i64>> {
    en_db(&estado, move |db| {
        let conn = db.conexion()?;
        crate::laboratorio::convertir(&conn, monto, &de, &a)
    })
    .await
}

#[tauri::command]
pub async fn futuro_partida(
    estado: tauri::State<'_, Estado>,
) -> ScResult<crate::futuro::PartidaFuturo> {
    en_db(&estado, move |db| {
        let conn = db.conexion()?;
        crate::futuro::partida(&conn)
    })
    .await
}

/// Cota: 5000 elementos, recortada aquí; muy por encima del uso personal.
#[tauri::command]
pub async fn futuro_decisiones(
    estado: tauri::State<'_, Estado>,
) -> ScResult<Vec<crate::futuro::DecisionFutura>> {
    en_db(&estado, move |db| {
        let mut v = {
            let conn = db.conexion()?;
            crate::futuro::decisiones(&conn)
        }?;
        v.truncate(5000);
        Ok(v)
    })
    .await
}

#[tauri::command]
pub async fn futuro_guardar_decision(
    estado: tauri::State<'_, Estado>,
    decision: crate::futuro::DecisionFutura,
) -> ScResult<i64> {
    en_db(&estado, move |db| {
        crate::futuro::guardar_decision(db, &decision)
    })
    .await
}

#[tauri::command]
pub async fn futuro_borrar_decision(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| crate::futuro::borrar_decision(db, id)).await
}

#[tauri::command]
pub async fn futuro_guardar_supuestos(
    estado: tauri::State<'_, Estado>,
    supuestos: crate::futuro::SupuestosFuturo,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::futuro::guardar_supuestos(db, &supuestos)
    })
    .await
}

#[tauri::command]
pub async fn rio(estado: tauri::State<'_, Estado>, ano: i32) -> ScResult<crate::rio::Rio> {
    en_db(&estado, move |db| {
        let conn = db.conexion()?;
        crate::rio::rio(&conn, ano)
    })
    .await
}

/// Cota: 5000 elementos, recortada aquí; muy por encima del uso personal.
#[tauri::command]
pub async fn rio_rama(
    estado: tauri::State<'_, Estado>,
    clave: String,
    desde: String,
    hasta: String,
) -> ScResult<Vec<crate::rio::LugarDeRama>> {
    en_db(&estado, move |db| {
        let mut v = {
            let conn = db.conexion()?;
            crate::rio::rama(&conn, &clave, &desde, &hasta)
        }?;
        v.truncate(5000);
        Ok(v)
    })
    .await
}

#[tauri::command]
pub async fn cierre_ver(
    estado: tauri::State<'_, Estado>,
    mes: Option<String>,
) -> ScResult<crate::cierre::Cierre> {
    en_db(&estado, move |db| {
        let conn = db.conexion()?;
        crate::cierre::cierre(&conn, mes.as_deref())
    })
    .await
}

#[tauri::command]
pub async fn cierre_marcar_paso(
    estado: tauri::State<'_, Estado>,
    mes: String,
    paso: String,
    hecho: bool,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::cierre::marcar_paso(db, &mes, &paso, hecho)
    })
    .await
}

#[tauri::command]
pub async fn cierre_cerrar(
    estado: tauri::State<'_, Estado>,
    mes: String,
    cerrado: bool,
) -> ScResult<()> {
    en_db(&estado, move |db| crate::cierre::cerrar(db, &mes, cerrado)).await
}

#[tauri::command]
pub async fn hallazgo_marcar_revisado(
    estado: tauri::State<'_, Estado>,
    huella: String,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::cierre::marcar_revisado(db, &huella)
    })
    .await
}

#[tauri::command]
pub async fn mostrador_negocio(
    estado: tauri::State<'_, Estado>,
) -> ScResult<Option<crate::mostrador::Negocio>> {
    en_db(&estado, move |db| {
        let conn = db.conexion()?;
        crate::mostrador::negocio(&conn)
    })
    .await
}

#[tauri::command]
pub async fn mostrador_guardar_negocio(
    estado: tauri::State<'_, Estado>,
    negocio: crate::mostrador::Negocio,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::mostrador::guardar_negocio(db, &negocio)
    })
    .await
}

/// Cota: 5000 elementos, recortada aquí; muy por encima del uso personal.
#[tauri::command]
pub async fn mostrador_articulos(
    estado: tauri::State<'_, Estado>,
) -> ScResult<Vec<crate::mostrador::Articulo>> {
    en_db(&estado, move |db| {
        let mut v = {
            let conn = db.conexion()?;
            crate::mostrador::articulos(&conn)
        }?;
        v.truncate(5000);
        Ok(v)
    })
    .await
}

#[tauri::command]
pub async fn mostrador_crear_articulo(
    estado: tauri::State<'_, Estado>,
    articulo: crate::mostrador::NuevoArticulo,
) -> ScResult<i64> {
    en_db(&estado, move |db| {
        crate::mostrador::crear_articulo(db, &articulo)
    })
    .await
}

#[tauri::command]
pub async fn mostrador_editar_articulo(
    estado: tauri::State<'_, Estado>,
    id: i64,
    articulo: crate::mostrador::NuevoArticulo,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::mostrador::editar_articulo(db, id, &articulo)
    })
    .await
}

#[tauri::command]
pub async fn mostrador_archivar_articulo(
    estado: tauri::State<'_, Estado>,
    id: i64,
    archivar: bool,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::mostrador::archivar_articulo(db, id, archivar)
    })
    .await
}

#[tauri::command]
pub async fn mostrador_registrar_entrada(
    estado: tauri::State<'_, Estado>,
    articulo: i64,
    cantidad: i64,
    costo: Option<i64>,
    nota: Option<String>,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::mostrador::registrar_entrada(db, articulo, cantidad, costo, nota)
    })
    .await
}

#[tauri::command]
pub async fn mostrador_registrar_venta(
    estado: tauri::State<'_, Estado>,
    venta: crate::mostrador::NuevaVenta,
) -> ScResult<i64> {
    en_db(&estado, move |db| {
        crate::mostrador::registrar_venta(db, &venta)
    })
    .await
}

#[tauri::command]
pub async fn mostrador_marcar_anulada(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| crate::mostrador::marcar_anulada(db, id)).await
}

/// Cota: 5000 elementos, recortada aquí; muy por encima del uso personal.
#[tauri::command]
pub async fn mostrador_ventas(
    estado: tauri::State<'_, Estado>,
    desde: String,
    hasta: String,
) -> ScResult<Vec<crate::mostrador::Venta>> {
    en_db(&estado, move |db| {
        let mut v = {
            let conn = db.conexion()?;
            crate::mostrador::ventas(&conn, &desde, &hasta)
        }?;
        v.truncate(5000);
        Ok(v)
    })
    .await
}

#[tauri::command]
pub async fn mostrador_resumen(
    estado: tauri::State<'_, Estado>,
    desde: String,
    hasta: String,
) -> ScResult<crate::mostrador::ResumenDeVentas> {
    en_db(&estado, move |db| {
        let conn = db.conexion()?;
        crate::mostrador::resumen(&conn, &desde, &hasta)
    })
    .await
}

#[tauri::command]
pub async fn mostrador_caja(
    estado: tauri::State<'_, Estado>,
    dia: String,
) -> ScResult<crate::mostrador::Caja> {
    en_db(&estado, move |db| {
        let conn = db.conexion()?;
        crate::mostrador::caja(&conn, &dia)
    })
    .await
}

#[tauri::command]
pub async fn mostrador_cerrar_caja(
    estado: tauri::State<'_, Estado>,
    dia: String,
    base: i64,
    contado: i64,
    nota: Option<String>,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::mostrador::cerrar_caja(db, &dia, base, contado, nota)
    })
    .await
}

#[tauri::command]
pub async fn panel(estado: tauri::State<'_, Estado>) -> ScResult<crate::panel::Panel> {
    en_db(&estado, move |db| {
        let conn = db.conexion()?;
        crate::panel::panel(&conn)
    })
    .await
}

#[tauri::command]
pub async fn panel_wrapped(
    estado: tauri::State<'_, Estado>,
    ano: i32,
) -> ScResult<crate::panel::Wrapped> {
    en_db(&estado, move |db| {
        let conn = db.conexion()?;
        crate::panel::wrapped(&conn, ano)
    })
    .await
}

/// Cota: 5000 elementos, recortada aquí; muy por encima del uso personal.
#[tauri::command]
pub async fn panel_por_categoria(
    estado: tauri::State<'_, Estado>,
    desde: String,
    hasta: String,
) -> ScResult<Vec<crate::panel::PorCategoria>> {
    en_db(&estado, move |db| {
        let mut v = {
            let conn = db.conexion()?;
            {
                let m = crate::perfil::moneda(&conn)?;
                crate::panel::por_categoria(&conn, &m, &desde, &hasta)
            }
        }?;
        v.truncate(5000);
        Ok(v)
    })
    .await
}

/// Cota: 5000 elementos, recortada aquí; muy por encima del uso personal.
#[tauri::command]
pub async fn panel_inflacion(estado: tauri::State<'_, Estado>) -> ScResult<Vec<(String, i32)>> {
    en_db(&estado, move |db| {
        let mut v = {
            let conn = db.conexion()?;
            crate::panel::inflacion_por_categoria(&conn)
        }?;
        v.truncate(5000);
        Ok(v)
    })
    .await
}

/// Cota: 5000 elementos, recortada aquí; muy por encima del uso personal.
#[tauri::command]
pub async fn agenda_proximos(
    estado: tauri::State<'_, Estado>,
    dias: i64,
) -> ScResult<Vec<crate::agenda::Vencimiento>> {
    en_db(&estado, move |db| {
        let mut v = {
            let conn = db.conexion()?;
            crate::agenda::proximos(&conn, crate::fechas::hoy(), dias.clamp(1, 366))
        }?;
        v.truncate(5000);
        Ok(v)
    })
    .await
}
