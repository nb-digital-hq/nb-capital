//! Recibos de El Cuaderno: el estado de cuenta de un acuerdo en PDF y en texto.
//!
//! El recibo lleva quién presta o vende (el nombre del perfil), el cliente, lo
//! acordado, cada abono con su fecha, lo que queda y las cuotas pendientes. La
//! versión en imagen la dibuja la interfaz con los mismos datos.

use rusqlite::Connection;

use crate::cuaderno::Acuerdo;
use crate::dinero::{formatear, porcentaje};
use crate::error::{ScError, ScResult};
use crate::idioma::t;
use crate::pdf::Documento;

fn buscar(conn: &Connection, id: i64) -> ScResult<Acuerdo> {
    crate::cuaderno::acuerdos(conn, None)?
        .into_iter()
        .find(|a| a.id == id)
        .ok_or(ScError::NotFound)
}

fn tipo(a: &Acuerdo) -> &'static str {
    if a.tipo == "loan" {
        t("Préstamo", "Loan", "Empréstimo")
    } else {
        t("Venta a cuotas", "Sale in installments", "Venda a prazo")
    }
}

/// El PDF del estado de cuenta de un acuerdo.
pub fn pdf(conn: &Connection, id: i64) -> ScResult<Vec<u8>> {
    let a = buscar(conn, id)?;
    let yo = crate::perfil::exigir(conn)?.nombre;
    let m = |x: i64| formatear(x, &a.moneda);
    let mut d = Documento::nuevo();
    d.titulo(t(
        "Recibo y estado de cuenta",
        "Receipt and statement",
        "Recibo e extrato",
    ))
    .subtitulo(&format!("{} · {}", tipo(&a), a.descripcion))
    .fila(t("De", "From", "De"), &yo)
    .fila(t("Para", "To", "Para"), &a.nombre_cliente)
    .fila(
        t("Fecha de inicio", "Start date", "Data de início"),
        &a.inicio,
    )
    .fila(
        t("Valor acordado", "Agreed amount", "Valor acordado"),
        &m(a.total_minor),
    );
    if a.interes_bp > 0 {
        d.fila(
            t("Interés", "Interest", "Juros"),
            &porcentaje(i64::from(a.interes_bp)),
        )
        .fila(
            t("Total a pagar", "Total to pay", "Total a pagar"),
            &m(a.a_cobrar_minor),
        );
    }
    d.fila(t("Pagado", "Paid", "Pago"), &m(a.pagado_minor))
        .fila(
            t("Saldo", "Balance", "Saldo"),
            &m(a.a_cobrar_minor - a.pagado_minor),
        );
    if a.cerrado.is_some() {
        d.aviso(t(
            "Acuerdo saldado. Gracias.",
            "Fully paid. Thank you.",
            "Quitado. Obrigado.",
        ));
    }
    if !a.abonos.is_empty() {
        d.seccion(t("Abonos", "Payments", "Pagamentos"));
        for x in &a.abonos {
            let etiqueta = match &x.nota {
                Some(n) if !n.is_empty() => format!("{} · {n}", x.fecha),
                _ => x.fecha.clone(),
            };
            d.fila(&etiqueta, &m(x.monto_minor));
        }
    }
    let pendientes: Vec<_> = a
        .calendario
        .iter()
        .filter(|c| c.pagado_minor < c.monto_minor)
        .collect();
    if !pendientes.is_empty() {
        d.seccion(t(
            "Cuotas pendientes",
            "Pending installments",
            "Parcelas pendentes",
        ));
        for c in pendientes {
            d.fila(
                &format!(
                    "{} {} · {}",
                    t("Cuota", "Installment", "Parcela"),
                    c.numero,
                    c.fecha
                ),
                &m(c.monto_minor - c.pagado_minor),
            );
        }
    }
    d.texto(t(
        "Generado con NB Capital, en el equipo de quien lo emite.",
        "Generated with NB Capital, on the issuer's own device.",
        "Gerado com o NB Capital, no aparelho de quem o emite.",
    ));
    Ok(d.escribir())
}

/// El mismo recibo en texto plano, para mandarlo por mensaje.
pub fn texto(conn: &Connection, id: i64) -> ScResult<String> {
    let a = buscar(conn, id)?;
    let m = |x: i64| formatear(x, &a.moneda);
    let mut s = format!(
        "{} · {}\n{}: {}\n{}: {}\n{}: {}\n",
        tipo(&a),
        a.descripcion,
        t("Total", "Total", "Total"),
        m(a.a_cobrar_minor),
        t("Pagado", "Paid", "Pago"),
        m(a.pagado_minor),
        t("Saldo", "Balance", "Saldo"),
        m(a.a_cobrar_minor - a.pagado_minor)
    );
    if let Some(c) = a.calendario.iter().find(|c| c.pagado_minor < c.monto_minor) {
        s.push_str(&format!(
            "{}: {} ({})\n",
            t("Próxima cuota", "Next installment", "Próxima parcela"),
            m(c.monto_minor - c.pagado_minor),
            c.fecha
        ));
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    #[test]
    fn el_recibo_de_un_prestamo_es_un_pdf() {
        let db = crate::perfil::pruebas::base_con_perfil();
        crate::perfil::pruebas::prestar(&db);
        let conn = db.conexion().unwrap();
        let id = crate::cuaderno::acuerdos(&conn, None).unwrap()[0].id;
        let b = super::pdf(&conn, id).unwrap();
        assert!(b.starts_with(b"%PDF"));
        let t = super::texto(&conn, id).unwrap();
        assert!(t.contains('$') || t.contains("US$"));
    }
}
