# Evaluación de avisos de mantenimiento

> **Estado:** Aplicable. Una excepción de mantenimiento declarada en `deny.toml`.

## Vulnerabilidades corregidas

`lopdf` pasa de 0.38 a 0.48 (24/12/2026): corrige
[RUSTSEC-2026-0187](https://rustsec.org/advisories/RUSTSEC-2026-0187), un desbordamiento de pila al leer un PDF con
objetos anidados sin fin, que cerraba la app al importar un extracto. La prueba
`un_pdf_con_objetos_anidados_sin_fin_se_rechaza_sin_cerrar_la_app` lo cubre.

El archivo de bloqueo fija `cookie` 0.18.3 y `url` 2.5.9. Corrigen respectivamente
[RUSTSEC-2026-0594](https://rustsec.org/advisories/RUSTSEC-2026-0594) y
[RUSTSEC-2026-0592](https://rustsec.org/advisories/RUSTSEC-2026-0592). Tauri y sus componentes compatibles se
actualizan a la rama estable 2.12.7 y sus revisiones coordinadas. No se añadieron excepciones para estos avisos.

## Avisos que conserva el árbol estable

Ninguno. Hasta el 31/12/2026 se aceptaba RUSTSEC-2026-0620 (`curve25519-dalek` 4.1.3); el archivo de bloqueo ya
resuelve la 4.1.4, `cargo deny` no lo señala y la excepción se retiró.

Hasta el 24/12/2026 también se ignoraban RUSTSEC-2024-0370 (`proc-macro-error`), RUSTSEC-2026-0370 (`zvariant`),
RUSTSEC-2026-0371 (`zbus_names`) y RUSTSEC-2026-0372 (`zvariant_derive`). Esos paquetes siguen en el árbol de Linux,
pero la base de avisos ya no los señala en las versiones resueltas (`cargo deny` los marcaba como «advisory not
encountered»), así que las excepciones se retiraron: si vuelven a señalarse, `cargo deny` fallará y se decidirá de
nuevo.

## Decisión

Solo queda la excepción de `chrono`, documentada en [cadena de suministro](supply-chain.md). Cualquier otro aviso o
vulnerabilidad nueva sigue bloqueando la compilación.

La excepción es específica de ese identificador y no cambia el rechazo de nuevas vulnerabilidades.
Licencias, fuentes y restricciones de dependencias se verifican junto a los avisos del árbol resuelto. Al actualizar los consumidores estables se vuelve a comprobar si las excepciones siguen siendo necesarias.
