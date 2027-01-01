import type { Forma } from '../forma';
import type { TextosEscritorio } from './es';

export const enEscritorio: Forma<TextosEscritorio> = {
  comun: {
    noEsDiagnostico:
      'NB Capital calculates with your data to help you decide; it is not financial, tax or investment advice.'
  },
  perfil: {
    cambiarFoto: 'Change profile photo',
    cambiarNombre: 'Change your name'
  },
  ajustes: {
    general: 'General',
    bandejaAyuda:
      'When you close the window, NB Capital can keep running in the tray so reminders keep arriving. Turn it off to make closing quit the app.',
    hub: 'NB Hub',
    permisos: 'Permissions',
    privacidad: 'Privacy and network',
    atajos: 'Shortcuts and controls',
    escala: 'Interface size',
    lenguaje: 'Interface style',
    muestraTexto: 'Aa Bb 123',
    crearCopia: 'Create a backup now',
    restaurarCopia: 'Restore a backup',
    cifradaTitulo: 'This backup is encrypted',
    cifradaAyuda:
      'No NB Capital key can open it. Type the Sovereign Key phrase it was created with; it is only used to open this backup and is not stored.',
    cifradaAbrir: 'Open the backup',
    frecuencia: 'Automatic backup',
    frecuenciaSub: 'Saved in the app’s backup folder. NB Hub can also change it if you allow it.',
    frecuenciaConflicto: 'NB Hub changed the frequency just before: its value is shown.',
    nunca: 'Never',
    diaria: 'Daily',
    semanal: 'Weekly',
    mensual: 'Monthly',
    acercaLicencia: 'Apache-2.0 licence. Local software with no mandatory cloud.',
    acercaTerceros:
      'Includes open-source components whose licences and notices are distributed alongside the application.'
  },
  lenguajes: {
    // Los mismos nombres que NB Sound, NB Hub y NB Books.
    material: { nombre: 'Tonal', texto: 'Pills, floating canvas and tonal surfaces.' },
    cupertino: { nombre: 'Soft', texto: 'Floating sidebar and grouped cards.' },
    fluent: { nombre: 'Crisp', texto: 'Seamless background, crisp lines and accent bar.' }
  },
  gruposTemas: {
    nb_capital: 'NB Capital',
    nb_hub: 'NB Hub',
    nb_books: 'NB Books',
    nb_sound: 'NB Sound',
    nb_selfcare: 'NB SelfCare',
    nb_vault: 'NB Vault',
    nb_memory: 'NB Memory',
    personal: 'Personal styles'
  },
  atajos: [
    { accion: 'New transaction', teclas: 'Ctrl + K' },
    { accion: 'Full screen', teclas: 'F11' },
    { accion: 'Leave full screen or close a panel', teclas: 'Esc' },
    { accion: 'Move between tabs and options', teclas: '← → ↑ ↓' },
    { accion: 'Go to content', teclas: 'Tab' }
  ],
  permisos: {
    titulo: 'Permissions',
    ayuda:
      'What NB Capital needs from the system. It is checked automatically, and if something is missing it is requested from here through your system’s own dialog.',
    telefono: 'Your phone',
    para: 'Lets your linked phone reach this computer over your local network.',
    estados: {
      abierto: 'Allowed',
      bloqueado: 'Blocked by the firewall',
      sinCortafuegos: 'Allowed',
      desconocido: 'Cannot be checked'
    },
    comprobando: 'Checking',
    permitir: 'Allow',
    pidiendo: 'Waiting for the system',
    cortafuegos: (nombre: string) =>
      `System firewall: ${({ ufw: 'ufw', firewalld: 'firewalld', windows: 'firewall', macos: 'firewall' } as Record<string, string>)[nombre] ?? nombre}.`,
    nadaMas:
      'NB Capital does not use the microphone, the camera or your location. Photos and files are only read when you choose them.',
    bloqueadoTitulo: 'The firewall is blocking it',
    bloqueadoTelefono:
      'Your phone cannot reach this computer. Allow it and the system will ask you to confirm.'
  },
  hub: {
    gestionadoTitulo: 'Managed in NB Hub',
    gestionadoCopia:
      'NB Hub protects NB Capital backups. Your records still belong to NB Capital and do not change.',
    abrirHub: 'Open the NB Hub section',
    administradaSub:
      'Updates are installed by NB Hub. Opening at sign-in is not available for this copy, because each update changes its location.',
    independienteSub: 'NB Capital updates itself. It works the same with or without NB Hub.',
    descripcion:
      'NB Hub can read and change how often your backups run, only if you allow it. It never accesses your financial data.',
    noDisponible: 'NB Hub is not connected right now.',
    solicitud: 'Allow access from NB Hub',
    alcance: (cambiar: boolean, observar: boolean) =>
      `NB Hub asks to read your backup frequency${cambiar ? ', change it' : ''}${observar ? ' and receive its changes' : ''}. NB Capital will remember this permission on this computer. You can revoke it in Settings → NB Hub.`,
    permitir: 'Allow and remember',
    recordadas: (n: number) =>
      n === 1 ? '1 remembered permission' : `${n} remembered permissions`,
    ninguna: 'No remembered permissions.',
    revocadas: 'There are revoked permissions: those connections cannot come back.',
    revocar: 'Revoke permissions',
    efectoRevocar: 'Connections open with these permissions will be closed.',
    permitirSolicitudes: 'Accept requests again',
    fallo: 'The NB Hub permission could not be confirmed.'
  },
  puente: {
    titulo: 'Prices for NB SelfCare',
    explicacion:
      'Shares with NB SelfCare, on this computer, the latest price per kilo, litre or unit of the products you log in the price comparer. Only the product name, its price and the date: never accounts, stores, balances or transactions.',
    activo: (n: number) => (n === 1 ? '1 product shared' : `${n} products shared`),
    inactivo: 'Off',
    fallo: 'The price bridge could not be changed.'
  },
  suite: {
    titulo: 'NB Hub dashboard',
    explicacion:
      "Publishes your balances, this month's spending and upcoming due dates on this computer for the NB Hub dashboard widgets, Life Agenda and search. Never account numbers, institutions or transactions. Off by default.",
    publicar: 'Publish to the dashboard',
    montos: 'Show amounts',
    montosAyuda:
      "If you turn it off, the dashboard only sees your account names and how much of this month's income you have already spent.",
    discreto: 'Discreet notifications are on: amounts are not published.',
    sinBuzon: 'This system does not provide the dashboard folder.',
    publicado: (hora: string) => `Published at ${hora}`,
    vincular: 'Link your phone',
    vincularAyuda:
      'Your phone is linked once for the whole suite with the NB Hub QR code (Connections). NB Capital only asks for these permissions:',
    ambitos: {
      'nb.hub/mesh.presence': 'Know whether this computer is online',
      'nb.capital/balances.read': 'See your balances (read only, never money orders)'
    } as Record<string, string>,
    modelos:
      "NB Capital does not use AI models. Dictation is transcribed by NB Hub with the suite's single models folder; only the text arrives here and you always confirm it before saving.",
    fallo: 'Could not change what is published to the dashboard.',
    llaveTitulo: 'Backups encrypted with the Sovereign Key',
    llaveExplicacion:
      'Automatic backups are stored encrypted (.nbbackup) with the NB Capital key, derived from your Sovereign Key. NB Hub hands it over when you link NB Capital, without asking for the phrase; the key lives in the system keyring and NB Hub can verify and restore these backups.',
    llaveSinClave:
      'No key yet. Link NB Capital in NB Hub, or type the 12 or 24-word phrase here as a fallback: NB Capital derives its key and does not keep the phrase.',
    llaveReanudar: 'Encrypt again',
    llaveOlvidar: 'Forget the key',
    llaveActiva: 'Automatic backups are encrypted.',
    llaveInactiva: 'Automatic backups are unencrypted .sqlite files.',
    llaveCampo: 'Sovereign Key phrase',
    llavePoner: 'Use this key',
    llaveQuitar: 'Stop encrypting',
    llaveNoDisponible: 'This build does not include encrypted backups.',
    llaveFallo: 'The phrase is not valid or the system keyring is not available.',
    librosTitulo: 'Book purchases from NB Books',
    librosExplicacion:
      'Books you mark as bought in NB Books come in here as expenses in the “Books” category, each one only once.',
    librosImportados: (n: number) => (n === 1 ? '1 purchase imported' : `${n} purchases imported`),
    sinBooks: 'Install NB Books on this computer to turn it on.',
    compraTitulo: 'Weekly shopping from NB SelfCare',
    compraExplicacion:
      'Shows the estimated cost of your NB SelfCare shopping list here. Read only.',
    compraValor: (total: string, sinPrecio: number) =>
      sinPrecio > 0 ? `${total} estimated (${sinPrecio} without price)` : `${total} estimated`,
    compraMercado: (mes: string) => `You have spent ${mes} on Groceries this month.`,
    sinSelfcare: 'Install NB SelfCare on this computer to turn it on.',
    metasTitulo: 'Savings goals for NB SelfCare',
    metasExplicacion:
      'Shares with NB SelfCare, on this computer, the name, saved percentage and deadline of your goals, without amounts.'
  }
};
