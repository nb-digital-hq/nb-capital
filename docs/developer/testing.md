# Pruebas

> **Estado:** Implementado.

## Las suites

| Suite | Dónde | Qué cubre | Cómo se ejecuta |
|---|---|---|---|
| Interfaz | `src/**/*.test.ts` | Estado, formato, navegación, avisos, idiomas, puente y temas | `pnpm test` |
| Runtime | `src-tauri/src/**` (`#[cfg(test)]`) | Dinero y redondeo, cuentas, tarjetas, movimientos, importador, bolsillos, metas, deseos, deudas, CDT, inversiones, activos, El Cuaderno, grupos, suscripciones, mercado, laboratorio, panel, PDF, NB Hub, base, copias, red y sincronización | `cargo test` |
| Copia del teléfono | `src-tauri/tests/copia_del_telefono.rs` | Una copia de NB Capital Mobile se restaura, recibe identidades y vuelve exportada en el esquema común | `cargo test` |
| Sincronización entre procesos | `net::sincronizacion_con_movil`, `net::proceso_dart` | El servidor real con dos motores Flutter de Capital Mobile y SQLite; el cliente Dart real empareja, fija el certificado y es revocado | `cargo test -- --ignored` con `NB_CAPITAL_FLUTTER`, `NB_CAPITAL_DART` y `NB_CAPITAL_MOBILE_DIR` |
| Guardianes | `scripts/check-*.mjs` | Las reglas de la [Constitución](../architecture/constitution.md), los tipos del puente, el esquema 9 generado, las traducciones y el presupuesto de arranque | `pnpm guardianes` |
| De extremo a extremo con la aplicación real | `scripts/qa/` | La aplicación compilada sobre una carpeta de datos aislada, manejada por el inspector de WebKit | `node scripts/qa/<recorrido>.mjs` |

## La verificación completa

```bash
pnpm verify                                  # lint, tipos, interfaz y guardianes
pnpm build
cd src-tauri
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

La CI lo ejecuta en Linux, Windows y macOS.

## Pruebas con la aplicación real (`scripts/qa/`)

Los recorridos usan la compilación de desarrollo con la interfaz embebida (`--features tauri/custom-protocol` después
de `pnpm build`), iniciada con `NB_CAPITAL_TEST_DIR` en una carpeta temporal `nb-capital-qa-*` y
`WEBKIT_INSPECTOR_HTTP_SERVER=127.0.0.1:9333`. `XDG_DATA_HOME` y `XDG_CACHE_HOME` apuntan también dentro de esa carpeta: la
ventana se declara en `tauri.conf.json` y WebKit guardaría si no su almacenamiento en las rutas normales del usuario. `aislamiento.mjs` comprueba el proceso que escucha el inspector y se
niega a continuar sobre datos que no sean de QA.

| Recorrido | Qué comprueba |
|---|---|
| `vistas.mjs` | Bienvenida, datos de demostración y capturas de todas las vistas y pestañas, temas, los tres lenguajes de diseño e idiomas |
| `regresiones.mjs` | Formularios tras cambios de datos, escritura bloqueada sin activar la red, cotizaciones sin permiso, saldos exactos, reparto de nómina, pestañas en la dirección, Ctrl + K y búsqueda |
| `accesibilidad.mjs` | Teclado en las secciones, las vistas de la barra lateral con la interfaz al 150 % y lienzo compacto |
| `responsive.mjs` | Todas las vistas y pestañas al tamaño actual de la ventana, en un idioma (`--idioma es\|en\|pt`) y una escala de texto (`--escala 100\|125\|150`); falla si algo se sale de su tarjeta, un texto queda pegado al borde o recortado, aparece desplazamiento horizontal, dos campos de una misma fila quedan desalineados o hay errores de JavaScript |
| `suite-hub.mjs` | Integración con NB Hub 1.1 tras `vistas.mjs`: buzón apagado de fábrica, instantánea con y sin montos, agenda, orden `abrir`, NB Spotlight, dictado sin guardar y retiro al apagar |
| `temas.mjs` | Los temas de la suite aplicados mediante el control real |
| `rendimiento.mjs` | Navegación y búsqueda en caliente |
| `copias-nativas.mjs`, `avisos-nativos.mjs` | Diálogos GTK reales y avisos del escritorio |
| `materiales.mjs` | Capturas y vídeo de la documentación |
| `paquete-linux.sh` | El `.tar.gz` instalado en Ubuntu 22.04: arranque, copias, restauración e inicio con el sistema |

`responsive.mjs` se repite con la ventana en varios tamaños: estrecha, media, el monitor integrado maximizado y
un monitor externo maximizado (más de 1920 × 1080). Las capturas se toman a la densidad real de la pantalla, para
ver exactamente lo que ve quien usa la aplicación.

Los recorridos que usan diálogos nativos funcionan sobre X11 con `xdotool`. Se pasa el PID de la aplicación
aislada en `NB_QA_PID` y, si difiere del predeterminado, el puerto del inspector en `NB_QA_INSPECTOR_PORT`. Las
capturas y mediciones se guardan en `test-results/`, que no se versiona.

`avisos-nativos.mjs` exige que el binario se ejecute copiado con un nombre `nb-capital-qa-*` dentro de la
carpeta temporal: así el servidor de notificaciones distingue sus avisos de los de una instalación real.

El aislamiento de datos no aísla la configuración de inicio con el sistema: esas pruebas se ejecutan dentro del
contenedor de `paquete-linux.sh`, nunca sobre la sesión normal.

## Datos de prueba

* Las pruebas de Rust usan bases en memoria o directorios temporales con un perfil sintético.
* La copia del teléfono es una base de demostración (`tests/fixtures/copia-movil-demo.sql`).
* Los formatos compartidos con Capital Mobile (`tests/fixtures/sincronizacion/`) tienen copias idénticas en los dos
  repositorios.
* Los recorridos de QA crean su propio perfil de demostración en una carpeta nueva.
