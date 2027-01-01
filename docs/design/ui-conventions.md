# Convenciones de interfaz

> **Estado:** Aplicable.

La carcasa usa navegación lateral, cabecera y lienzo redondeado, como las apps de escritorio de la suite.
Los colores se consumen mediante tokens. Los campos tienen etiqueta, los botones nombre accesible y el foco
es visible. Ningún gesto de ratón debe ser el único camino a una acción.
En Material, el disparador de los selectores usa el mismo radio de cápsula que los botones de acción. El menú se ajusta
a los bordes de la ventana y recalcula su posición al desplazar o redimensionar el lienzo. Con el foco en el
disparador, las flechas abren la lista. Dentro del menú, las flechas, Inicio y Fin recorren las opciones.
Escape y la selección devuelven el foco al disparador.

Los formularios bloquean envíos duplicados, mantienen datos si falla la escritura y confirman operaciones
irreversibles. Una lectura fallida ofrece reintento; no debe aparentar una lista vacía válida. Las respuestas de
búsquedas antiguas no pueden reemplazar resultados recientes.

Las simulaciones se identifican como estimaciones y muestran sus supuestos. Los montos se muestran con la moneda de
su cuenta y alineados a la derecha en tablas; los negativos se distinguen por signo y no solo por color. El modo de papel y
la preferencia de movimiento reducido suprimen transiciones y sombras innecesarias.

## Distribución por tarea

La cabecera ofrece la búsqueda de movimientos y el botón **Nuevo movimiento**; la consulta vive en memoria y no entra
en URL, almacenamiento web ni registros. El lateral agrupa quince espacios en cinco secciones
([ADR-007](../adr/007-information-architecture.md)), con Perfil y Ajustes al pie. El Panel prioriza patrimonio,
flujo del mes y vencimientos próximos; los hallazgos y la agenda completa se abren en cajones. Un dato que falta (por
ejemplo, una tasa de cambio) se presenta como ausente, nunca como cero.

Cuentas, Metas, Inversiones, El Mostrador, Suscripciones, Laboratorio y Perfil agrupan tareas con pestañas navegables por teclado.
Ajustes usa navegación interna, con un índice horizontal desplazable en ancho compacto, y muestras de los temas de la
suite agrupadas por aplicación. Los formularios conservan sus validaciones y las escrituras confirmadas siguen siendo
la fuente de estado. Cada vista se carga cuando se necesita, con estado de carga, error canónico y reintento. El
presupuesto de arranque sigue siendo 250 KiB.

El tablero de metas se ordena arrastrando y también con el teclado (flechas, Mayús + flecha para pasos largos); su
posición se guarda al soltar. Los recibos en imagen se dibujan en un lienzo y se copian al portapapeles sin pasar
por disco.

La barra superior oculta los montos de toda la aplicación con un toque (`core/privacidad.svelte.ts`). Lo aplica `dinero()`,
de modo que una vista nueva lo respeta sin hacer nada; los recibos y los precios del catálogo piden `siempre`.

### Botones, diálogos y revisión del enlace

`Boton` conserva el elemento HTML y distingue las variantes primario, secundario, contorno, peligro y texto.
La acción ocupada conserva su contenido y tamaño, expone `aria-busy` y bloquea nuevos envíos.
Los controles que muestran solo un icono llevan un nombre accesible. Los cajones abren con foco
en el cierre o en el campo inicial del formulario. La confirmación enfoca Cancelar. El diálogo
nativo contiene el foco y lo devuelve al cerrar. El cajón entra animando `right` y respeta la
preferencia de movimiento reducido.

Los avisos salen por encima de cualquier cajón o diálogo: `Avisos.svelte` se muda al diálogo abierto, porque lo que
queda fuera de él no se puede tocar ni lo lee un lector de pantalla, y vuelve a su sitio cuando se cierra.

Dispositivos obtiene el estado y el contador de cambios por revisar al abrir. El detalle se
consulta al desplegar la revisión y se actualiza mientras está abierta. La carcasa actualiza
el resumen tras escrituras confirmadas, avisos de cambios del runtime y cambios de hora o fecha
al recuperar el foco. La apariencia se
recarga tras restaurar una copia.

### Movimientos y listas

Movimientos pagina de 50 en 50 y conserva filtros y página al volver. La selección múltiple muestra sus acciones en
una barra fija mientras haya algo marcado. Cada cajón de alta o edición se cierra solo tras una escritura
confirmada.

### Tablas, calendarios y simulaciones

El calendario de cuotas de El Cuaderno, la tabla de amortización y la comparación de deudas se calculan en el
runtime; la interfaz no repite fórmulas. Las simulaciones recalculan con cada cambio confirmado del formulario y
descartan respuestas antiguas. Las gráficas de barras incluyen la misma información como tabla para lectores de
pantalla.

## Revisión y preparación

Importar extracto enseña los formatos admitidos antes de elegir el archivo, presenta la vista previa con las líneas
ya importadas marcadas y no guarda nada hasta confirmar. El reparto de nómina y los traslados entre bolsillos
muestran el resultado antes de aplicarse. Ajustes consulta avisos, autoinicio, red y versión en las secciones que
los necesitan.

## Rejillas de escritorio y foto de perfil

El Panel coloca patrimonio y flujo del mes en la primera fila en ancho amplio y reorganiza sus tarjetas según el
ancho disponible. Las tablas largas (movimientos, calendario de cuotas, amortización) se paginan o se desplazan dentro
de su tarjeta, con cabecera fija.

La foto de perfil se precarga al iniciar la interfaz y se conserva en memoria al navegar. El círculo
muestra la inicial hasta disponer de una foto. El avatar grande se reduce en memoria a un máximo de
256 píxeles por lado, conserva la proporción y se decodifica antes de sustituir la imagen visible.
