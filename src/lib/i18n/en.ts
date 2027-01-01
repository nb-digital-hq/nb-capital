import type { Textos } from './es';
export const en = {
  comun: {
    cerrar: 'Close',
    cancelar: 'Cancel',
    guardar: 'Save',
    borrar: 'Delete',
    cargando: 'Loading…',
    reintentar: 'Try again',
    guardado: 'Changes saved.',
    eliminarMensaje: 'This will delete the record. Continue?',
    editar: 'Edit',
    archivar: 'Archive'
  },
  avisos: {
    region: 'Notifications',
    veces: 'Times: {n}',
    regionFallos: 'Problems',
    cerrar: 'Dismiss notification',
    ventanaNoVisible: 'The window could not be shown.'
  },
  nav: {
    principal: 'Main navigation',
    panel: 'Dashboard',
    movimientos: 'Transactions',
    cuentas: 'Accounts and products',
    bolsillos: 'Envelopes',
    metas: 'Goals and wishes',
    deudas: 'Debts',
    inversiones: 'Investments and assets',
    cuaderno: 'The Notebook',
    grupos: 'Shared expenses',
    suscripciones: 'Subscriptions & groceries',
    laboratorio: 'Lab',
    wrapped: 'Your year',
    perfil: 'Profile',
    ajustes: 'Settings',
    tuDinero: 'Your money',
    planea: 'Plan',
    negocio: 'Business and people',
    herramientas: 'Tools',
    pantallaCompleta: 'Full screen',
    salirPantallaCompleta: 'Exit full screen',
    colapsarLateral: 'Collapse',
    expandirLateral: 'Expand sidebar'
  },
  ui: {
    buscarMovimientos: 'Search transactions',
    dictadoHub: 'Draft dictated from NB Hub: review it before saving.',
    hayVencimientos: 'You have charges or due dates coming up.',
    inicioHub:
      'In a copy managed by NB Hub, opening at sign-in is not available: each update changes its location.',
    dispositivos: 'Devices',
    dispositivosSub: 'Your linked phone and what it shares with this computer.',
    irContenido: 'Skip to content',
    bienvenida: 'Your money, in order',
    bienvenidaSub: 'Start with the essentials. Your data stays on this device.',
    registroRapido: 'New transaction',
    apariencia: 'Appearance',
    idioma: 'Language',
    tipografia: 'Typeface',
    avisos: 'Desktop reminders',
    bandeja: 'Keep running in tray when closed',
    inicioSistema: 'Open at login',
    copias: 'Backups',
    restaurar: 'Restore backup',
    restaurarAviso:
      'Restoring replaces your current data and saves a prior backup. It does not merge histories.',
    copiaPrivada:
      'Backups contain your financial data, unencrypted. Keep them in a protected location.',
    registros: 'Records',
    origen: 'Source',
    desktop: 'Desktop',
    mobile: 'Mobile',
    permitirRed: 'Allow authorised connections',
    actualizaciones: 'Updates',
    actualizacionesConsentimiento:
      'Allows version checks and signed package downloads from the release server.',
    actualizacionesHub: 'NB Hub manages updates for this copy.',
    buscarActualizacion: 'Check for updates',
    instalarActualizacion: 'Install update',
    sinActualizacion: 'No newer version is available.',
    acerca: 'About',
    sinTelemetria: 'No accounts, ads or telemetry.'
  },
  errores: {
    FILE_NOT_FOUND: 'The selected file was not found.',
    PATH_NOT_ALLOWED: 'This location or preference is not allowed.',
    STORAGE_FAILURE: 'The data could not be read or saved.',
    SCHEMA_MISMATCH: 'These records need a newer compatible version.',
    COMPONENT_UNAVAILABLE: 'This feature is unavailable in this installation.',
    NETWORK_DISABLED: 'Connections are disabled. You can review them in Settings.',
    CONSENT_REQUIRED: 'Authorise this service in Settings before using it.',
    NETWORK_FAILURE: 'The connection failed. Your local records are still available.',
    INTEGRITY_MISMATCH: 'The signature or integrity check failed. The download was not installed.',
    CANCELLED: 'The operation was cancelled.',
    INVALID_INPUT: 'Review the data: a value is outside the allowed limits.',
    PASSWORD_REQUIRED: 'The file is protected with a password.',
    NAME_TAKEN: 'A record with that name already exists.',
    ACCOUNT_IN_USE:
      'This account already has transactions: it cannot be deleted or change currency. You can archive it.',
    CURRENCY_MISMATCH:
      'Both accounts must use the same currency. To exchange money, record an adjustment in each one.',
    EXCHANGE_RATE_MISSING:
      'The exchange rate between those currencies is missing. Enter it in Lab, in the currency converter.',
    BACKUP_INVALID: 'The file is not a compatible NB Capital backup.',
    NOT_FOUND: 'The record is no longer available. Refresh this view.',
    INTERNAL: 'The operation could not be completed. Please try again.'
  },
  app: {
    nombre: 'NB Capital'
  }
} satisfies Textos;
