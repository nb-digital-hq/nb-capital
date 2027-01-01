# Empaquetado

> **Estado:** Implementado. Linux se verifica en un equipo real; Windows y macOS se construyen en la CI y se publican
> sin haberse probado en un equipo real.

## Qué lleva cada paquete

El binario de NB Capital con la interfaz incrustada, los iconos, `LICENSE`, `NOTICE` y `THIRD-PARTY-NOTICES.md`.
No incluye intérpretes, modelos ni ejecutables auxiliares.

| Plataforma | Paquetes | Notas |
|---|---|---|
| Linux x86-64 | `.deb`, `.rpm`, AppImage, `.tar.gz` | El `.tar.gz` es el árbol `usr/` del `.deb`, para distribuciones sin `dpkg` ni `rpm` y para NB Hub; usa el WebKitGTK del sistema |
| Windows x86-64 | `-setup.exe` (NSIS), `.msi` | Sin firma de Microsoft: SmartScreen avisa la primera vez. WebView2 se instala sin conexión si falta |
| macOS Apple Silicon | `.dmg` | Sin firma de Apple ni notarización: macOS pide permitirla la primera vez |

Cada paquete de las tres plataformas lleva su firma minisign (`.sig`) para el actualizador.

## Linux

```bash
scripts/empaquetar-linux.sh      # dentro de un Ubuntu 22.04 con podman
```

Se compila en la distribución más antigua que se soporta porque el binario hereda su glibc: compilado en una
distribución reciente no arrancaría en una más antigua. Los paquetes (`.deb`, `.rpm`, AppImage y `.tar.gz`) quedan en
`src-tauri/target/ubuntu-22.04/release/bundle/`. Para firmarlos para el actualizador hacen falta
`TAURI_SIGNING_PRIVATE_KEY` y su contraseña en el entorno. El flujo **Ediciones** produce los mismos paquetes en un
ejecutor Ubuntu 22.04 con `scripts/empaquetar-linux-nativo.sh`.

## Windows y macOS, en la CI

El flujo manual **Ediciones** (`.github/workflows/ediciones.yml`) ejecuta las pruebas nativas de cada sistema, compila
los paquetes con `createUpdaterArtifacts`, los firma con la clave del actualizador guardada en los secretos del
repositorio y los deja como artefactos de la ejecución. Se descargan con `gh run download` y entran en la publicación
([publicación](releases.md)). Cada edición avisa en su resumen de que no está verificada en un equipo real.

## Permisos y compatibilidad por sistema

Revisado contra la documentación oficial de Tauri 2 (instalador de Windows, paquete de macOS, plugin de
notificaciones y requisitos previos). Etiquetas honestas: Linux **probado**; Windows y macOS **sin probar** en un equipo
real.

| Tema | Linux | Windows | macOS |
|---|---|---|---|
| Motor web | WebKitGTK 4.1 del sistema (Ubuntu 22.04 o posterior y equivalentes) | WebView2; viene con Windows 10 1803+ y 11. Si falta, el instalador lleva el instalador sin conexión (unos 127 MB) | WKWebView del sistema; Tauri admite desde macOS 10.13 |
| Versiones | glibc de Ubuntu 22.04 o posterior | Windows 10 y 11. Windows 7 no se admite: el `.msi` no funciona allí por defecto y las notificaciones exigirían otra compilación | Apple Silicon; sin firma ni notarización |
| Permisos del webview | `capabilities/default.json`: ventana (mostrar y pantalla completa) y lo básico de `core`. De notificaciones, el webview solo puede consultar y pedir el permiso (lo necesita el guion del plugin); no puede emitir avisos, ni tocar archivos o shell: los avisos y los diálogos los lanza Rust | Igual | Igual |
| Avisos del sistema | Servicio de notificaciones de la sesión (D-Bus) | Solo en la aplicación instalada (`-setup.exe` o `.msi`), no en una copia suelta | Al primer aviso el sistema pide permiso |
| Llavero (enlace con el teléfono y NB Hub) | Secret Service (GNOME Keyring o KWallet) en marcha | Administrador de credenciales | Llavero del sistema |
| Red local con el teléfono | `cortafuegos.rs` comprueba firewalld/ufw y pide abrir el puerto del enlace y mDNS | El cortafuegos pregunta la primera vez que escucha; Ajustes → Permisos lo comprueba | `NSLocalNetworkUsageDescription` y el servicio `_nb-capital._tcp` en `Info.plist`, traducidos en `es/en/pt.lproj`; el sistema pide permiso de red local |
| Inicio con la sesión | Entrada XDG de autoarranque | Clave de inicio del usuario | LaunchAgent del usuario |
| Carpeta común de la suite | `$XDG_DATA_HOME/nb-digital` o `~/.local/share/nb-digital` | `%LOCALAPPDATA%\nb-digital` | `~/Library/Application Support/nb-digital` |

La explicación de red local de macOS no pudo contrastarse con la página de Apple (solo devolvió el título); se mantiene
porque la exige el sistema para conectar con dispositivos de la red local y la usan igual las demás apps de la suite.

## Lo que se comprueba antes de publicar

* Que el `.tar.gz` contiene `usr/bin/nb-capital`, los recursos legales y la entrada de escritorio.
* Que cada paquete tiene su `.sig` y que verifica contra la clave pública de `tauri.conf.json`
  (`los_paquetes_locales_tienen_la_firma_y_version_de_la_aplicacion`, con `NB_CAPITAL_BUNDLE_DIR`).
* Que la aplicación instalada desde el `.tar.gz` arranca, exporta, restaura y conserva los datos
  (`scripts/qa/paquete-linux.sh`).
