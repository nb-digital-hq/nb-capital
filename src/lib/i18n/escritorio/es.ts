export const esEscritorio = {
  comun: {
    noEsDiagnostico:
      'NB Capital calcula con tus datos para ayudarte a decidir; no es asesoría financiera, tributaria ni de inversión.'
  },
  perfil: {
    cambiarFoto: 'Cambiar la foto de perfil',
    cambiarNombre: 'Cambiar tu nombre'
  },
  ajustes: {
    general: 'General',
    bandejaAyuda:
      'Al cerrar la ventana, NB Capital puede seguir en la bandeja para que los avisos sigan llegando. Desactívalo para que cerrar sea salir.',
    hub: 'NB Hub',
    permisos: 'Permisos',
    privacidad: 'Privacidad y red',
    atajos: 'Atajos y controles',
    escala: 'Tamaño de la interfaz',
    lenguaje: 'Estilo de la interfaz',
    muestraTexto: 'Aa Bb 123',
    crearCopia: 'Crear una copia ahora',
    restaurarCopia: 'Restaurar una copia',
    cifradaTitulo: 'Esta copia está cifrada',
    cifradaAyuda:
      'No hay una clave de NB Capital que la abra. Escribe la frase de la Llave Soberana con la que se creó; solo se usa para abrir esta copia y no se guarda.',
    cifradaAbrir: 'Abrir la copia',
    frecuencia: 'Copia automática',
    frecuenciaSub:
      'Se guarda en la carpeta de copias de la aplicación. NB Hub también puede cambiarla si le das permiso.',
    frecuenciaConflicto: 'NB Hub cambió la frecuencia justo antes: se muestra la suya.',
    nunca: 'Nunca',
    diaria: 'Diaria',
    semanal: 'Semanal',
    mensual: 'Mensual',
    acercaLicencia: 'Licencia Apache-2.0. Código local sin nube obligatoria.',
    acercaTerceros:
      'Incluye componentes de código abierto cuyas licencias y avisos se distribuyen junto con la aplicación.'
  },
  lenguajes: {
    // Los mismos nombres que NB Sound, NB Hub y NB Books.
    material: { nombre: 'Tonal', texto: 'Píldoras, lienzo flotante y superficies por tono.' },
    cupertino: { nombre: 'Suave', texto: 'Barra lateral flotante y tarjetas agrupadas.' },
    fluent: { nombre: 'Nítido', texto: 'Fondo continuo, trazos rectos y barra de acento.' }
  },
  gruposTemas: {
    nb_capital: 'NB Capital',
    nb_hub: 'NB Hub',
    nb_books: 'NB Books',
    nb_sound: 'NB Sound',
    nb_selfcare: 'NB SelfCare',
    nb_vault: 'NB Vault',
    nb_memory: 'NB Memory',
    personal: 'Estilos personales'
  },
  atajos: [
    { accion: 'Nuevo movimiento', teclas: 'Ctrl + K' },
    { accion: 'Pantalla completa', teclas: 'F11' },
    { accion: 'Salir de pantalla completa o cerrar un panel', teclas: 'Esc' },
    { accion: 'Moverse entre pestañas y opciones', teclas: '← → ↑ ↓' },
    { accion: 'Ir al contenido', teclas: 'Tab' }
  ],
  permisos: {
    titulo: 'Permisos',
    ayuda:
      'Lo que NB Capital necesita del sistema. Se comprueba solo, y si algo falta se pide desde aquí con la ventana de tu sistema.',
    telefono: 'Tu teléfono',
    para: 'Que tu teléfono vinculado llegue a este equipo por tu red local.',
    estados: {
      abierto: 'Permitido',
      bloqueado: 'Bloqueado por el cortafuegos',
      sinCortafuegos: 'Permitido',
      desconocido: 'No se puede comprobar'
    },
    comprobando: 'Comprobando',
    permitir: 'Permitir',
    pidiendo: 'Esperando al sistema',
    cortafuegos: (nombre: string) =>
      `Cortafuegos del sistema: ${({ ufw: 'ufw', firewalld: 'firewalld', windows: 'cortafuegos', macos: 'cortafuegos' } as Record<string, string>)[nombre] ?? nombre}.`,
    nadaMas:
      'NB Capital no usa el micrófono, la cámara ni tu ubicación. Las fotos y los archivos solo se leen cuando tú los eliges.',
    bloqueadoTitulo: 'El cortafuegos lo está bloqueando',
    bloqueadoTelefono:
      'Tu teléfono no puede llegar a este equipo. Permítelo y el sistema te pedirá confirmarlo.'
  },
  hub: {
    gestionadoTitulo: 'Gestionado en NB Hub',
    gestionadoCopia:
      'NB Hub protege las copias de seguridad de NB Capital. Tus registros siguen siendo de NB Capital y no cambian.',
    abrirHub: 'Ver la sección NB Hub',
    administradaSub:
      'Las actualizaciones las instala NB Hub. Abrir al iniciar sesión no está disponible en esta copia, porque cada actualización cambia su ubicación.',
    independienteSub: 'NB Capital se actualiza por su cuenta. Funciona igual con o sin NB Hub.',
    descripcion:
      'NB Hub puede consultar y cambiar la frecuencia de tus copias, solo si tú lo permites. Nunca accede a tus datos financieros.',
    noDisponible: 'NB Hub no está conectado ahora.',
    solicitud: 'Permitir acceso desde NB Hub',
    alcance: (cambiar: boolean, observar: boolean) =>
      `NB Hub pide consultar la frecuencia de tus copias${cambiar ? ', cambiarla' : ''}${observar ? ' y recibir sus cambios' : ''}. NB Capital recordará este permiso en este equipo. Puedes revocarlo en Ajustes → NB Hub.`,
    permitir: 'Permitir y recordar',
    recordadas: (n: number) => (n === 1 ? '1 permiso recordado' : `${n} permisos recordados`),
    ninguna: 'No hay permisos recordados.',
    revocadas: 'Hay permisos revocados: esas conexiones no pueden volver a entrar.',
    revocar: 'Revocar los permisos',
    efectoRevocar: 'Las conexiones abiertas con estos permisos se cerrarán.',
    permitirSolicitudes: 'Volver a aceptar solicitudes',
    fallo: 'No se pudo confirmar el permiso de NB Hub.'
  },
  puente: {
    titulo: 'Precios para NB SelfCare',
    explicacion:
      'Comparte con NB SelfCare, en este equipo, el último precio por kilo, litro o unidad de los productos que anotas en el comparador. Solo el nombre del producto, su precio y la fecha: nunca cuentas, tiendas, saldos ni movimientos.',
    activo: (n: number) => (n === 1 ? '1 producto compartido' : `${n} productos compartidos`),
    inactivo: 'Apagado',
    fallo: 'No se pudo cambiar el puente de precios.'
  },
  suite: {
    titulo: 'Tablero de NB Hub',
    explicacion:
      'Publica en este equipo tus saldos, el gasto del mes y los próximos vencimientos para los widgets del tablero, la Agenda de Vida y la búsqueda de NB Hub. Nunca números de cuenta, entidades ni movimientos. Apagado de fábrica.',
    publicar: 'Publicar en el tablero',
    montos: 'Mostrar montos',
    montosAyuda:
      'Si lo apagas, el tablero solo ve los nombres de tus cuentas y qué parte de lo que entró este mes ya gastaste.',
    discreto: 'Los avisos discretos están activos: los montos no se publican.',
    sinBuzon: 'Este sistema no ofrece la carpeta del tablero.',
    publicado: (hora: string) => `Publicado a las ${hora}`,
    vincular: 'Vincular el teléfono',
    vincularAyuda:
      'El teléfono se vincula una sola vez para toda la suite con el código QR de NB Hub (Conexiones). NB Capital solo pide estos permisos:',
    ambitos: {
      'nb.hub/mesh.presence': 'Saber si el equipo está en línea',
      'nb.capital/balances.read': 'Ver tus saldos (solo lectura, nunca órdenes de dinero)'
    } as Record<string, string>,
    modelos:
      'NB Capital no usa modelos de IA. El dictado lo transcribe NB Hub con la carpeta única de modelos de la suite; aquí llega solo el texto y siempre lo confirmas antes de guardarlo.',
    fallo: 'No se pudo cambiar lo que se publica en el tablero.',
    llaveTitulo: 'Copias cifradas con la Llave Soberana',
    llaveExplicacion:
      'Las copias automáticas se guardan cifradas (.nbbackup) con la clave de NB Capital, derivada de tu Llave Soberana. NB Hub la entrega al vincular NB Capital, sin pedirte la frase; la clave vive en el llavero del sistema y NB Hub puede verificar y restaurar estas copias.',
    llaveSinClave:
      'Sin clave todavía. Vincula NB Capital en NB Hub, o escribe aquí la frase de 12 o 24 palabras como respaldo: NB Capital deriva su clave y no guarda la frase.',
    llaveReanudar: 'Volver a cifrar',
    llaveOlvidar: 'Olvidar la clave',
    llaveActiva: 'Las copias automáticas se cifran.',
    llaveInactiva: 'Las copias automáticas son archivos .sqlite sin cifrar.',
    llaveCampo: 'Frase de la Llave Soberana',
    llavePoner: 'Usar esta llave',
    llaveQuitar: 'Dejar de cifrar',
    llaveNoDisponible: 'Esta compilación no incluye las copias cifradas.',
    llaveFallo: 'La frase no es válida o el llavero del sistema no está disponible.',
    librosTitulo: 'Compras de libros de NB Books',
    librosExplicacion:
      'Los libros que anotas como comprados en NB Books entran aquí como gastos en la categoría «Libros», una sola vez cada uno.',
    librosImportados: (n: number) => (n === 1 ? '1 compra importada' : `${n} compras importadas`),
    sinBooks: 'Instala NB Books en este equipo para activarlo.',
    compraTitulo: 'Compra de la semana de NB SelfCare',
    compraExplicacion:
      'Muestra aquí el costo estimado de tu lista de la compra en NB SelfCare. Solo lectura.',
    compraValor: (total: string, sinPrecio: number) =>
      sinPrecio > 0 ? `${total} estimados (${sinPrecio} sin precio)` : `${total} estimados`,
    compraMercado: (mes: string) => `En Mercado llevas ${mes} este mes.`,
    sinSelfcare: 'Instala NB SelfCare en este equipo para activarlo.',
    metasTitulo: 'Metas de ahorro para NB SelfCare',
    metasExplicacion:
      'Comparte con NB SelfCare, en este equipo, el nombre, el porcentaje ahorrado y la fecha límite de tus metas, sin montos.'
  }
};

export type TextosEscritorio = typeof esEscritorio;
