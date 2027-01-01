import type { Forma } from './forma';
export const es = {
  comun: {
    cerrar: 'Cerrar',
    cancelar: 'Cancelar',
    guardar: 'Guardar',
    borrar: 'Eliminar',
    cargando: 'Cargando…',
    reintentar: 'Reintentar',
    guardado: 'Cambios guardados.',
    eliminarMensaje: 'Esta acción elimina el registro. ¿Deseas continuar?',
    editar: 'Editar',
    archivar: 'Archivar'
  },
  avisos: {
    region: 'Avisos',
    veces: 'Veces: {n}',
    regionFallos: 'Problemas',
    cerrar: 'Cerrar el aviso',
    ventanaNoVisible: 'No se pudo mostrar la ventana.'
  },
  nav: {
    principal: 'Navegación principal',
    panel: 'Panel',
    movimientos: 'Movimientos',
    cuentas: 'Cuentas y productos',
    bolsillos: 'Bolsillos',
    metas: 'Metas y deseos',
    deudas: 'Deudas',
    inversiones: 'Inversiones y activos',
    mostrador: 'El Mostrador',
    cuaderno: 'El Cuaderno',
    grupos: 'Gastos compartidos',
    suscripciones: 'Suscripciones y mercado',
    laboratorio: 'Laboratorio',
    wrapped: 'Tu año',
    perfil: 'Perfil',
    ajustes: 'Ajustes',
    tuDinero: 'Tu dinero',
    planea: 'Planea',
    experiencias: 'Experiencias',
    futuro: 'Tu futuro',
    rio: 'El río del dinero',
    cierre: 'El cierre del mes',
    negocio: 'Negocio y gente',
    herramientas: 'Herramientas',
    pantallaCompleta: 'Pantalla completa',
    salirPantallaCompleta: 'Salir de pantalla completa',
    colapsarLateral: 'Contraer',
    expandirLateral: 'Expandir barra lateral'
  },
  ui: {
    ocultarMontos: 'Ocultar los montos',
    mostrarMontos: 'Mostrar los montos',
    buscarMovimientos: 'Buscar movimientos',
    dictadoHub: 'Borrador dictado desde NB Hub: revísalo antes de guardarlo.',
    hayVencimientos: 'Tienes cobros o vencimientos en los próximos días.',
    inicioHub:
      'En una copia administrada por NB Hub, abrir al iniciar sesión no está disponible: cada actualización cambia su ubicación.',
    dispositivos: 'Dispositivos',
    dispositivosSub: 'Tu teléfono vinculado y lo que comparte con este equipo.',
    irContenido: 'Ir al contenido',
    bienvenida: 'Tu dinero, en orden',
    bienvenidaSub: 'Empieza con lo esencial. Tus datos se quedan en este equipo.',
    registroRapido: 'Nuevo movimiento',
    apariencia: 'Apariencia',
    idioma: 'Idioma',
    tipografia: 'Tipografía',
    avisos: 'Avisos de escritorio',
    bandeja: 'Seguir en la bandeja al cerrar',
    inicioSistema: 'Abrir al iniciar sesión',
    copias: 'Copias de seguridad',
    restaurar: 'Restaurar copia',
    restaurarAviso:
      'La restauración sustituye tus datos actuales y guarda una copia previa. No combina historiales.',
    copiaPrivada:
      'Las copias contienen tus datos financieros sin cifrar. Guárdalas en un lugar protegido.',
    registros: 'Registros',
    origen: 'Origen',
    desktop: 'Escritorio',
    mobile: 'Móvil',
    permitirRed: 'Permitir conexiones autorizadas',
    actualizaciones: 'Actualizaciones',
    actualizacionesConsentimiento:
      'Permite consultar versiones y descargar paquetes firmados desde el servidor de versiones.',
    actualizacionesHub: 'NB Hub administra las actualizaciones de esta copia.',
    buscarActualizacion: 'Buscar actualización',
    instalarActualizacion: 'Instalar actualización',
    sinActualizacion: 'No hay una versión más reciente disponible.',
    acerca: 'Acerca de',
    sinTelemetria: 'Sin cuentas, sin anuncios y sin telemetría.'
  },
  errores: {
    FILE_NOT_FOUND: 'No se encontró el archivo elegido.',
    PATH_NOT_ALLOWED: 'La ubicación o preferencia no está permitida.',
    STORAGE_FAILURE: 'No se pudo leer o guardar en el almacenamiento.',
    SCHEMA_MISMATCH: 'Estos datos necesitan una versión compatible más reciente.',
    COMPONENT_UNAVAILABLE: 'Esta función no está disponible en esta instalación.',
    NETWORK_DISABLED: 'Las conexiones están desactivadas. Puedes revisarlas en Ajustes.',
    CONSENT_REQUIRED: 'Autoriza este servicio en Ajustes antes de consultarlo.',
    NETWORK_FAILURE: 'No se pudo conectar. Tus registros locales siguen disponibles.',
    INTEGRITY_MISMATCH: 'La firma o integridad no coincide. No se ha instalado la descarga.',
    CANCELLED: 'La operación se canceló.',
    INVALID_INPUT: 'Revisa los datos: algún valor no cumple los límites admitidos.',
    PASSWORD_REQUIRED: 'El archivo está protegido con una clave.',
    NAME_TAKEN: 'Ya existe un registro con ese nombre.',
    ACCOUNT_IN_USE:
      'Esta cuenta ya tiene movimientos: no se puede eliminar ni cambiar de moneda. Puedes archivarla.',
    CURRENCY_MISMATCH:
      'Las dos cuentas deben tener la misma moneda. Para cambiar de moneda, registra un ajuste en cada una.',
    EXCHANGE_RATE_MISSING:
      'Falta la tasa de cambio entre esas monedas. Escríbela en Laboratorio, en el conversor de monedas.',
    BACKUP_INVALID: 'El archivo no es una copia compatible de NB Capital.',
    NOT_FOUND: 'El registro ya no está disponible. Actualiza la vista.',
    INTERNAL: 'No se pudo completar la operación. Inténtalo de nuevo.'
  },
  app: {
    nombre: 'NB Capital'
  }
} as const;
export type Textos = Forma<typeof es>;
