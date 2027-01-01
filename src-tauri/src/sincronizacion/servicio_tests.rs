use super::*;
use crate::db::BaseDeDatos;
use crate::sincronizacion::contrato::{Entidad, CONTRATO};
fn base_con_perfil() -> crate::db::BaseDeDatos {
    crate::perfil::pruebas::base_con_perfil()
}

fn id(c: char) -> Identificador {
    Identificador::try_from(c.to_string().repeat(32)).unwrap()
}

fn contar(db: &BaseDeDatos, sql: &str) -> i64 {
    db.conexion()
        .unwrap()
        .query_row(sql, [], |f| f.get(0))
        .unwrap()
}

/// Lo que un teléfono enviaría: sus cambios pendientes con la base compartida.
fn pendientes(telefono: &BaseDeDatos, nodo: &Identificador) -> Option<Lote> {
    let (cambios, _, _) = pagina(
        &mut telefono.conexion().unwrap(),
        &id('f'),
        0,
        MAX_CAMBIOS,
        CONTRATO,
        false,
    )
    .unwrap();
    let cambios: Vec<Cambio> = cambios
        .into_iter()
        .filter(|c| {
            let conn = telefono.conexion().unwrap();
            let (rev, compartida): (i64, i64) = conn
                .query_row(
                    "SELECT coalesce(r.revision, 1), i.compartida FROM sc_sync_identidades i
                     LEFT JOIN sc_sync_revisiones r USING (registro) WHERE i.registro = ?1",
                    [c.registro.exponer()],
                    |f| Ok((f.get(0)?, f.get(1)?)),
                )
                .unwrap();
            rev > compartida
        })
        .collect();
    (!cambios.is_empty()).then(|| Lote {
        version: 1,
        nodo: nodo.clone(),
        lote: Identificador::generar().unwrap(),
        cambios,
    })
}

/// Un ciclo completo: el teléfono envía, el escritorio responde y el teléfono aplica.
fn sincronizar(
    telefono: &BaseDeDatos,
    pc: &BaseDeDatos,
    nodo: &Identificador,
    cursor: u64,
) -> Respuesta {
    let lote = pendientes(telefono, nodo);
    let enviados: Vec<Cambio> = lote.as_ref().map(|l| l.cambios.clone()).unwrap_or_default();
    let r = atender(
        &mut pc.conexion().unwrap(),
        nodo,
        Peticion {
            version: 1,
            epoca: None,
            cursor,
            lote,
            contrato: CONTRATO,
            eco: false,
        },
    )
    .unwrap();
    let mut conn = telefono.conexion().unwrap();
    let tx = crate::db::transaccion_de_escritura(&mut conn).unwrap();
    for (res, c) in r.resultados.iter().zip(&enviados) {
        if res.estado == Estado::Aplicado {
            tx.execute(
                "UPDATE sc_sync_identidades SET compartida = ?1 WHERE registro = ?2",
                rusqlite::params![res.revision as i64, c.registro.exponer()],
            )
            .unwrap();
            tx.execute(
                "UPDATE sc_sync_revisiones SET revision = ?1 WHERE registro = ?2",
                rusqlite::params![res.revision as i64, c.registro.exponer()],
            )
            .unwrap();
        }
    }
    for c in &r.cambios {
        // Como el teléfono: una base anterior a la ya compartida es una versión vieja.
        let compartida: Option<i64> = tx
            .query_row(
                "SELECT compartida FROM sc_sync_identidades WHERE registro = ?1",
                [c.registro.exponer()],
                |f| f.get(0),
            )
            .optional()
            .unwrap();
        if compartida.is_some_and(|v| (c.base as i64) < v) {
            continue;
        }
        dominio::escribir(&tx, id('e').exponer(), c, c.base + 1).unwrap();
        tx.execute(
            "INSERT INTO sc_sync_revisiones (entidad, registro, revision) VALUES (?1, ?2, ?3)
             ON CONFLICT DO UPDATE SET revision = excluded.revision",
            rusqlite::params![
                entidad_texto(c.entidad).unwrap(),
                c.registro.exponer(),
                (c.base + 1) as i64
            ],
        )
        .unwrap();
    }
    tx.commit().unwrap();
    r
}

fn semilla(db: &BaseDeDatos) -> i64 {
    db.conexion()
        .unwrap()
        .query_row(
            "SELECT id FROM categories WHERE system_key = 'subscriptions'",
            [],
            |f| f.get(0),
        )
        .unwrap()
}

#[test]
fn los_registros_del_telefono_llegan_una_vez_y_vuelven_sin_eco() {
    let (tel, pc, nodo) = (base_con_perfil(), base_con_perfil(), id('a'));
    crate::perfil::pruebas::gastar(&tel, 500);
    crate::perfil::pruebas::suscribir(&tel, semilla(&tel));
    crate::perfil::pruebas::prestar(&tel);
    let r = sincronizar(&tel, &pc, &nodo, 0);
    assert!(
        r.resultados.iter().all(|x| x.estado == Estado::Aplicado),
        "{:?}",
        r.resultados.iter().map(|x| x.estado).collect::<Vec<_>>()
    );
    assert_eq!(
        contar(&pc, "SELECT sum(amount_minor) FROM transactions"),
        500
    );
    assert_eq!(contar(&pc, "SELECT count(*) FROM subscriptions"), 1);
    assert_eq!(contar(&pc, "SELECT count(*) FROM notebook_payments"), 1);
    // El perfil y las categorías eran equivalentes y sin compartir: se vinculan, no se duplican.
    assert_eq!(contar(&pc, "SELECT count(*) FROM user_profiles"), 1);
    // La categoría de fábrica viajó como dependencia y se reconoció en la propia.
    assert_eq!(
        contar(&pc, "SELECT count(*) FROM categories"),
        contar(&tel, "SELECT count(*) FROM categories")
    );
    // Lo aplicado desde el teléfono no se le devuelve.
    assert!(r.cambios.iter().all(|c| c.entidad != Entidad::Movimiento));
    let r2 = sincronizar(&tel, &pc, &nodo, r.cursor);
    assert!(
        r2.resultados.is_empty(),
        "{:?} {:?}",
        r.cambios.iter().map(|c| c.entidad).collect::<Vec<_>>(),
        r2.resultados.iter().map(|x| x.estado).collect::<Vec<_>>()
    );
    assert_eq!(
        contar(&pc, "SELECT sum(amount_minor) FROM transactions"),
        500
    );
}

#[test]
fn un_reintento_no_duplica_y_una_baja_se_propaga() {
    let (tel, pc, nodo) = (base_con_perfil(), base_con_perfil(), id('a'));
    crate::perfil::pruebas::gastar(&tel, 300);
    let lote = pendientes(&tel, &nodo).unwrap();
    for _ in 0..2 {
        atender(
            &mut pc.conexion().unwrap(),
            &nodo,
            Peticion {
                version: 1,
                epoca: None,
                cursor: 0,
                lote: Some(lote.clone()),
                contrato: CONTRATO,
                eco: false,
            },
        )
        .unwrap();
    }
    assert_eq!(contar(&pc, "SELECT count(*) FROM transactions"), 1);
    sincronizar(&tel, &pc, &nodo, 0);
    tel.conexion()
        .unwrap()
        .execute("DELETE FROM transactions", [])
        .unwrap();
    sincronizar(&tel, &pc, &nodo, 0);
    assert_eq!(contar(&pc, "SELECT count(*) FROM transactions"), 0);
}

#[test]
fn una_edicion_concurrente_queda_para_revisar_y_se_resuelve_sin_perder_nada() {
    let (tel, pc, nodo) = (base_con_perfil(), base_con_perfil(), id('a'));
    crate::perfil::pruebas::gastar(&tel, 300);
    let r = sincronizar(&tel, &pc, &nodo, 0);
    tel.conexion()
        .unwrap()
        .execute("UPDATE transactions SET amount_minor = 400", [])
        .unwrap();
    pc.conexion()
        .unwrap()
        .execute("UPDATE transactions SET amount_minor = 450", [])
        .unwrap();
    let r2 = sincronizar(&tel, &pc, &nodo, r.cursor);
    let estados: Vec<Estado> = r2.resultados.iter().map(|x| x.estado).collect();
    assert!(estados.contains(&Estado::Conflicto));
    assert_eq!(contar(&pc, "SELECT amount_minor FROM transactions"), 450);
    let lista = conflictos(&mut pc.conexion().unwrap(), 10).unwrap();
    assert_eq!(lista.len(), 1);
    assert_eq!(lista[0].campos.len(), 1);
    assert_eq!(lista[0].campos[0].telefono.as_deref(), Some("400"));
    assert_eq!(
        estado(&mut pc.conexion().unwrap())
            .unwrap()
            .pendientes_de_revisar,
        1
    );
    resolver(
        &mut pc.conexion().unwrap(),
        &lista[0].nodo,
        &lista[0].operacion,
        true,
    )
    .unwrap();
    assert_eq!(contar(&pc, "SELECT amount_minor FROM transactions"), 400);
    assert!(conflictos(&mut pc.conexion().unwrap(), 10)
        .unwrap()
        .is_empty());
    // La decisión vuelve al teléfono como versión nueva.
    let r3 = sincronizar(&tel, &pc, &nodo, r2.cursor);
    assert!(r3.cambios.iter().any(|c| c.entidad == Entidad::Movimiento));
}

#[test]
fn una_union_inicial_con_datos_distintos_no_sustituye_en_silencio() {
    let (tel, pc, nodo) = (base_con_perfil(), base_con_perfil(), id('a'));
    tel.conexion()
        .unwrap()
        .execute("UPDATE user_profiles SET name = 'Sam'", [])
        .unwrap();
    let r = sincronizar(&tel, &pc, &nodo, 0);
    assert!(r.resultados.iter().any(|x| x.estado == Estado::Conflicto));
    assert_eq!(contar(&pc, "SELECT count(*) FROM user_profiles"), 1);
    let nombre: String = pc
        .conexion()
        .unwrap()
        .query_row("SELECT name FROM user_profiles", [], |f| f.get(0))
        .unwrap();
    assert_eq!(nombre, "Alex");
}

/// Dos gastos anotados a mano no llevan huella: no por eso son el mismo gasto.
#[test]
fn en_la_primera_union_dos_movimientos_a_mano_de_la_misma_cuenta_se_conservan() {
    let (tel, pc, nodo) = (base_con_perfil(), base_con_perfil(), id('a'));
    for (db, monto) in [(&tel, 12_000), (&pc, 45_000)] {
        db.conexion()
            .unwrap()
            .execute_batch(&format!(
                "INSERT INTO accounts (name, kind, currency) VALUES ('Billetera', 'cash', 'COP');
                 INSERT INTO transactions (account_id, kind, amount_minor, currency, occurred_on)
                 SELECT id, 'expense', {monto}, 'COP', '2026-12-01' FROM accounts
                 WHERE name = 'Billetera';"
            ))
            .unwrap();
    }
    sincronizar(&tel, &pc, &nodo, 0);
    for db in [&tel, &pc] {
        assert_eq!(contar(db, "SELECT count(*) FROM transactions"), 2);
        assert_eq!(
            contar(db, "SELECT sum(amount_minor) FROM transactions"),
            57_000
        );
        assert_eq!(
            contar(db, "SELECT count(*) FROM accounts WHERE name = 'Billetera'"),
            1
        );
    }
}

#[test]
fn los_datos_del_par_se_validan_contra_el_contrato() {
    let (pc, nodo) = (base_con_perfil(), id('a'));
    let mut datos = serde_json::Map::new();
    datos.insert("date_key".into(), "2026-11-20".into());
    datos.insert("logged_at".into(), "2026-11-20T10:00:00".into());
    datos.insert("amount_minor".into(), serde_json::json!("DROP TABLE"));
    let cambio = Cambio {
        id: id('1'),
        registro: id('2'),
        entidad: Entidad::Movimiento,
        base: 0,
        operacion: Operacion::Guardar,
        datos: Some(datos.clone()),
    };
    let mut otro = cambio.clone();
    otro.id = id('3');
    otro.registro = id('4');
    let mut d = datos;
    d.insert("amount_minor".into(), serde_json::json!(250));
    d.insert("id".into(), serde_json::json!(1));
    otro.datos = Some(d);
    let r = atender(
        &mut pc.conexion().unwrap(),
        &nodo,
        Peticion {
            version: 1,
            epoca: None,
            cursor: 0,
            lote: Some(Lote {
                version: 1,
                nodo: nodo.clone(),
                lote: id('5'),
                cambios: vec![cambio, otro],
            }),
            contrato: CONTRATO,
            eco: false,
        },
    )
    .unwrap();
    assert!(r.resultados.iter().all(|x| x.estado == Estado::Rechazado));
    assert_eq!(contar(&pc, "SELECT count(*) FROM transactions"), 0);
}

#[test]
fn una_restauracion_cambia_la_epoca_y_obliga_a_releer() {
    let (pc, nodo) = (base_con_perfil(), id('a'));
    let r = atender(
        &mut pc.conexion().unwrap(),
        &nodo,
        Peticion {
            version: 1,
            epoca: None,
            cursor: 0,
            lote: None,
            contrato: CONTRATO,
            eco: false,
        },
    )
    .unwrap();
    assert!(!r.reiniciar);
    pc.conexion()
        .unwrap()
        .execute(
            "UPDATE sc_sync_contexto SET epoca = lower(hex(randomblob(16)))",
            [],
        )
        .unwrap();
    let r2 = atender(
        &mut pc.conexion().unwrap(),
        &nodo,
        Peticion {
            version: 1,
            epoca: Some(r.epoca),
            cursor: r.cursor,
            lote: None,
            contrato: CONTRATO,
            eco: false,
        },
    )
    .unwrap();
    assert!(r2.reiniciar);
    assert!(!r2.cambios.is_empty());
}

#[test]
fn borrar_en_el_escritorio_mientras_el_telefono_edita_queda_para_revisar() {
    let (tel, pc, nodo) = (base_con_perfil(), base_con_perfil(), id('a'));
    crate::perfil::pruebas::gastar(&tel, 300);
    let r = sincronizar(&tel, &pc, &nodo, 0);
    pc.conexion()
        .unwrap()
        .execute("DELETE FROM transactions", [])
        .unwrap();
    tel.conexion()
        .unwrap()
        .execute("UPDATE transactions SET amount_minor = 350", [])
        .unwrap();
    let r2 = sincronizar(&tel, &pc, &nodo, r.cursor);
    assert!(r2.resultados.iter().any(|x| x.estado == Estado::Conflicto));
    let lista = conflictos(&mut pc.conexion().unwrap(), 10).unwrap();
    assert!(lista[0].borrado_aqui && !lista[0].borrado_en_telefono);
    // Conservar la del teléfono revive el registro con su contenido.
    resolver(
        &mut pc.conexion().unwrap(),
        &lista[0].nodo,
        &lista[0].operacion,
        true,
    )
    .unwrap();
    assert_eq!(contar(&pc, "SELECT amount_minor FROM transactions"), 350);
}

#[test]
fn un_par_no_puede_escribir_en_nombre_de_otro_nodo() {
    let (tel, pc) = (base_con_perfil(), base_con_perfil());
    crate::perfil::pruebas::gastar(&tel, 300);
    let lote = pendientes(&tel, &id('a')).unwrap();
    assert!(atender(
        &mut pc.conexion().unwrap(),
        &id('b'),
        Peticion {
            version: 1,
            epoca: None,
            cursor: 0,
            lote: Some(lote),
            contrato: CONTRATO,
            eco: false,
        },
    )
    .is_err());
    assert_eq!(contar(&pc, "SELECT count(*) FROM transactions"), 0);
}

#[test]
fn cada_edicion_del_escritorio_llega_al_telefono_aunque_siga_a_un_conflicto_resuelto() {
    let (tel, pc, nodo) = (base_con_perfil(), base_con_perfil(), id('a'));
    let nombre = |db: &BaseDeDatos| -> String {
        db.conexion()
            .unwrap()
            .query_row("SELECT name FROM user_profiles", [], |f| f.get(0))
            .unwrap()
    };
    let editar = |db: &BaseDeDatos, n: &str| {
        db.conexion()
            .unwrap()
            .execute("UPDATE user_profiles SET name = ?1", [n])
            .unwrap();
    };
    let r = sincronizar(&tel, &pc, &nodo, 0);
    let r = sincronizar(&tel, &pc, &nodo, r.cursor);
    // Dos ediciones seguidas del escritorio, cada una sincronizada.
    editar(&pc, "Uno");
    let r = sincronizar(&tel, &pc, &nodo, r.cursor);
    editar(&pc, "Dos");
    let r = sincronizar(&tel, &pc, &nodo, r.cursor);
    assert_eq!(nombre(&tel), "Dos");
    // Conflicto resuelto con la versión del teléfono y, después, otra edición del escritorio.
    editar(&tel, "Tel");
    editar(&pc, "Pc");
    let r = sincronizar(&tel, &pc, &nodo, r.cursor);
    let lista = conflictos(&mut pc.conexion().unwrap(), 10).unwrap();
    assert_eq!(lista.len(), 1);
    resolver(
        &mut pc.conexion().unwrap(),
        &lista[0].nodo,
        &lista[0].operacion,
        true,
    )
    .unwrap();
    let r = sincronizar(&tel, &pc, &nodo, r.cursor);
    assert_eq!(nombre(&pc), "Tel");
    editar(&pc, "Final");
    sincronizar(&tel, &pc, &nodo, r.cursor);
    assert_eq!(nombre(&tel), "Final");
}

#[test]
fn el_telefono_puede_quedarse_con_la_version_del_escritorio_y_el_conflicto_se_cierra_en_ambos() {
    let (tel, pc, nodo) = (base_con_perfil(), base_con_perfil(), id('a'));
    crate::perfil::pruebas::gastar(&tel, 300);
    let r = sincronizar(&tel, &pc, &nodo, 0);
    tel.conexion()
        .unwrap()
        .execute("UPDATE transactions SET amount_minor = 400", [])
        .unwrap();
    pc.conexion()
        .unwrap()
        .execute("UPDATE transactions SET amount_minor = 450", [])
        .unwrap();
    let lote = pendientes(&tel, &nodo).unwrap();
    let registro = lote
        .cambios
        .iter()
        .find(|c| c.entidad == Entidad::Movimiento)
        .unwrap()
        .registro
        .clone();
    let r2 = sincronizar(&tel, &pc, &nodo, r.cursor);
    assert_eq!(
        conflictos(&mut pc.conexion().unwrap(), 10).unwrap().len(),
        1
    );
    // Otro teléfono no puede cerrar un conflicto ajeno.
    let ajeno = aceptar_version_del_escritorio(
        &mut pc.conexion().unwrap(),
        &id('b'),
        Aceptadas {
            version: 1,
            registros: vec![registro.clone()],
        },
    )
    .unwrap();
    assert_eq!(ajeno.cerrados, 0);
    assert_eq!(
        conflictos(&mut pc.conexion().unwrap(), 10).unwrap().len(),
        1
    );
    let hecho = aceptar_version_del_escritorio(
        &mut pc.conexion().unwrap(),
        &nodo,
        Aceptadas {
            version: 1,
            registros: vec![registro.clone()],
        },
    )
    .unwrap();
    assert_eq!(hecho.cerrados, 1);
    assert_eq!(hecho.registros.len(), 1);
    assert!(conflictos(&mut pc.conexion().unwrap(), 10)
        .unwrap()
        .is_empty());
    assert_eq!(
        estado(&mut pc.conexion().unwrap())
            .unwrap()
            .pendientes_de_revisar,
        0
    );
    // Se conserva la versión del escritorio y se republica al teléfono.
    assert_eq!(contar(&pc, "SELECT amount_minor FROM transactions"), 450);
    let r3 = sincronizar(&tel, &pc, &nodo, r2.cursor);
    assert!(r3.cambios.iter().any(|c| c.entidad == Entidad::Movimiento));
    // Repetir el aviso (respuesta perdida) es inocuo.
    let otra = aceptar_version_del_escritorio(
        &mut pc.conexion().unwrap(),
        &nodo,
        Aceptadas {
            version: 1,
            registros: vec![registro],
        },
    )
    .unwrap();
    assert_eq!(otra.cerrados, 0);
}

#[test]
fn un_aviso_de_resolucion_mal_formado_se_rechaza() {
    let pc = base_con_perfil();
    let mut conn = pc.conexion().unwrap();
    let vacio = Aceptadas {
        version: 1,
        registros: vec![],
    };
    assert!(matches!(
        aceptar_version_del_escritorio(&mut conn, &id('a'), vacio),
        Err(ScError::InvalidInput)
    ));
    let repetido = Aceptadas {
        version: 1,
        registros: vec![id('c'), id('c')],
    };
    assert!(matches!(
        aceptar_version_del_escritorio(&mut conn, &id('a'), repetido),
        Err(ScError::InvalidInput)
    ));
    let otra_version = Aceptadas {
        version: 2,
        registros: vec![id('c')],
    };
    assert!(matches!(
        aceptar_version_del_escritorio(&mut conn, &id('a'), otra_version),
        Err(ScError::InvalidInput)
    ));
}

#[test]
fn un_acuerdo_del_cuaderno_viaja_con_su_cliente_y_sus_abonos() {
    let (tel, pc, nodo) = (base_con_perfil(), base_con_perfil(), id('a'));
    crate::perfil::pruebas::prestar(&tel);
    let r = sincronizar(&tel, &pc, &nodo, 0);
    assert!(r.resultados.iter().all(|x| x.estado == Estado::Aplicado));
    assert_eq!(contar(&pc, "SELECT count(*) FROM notebook_clients"), 1);
    assert_eq!(contar(&pc, "SELECT count(*) FROM notebook_deals"), 1);
    assert_eq!(
        contar(&pc, "SELECT sum(amount_minor) FROM notebook_payments"),
        50_000
    );
}

fn con_meta_y_articulo() -> BaseDeDatos {
    let db = base_con_perfil();
    db.conexion()
        .unwrap()
        .execute_batch(
            "INSERT INTO goals (title, target_minor, currency, scene) VALUES ('Viaje', 5000, 'COP', 'travel');
             INSERT INTO shop_products (name, price_minor, currency) VALUES ('Pan', 500, 'COP');",
        )
        .unwrap();
    db
}

fn meta(cambios: &[Cambio]) -> &Cambio {
    cambios.iter().find(|c| c.entidad == Entidad::Meta).unwrap()
}

#[test]
fn a_un_telefono_de_la_1_0_no_le_llega_lo_que_no_conoce() {
    let pc = con_meta_y_articulo();
    let mut conn = pc.conexion().unwrap();
    let (antes, cursor, mas) = pagina(&mut conn, &id('a'), 0, MAX_CAMBIOS, 1, false).unwrap();
    assert!(antes.iter().all(|c| c.entidad != Entidad::Articulo));
    assert!(!meta(&antes).datos.as_ref().unwrap().contains_key("scene"));
    assert!(!mas);
    let (ahora, hasta, _) = pagina(&mut conn, &id('a'), 0, MAX_CAMBIOS, CONTRATO, false).unwrap();
    assert!(ahora.iter().any(|c| c.entidad == Entidad::Articulo));
    assert_eq!(meta(&ahora).datos.as_ref().unwrap()["scene"], "travel");
    assert_eq!(cursor, hasta);
}

#[test]
fn una_edicion_de_un_telefono_de_la_1_0_no_borra_lo_que_no_conoce() {
    let pc = con_meta_y_articulo();
    let nodo = id('a');
    let pedir = |cursor, lote| {
        atender(
            &mut pc.conexion().unwrap(),
            &nodo,
            serde_json::from_value(serde_json::json!({
                "version": 1, "epoca": null, "cursor": cursor, "lote": lote
            }))
            .unwrap(),
        )
        .unwrap()
    };
    let r = pedir(0, serde_json::Value::Null);
    let mut cambio = meta(&r.cambios).clone();
    cambio.id = id('7');
    cambio.base += 1;
    cambio
        .datos
        .as_mut()
        .unwrap()
        .insert("title".into(), "Viaje largo".into());
    let r = pedir(
        r.cursor,
        serde_json::json!({"version": 1, "nodo": nodo, "lote": id('8'), "cambios": [cambio]}),
    );
    assert_eq!(r.resultados[0].estado, Estado::Aplicado);
    assert_eq!(
        contar(
            &pc,
            "SELECT count(*) FROM goals WHERE title = 'Viaje largo' AND scene = 'travel'"
        ),
        1
    );

    // Al actualizarse, vuelve a leer: la meta la escribió él, pero aquí tiene su ilustración.
    let leer = |eco| {
        atender(
            &mut pc.conexion().unwrap(),
            &nodo,
            serde_json::from_value(serde_json::json!({
                "version": 1, "epoca": null, "cursor": 0, "lote": null, "contrato": 2, "eco": eco
            }))
            .unwrap(),
        )
        .unwrap()
    };
    let metas = |r: &Respuesta| {
        r.cambios
            .iter()
            .filter(|c| c.entidad == Entidad::Meta)
            .count()
    };
    assert_eq!(metas(&leer(false)), 0);
    let r = leer(true);
    assert_eq!(meta(&r.cambios).datos.as_ref().unwrap()["scene"], "travel");
    assert!(!r.mas);
}
