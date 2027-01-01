// Impide que se abra una consola además de la ventana en Windows en modo release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    aislar_la_suite_en_pruebas();
    nb_capital_lib::run();
}

/// Con `NB_CAPITAL_TEST_DIR`, las carpetas compartidas de la suite (tablero, puentes,
/// presencia y modelos) también van al directorio de pruebas.
///
/// `nb_suite` solo las desvía con sus propias variables, y sin esto una copia aislada
/// publicaba en las carpetas reales: su presencia apuntaba al binario de pruebas y su
/// tablero pisaba el de la app instalada. Va antes que todo, con un solo hilo, y no
/// pisa una variable que alguien ya haya puesto.
fn aislar_la_suite_en_pruebas() {
    let Some(base) = std::env::var_os(nb_capital_lib::paths::TEST_DIR_ENV) else {
        return;
    };
    let suite = std::path::PathBuf::from(base).join("nb-digital");
    for (variable, carpeta) in [
        ("NB_TABLERO_DIR", suite.join("tablero")),
        ("NB_SUITE_DIR", suite.clone()),
        ("NB_MODELS_DIR", suite.join("models")),
    ] {
        if std::env::var_os(variable).is_none_or(|v| v.is_empty()) {
            std::env::set_var(variable, carpeta);
        }
    }
}
