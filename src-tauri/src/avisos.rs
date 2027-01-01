//! Los avisos del escritorio: lo que vence pronto (ADR-007).
//!
//! Un hilo despierta cada minuto. Una vez al día, a partir de la hora elegida,
//! avisa de cada vencimiento próximo (suscripciones, pruebas gratis, corte y pago
//! de tarjetas, cuotas de deudas, cobros del Cuaderno, CDT). Cada vencimiento se
//! avisa una sola vez por fecha. [`que_avisar`] es pura y se prueba sin reloj ni
//! base. Nada sale del equipo: son notificaciones del sistema.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use chrono::NaiveDateTime;
use serde::Serialize;
use ts_rs::TS;

use crate::agenda::{TipoVencimiento, Vencimiento};
use crate::db::BaseDeDatos;
use crate::fechas;
use crate::idioma::t;
use crate::preferencias::{self, AjustesAvisos};

/// Lo que hay que avisar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(
    export,
    rename = "AvisoEscritorio",
    export_to = "../../src/lib/bindings/"
)]
#[serde(rename_all = "camelCase")]
pub struct Aviso {
    pub vencimiento: Vencimiento,
}

/// Lo ya avisado: `(tipo, origen, fecha)`. Vive en memoria; al reiniciar se puede
/// repetir un aviso del mismo día, nunca más.
#[derive(Debug, Default)]
pub struct Memoria {
    pub avisados: HashSet<(TipoVencimiento, i64, String)>,
    pub pospuesto_hasta: Option<NaiveDateTime>,
}

fn activo(a: &AjustesAvisos, t: TipoVencimiento) -> bool {
    match t {
        TipoVencimiento::Suscripcion => a.suscripciones,
        TipoVencimiento::PruebaGratis => a.pruebas_gratis,
        TipoVencimiento::CorteTarjeta | TipoVencimiento::PagoTarjeta => a.tarjetas,
        TipoVencimiento::CuotaDeuda => a.deudas,
        TipoVencimiento::CobroCuaderno => a.cuaderno,
        TipoVencimiento::VencimientoCdt => a.cdts,
    }
}

/// Decide qué avisar ahora y lo apunta en la memoria.
pub fn que_avisar(
    a: &AjustesAvisos,
    m: &mut Memoria,
    proximos: &[Vencimiento],
    ahora: NaiveDateTime,
) -> Vec<Aviso> {
    if fechas::minutos_del_dia(ahora) < a.hora_resumen
        || m.pospuesto_hasta.is_some_and(|p| ahora < p)
    {
        return Vec::new();
    }
    // Un cobro de suscripción atrasado se ve en el panel; avisarlo en cada arranque
    // hasta que se registre sería insistir.
    let hoy = fechas::clave(ahora.date());
    proximos
        .iter()
        .filter(|v| activo(a, v.tipo))
        .filter(|v| v.tipo != TipoVencimiento::Suscripcion || v.fecha >= hoy)
        .filter(|v| m.avisados.insert((v.tipo, v.origen, v.fecha.clone())))
        .map(|v| Aviso {
            vencimiento: v.clone(),
        })
        .collect()
}

/// El texto de un aviso, en el idioma de la interfaz.
#[must_use]
pub fn texto(aviso: &Aviso, discretos: bool) -> (String, String) {
    let v = &aviso.vencimiento;
    let titulo = match v.tipo {
        TipoVencimiento::Suscripcion => t(
            "Cobro de suscripción",
            "Subscription charge",
            "Cobrança de assinatura",
        ),
        TipoVencimiento::PruebaGratis => t(
            "Termina una prueba gratis",
            "A free trial ends",
            "Um teste grátis termina",
        ),
        TipoVencimiento::CorteTarjeta => {
            t("Fecha de corte", "Statement date", "Data de fechamento")
        }
        TipoVencimiento::PagoTarjeta => {
            t("Pago de tarjeta", "Card payment due", "Pagamento do cartão")
        }
        TipoVencimiento::CuotaDeuda => t(
            "Cuota de una deuda",
            "Debt payment due",
            "Parcela de dívida",
        ),
        TipoVencimiento::CobroCuaderno => {
            t("Cobro pendiente", "Payment to collect", "Cobrança pendente")
        }
        TipoVencimiento::VencimientoCdt => {
            t("Vence un CDT", "A term deposit matures", "Vence um CDB")
        }
    };
    let cuerpo = if discretos {
        t(
            "Ábrelo en NB Capital.",
            "Open NB Capital to see it.",
            "Abra o NB Capital para ver.",
        )
        .to_owned()
    } else {
        format!("{} · {}", v.nombre, v.fecha)
    };
    (titulo.to_owned(), cuerpo)
}

#[derive(Clone, Default)]
pub struct Servicio {
    memoria: Arc<Mutex<Memoria>>,
}

impl Servicio {
    pub fn posponer(&self, minutos: i64) {
        if let Ok(mut m) = self.memoria.lock() {
            m.pospuesto_hasta =
                Some(fechas::ahora() + chrono::Duration::minutes(minutos.clamp(1, 24 * 60)));
        }
    }

    pub fn arrancar(
        &self,
        db: BaseDeDatos,
        avisar: impl Fn(&Aviso, String, String) + Send + 'static,
    ) {
        let memoria = Arc::clone(&self.memoria);
        let lanzado = std::thread::Builder::new()
            .name("avisos".into())
            .spawn(move || loop {
                std::thread::sleep(Duration::from_secs(60));
                let ajustes = preferencias::avisos(&db).unwrap_or_default();
                let leidos = db.conexion().and_then(|c| {
                    let discretos = crate::perfil::leer(&c)?.is_none_or(|p| p.avisos_discretos);
                    let v =
                        crate::agenda::proximos(&c, fechas::hoy(), i64::from(ajustes.dias_antes))?;
                    Ok((v, discretos))
                });
                let (proximos, discretos) = match leidos {
                    Ok(x) => x,
                    Err(error) => {
                        tracing::warn!(
                            codigo = error.code(),
                            "no se pudieron leer los vencimientos"
                        );
                        continue;
                    }
                };
                let avisos = match memoria.lock() {
                    Ok(mut m) => que_avisar(&ajustes, &mut m, &proximos, fechas::ahora()),
                    Err(_) => continue,
                };
                for a in avisos {
                    let (titulo, cuerpo) = texto(&a, discretos);
                    avisar(&a, titulo, cuerpo);
                }
            });
        if lanzado.is_err() {
            tracing::error!("no se pudo lanzar el hilo de los avisos");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(t: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(&format!("2026-12-20 {t}"), "%Y-%m-%d %H:%M").unwrap()
    }

    fn v(tipo: TipoVencimiento) -> Vencimiento {
        Vencimiento {
            tipo,
            origen: 1,
            nombre: "Música".into(),
            fecha: "2026-12-22".into(),
            monto_minor: Some(1_690_000),
            moneda: Some("COP".into()),
        }
    }

    #[test]
    fn antes_de_la_hora_no_avisa_y_despues_una_sola_vez() {
        let a = AjustesAvisos::default();
        let mut m = Memoria::default();
        let p = [v(TipoVencimiento::Suscripcion)];
        assert!(que_avisar(&a, &mut m, &p, h("07:00")).is_empty());
        assert_eq!(que_avisar(&a, &mut m, &p, h("08:01")).len(), 1);
        assert!(que_avisar(&a, &mut m, &p, h("09:00")).is_empty());
    }

    #[test]
    fn respeta_los_tipos_apagados() {
        let a = AjustesAvisos {
            tarjetas: false,
            ..Default::default()
        };
        let mut m = Memoria::default();
        assert!(que_avisar(&a, &mut m, &[v(TipoVencimiento::PagoTarjeta)], h("10:00")).is_empty());
    }
}
