# Datos solo del escritorio

> **Estado:** Aceptado.

## Contexto

El escritorio importa extractos, guarda imágenes de metas y conserva preferencias de la ventana. Parte de eso no tiene
sentido en el teléfono o pesaría en cada sincronización.

## Decisión

* Las tablas `import_batches`, `preferencias`, `instalacion` y `esc_revision_de_recursos` son locales y están
  declaradas así en `sincronizacion/dominio-v1.json`. No viajan por el enlace.
* Algunas columnas de tablas compartidas también son locales: la posición en el tablero y la imagen de cada meta
  (`board_x`, `board_y`, `image_path`), la foto de perfil y el tema, el saldo calculado de los bolsillos y las marcas
  de creación. El teléfono no las necesita y cada equipo las calcula o las elige.
* Las imágenes de metas y la foto de perfil se copian a la carpeta de datos del equipo y no entran en la copia SQLite.
* Los recibos de El Cuaderno se generan en Rust con `pdf-writer` y las fuentes estándar del formato; la versión en
  imagen se dibuja en la interfaz y se copia al portapapeles, sin pasar por disco.

## Alternativas descartadas

Sincronizar imágenes y lotes de importación (multiplicaría el tráfico del enlace) o guardar extractos originales (son
datos sensibles que no hacen falta tras confirmar la importación).

## Consecuencias

Restaurar una copia en otro equipo recupera todos los registros, pero no las imágenes de metas ni la foto de perfil.
