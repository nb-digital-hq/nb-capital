/**
 * Textos de la conexión con el teléfono y de la revisión de lo sincronizado. Viven
 * aparte del diccionario de arranque porque solo los usan vistas que se cargan
 * bajo demanda.
 */
import type { Forma } from './forma';
import { idioma } from './idioma.svelte';

const es = {
  entidades: {
    perfil: 'Perfil',
    cuenta: 'Cuenta',
    categoria: 'Categoría',
    bolsillo: 'Bolsillo',
    regla_nomina: 'Regla de reparto',
    movimiento: 'Movimiento',
    movimiento_bolsillo: 'Movimiento entre bolsillos',
    meta: 'Meta',
    hito: 'Hito de una meta',
    deseo: 'Deseo',
    deuda: 'Deuda',
    abono_deuda: 'Pago de una deuda',
    cdt: 'CDT',
    inversion: 'Inversión',
    operacion_inversion: 'Operación de inversión',
    activo: 'Activo',
    registro_activo: 'Ingreso o gasto de un activo',
    cliente: 'Cliente de El Cuaderno',
    acuerdo: 'Préstamo o venta',
    abono: 'Abono recibido',
    grupo: 'Grupo de gastos',
    integrante: 'Integrante de un grupo',
    gasto_grupal: 'Gasto compartido',
    parte: 'Parte de un gasto',
    suscripcion: 'Suscripción',
    producto: 'Producto del mercado',
    precio: 'Precio anotado',
    tasa: 'Tasa de cambio',
    decision_futura: 'Decisión de Tu futuro',
    supuestos_futuro: 'Supuestos de Tu futuro',
    cierre_mes: 'Cierre de un mes',
    aviso_revisado: 'Aviso ya revisado',
    negocio: 'Datos del negocio',
    articulo: 'Artículo del mostrador',
    entrada_mercancia: 'Entrada de mercancía',
    venta: 'Venta',
    articulo_vendido: 'Artículo vendido',
    caja_dia: 'Cierre de caja'
  },
  enlace: {
    titulo: 'Teléfono',
    sub: 'Conecta NB Capital Mobile para ver aquí todo lo que registras en el teléfono.',
    explicacion:
      'El teléfono y este equipo se sincronizan por tu red local, cifrados y sin nube ni cuentas. Puedes desconectarlo cuando quieras; cada equipo sigue funcionando por su cuenta.',
    activo: 'Conexión activa en {direccion}',
    inactivo: 'Conexión detenida',
    vincular: 'Vincular un teléfono',
    sinLlavero:
      'Para vincular un teléfono hace falta el llavero de contraseñas del sistema (como GNOME Keyring o KWallet), abierto. NB Capital guarda ahí la clave de la conexión y nunca en un archivo.',
    qrAyuda:
      'En el teléfono: Ajustes > NB Hub > Vincular con el PC. El código vale cinco minutos y una sola vez.',
    sinCamara: '¿El teléfono no puede usar la cámara? Usa el código en texto',
    codigoTexto: 'Código de vinculación en texto',
    copiarCodigo: 'Copiar código',
    qrRotulo: 'Código QR para vincular el teléfono',
    telefonos: 'Teléfonos vinculados',
    sinTelefonos: 'Todavía no hay teléfonos vinculados.',
    telefonosEnPausa: 'Enciende la conexión para ver los teléfonos vinculados.',
    telefono: 'Teléfono {alias}',
    ultima: 'Última sincronización: {cuando}',
    nunca: 'Aún sin sincronizar',
    revocar: 'Desvincular',
    revocarConfirmar:
      'El teléfono dejará de sincronizar con este equipo. Sus datos ya recibidos se conservan.',
    registros: '{n} registros compartidos',
    revisar: 'Cambios por revisar',
    revisarAyuda:
      'El teléfono y este equipo cambiaron el mismo registro. Elige qué versión conservar; la otra no se pierde hasta que decidas.',
    sinConflictos: 'No hay cambios por revisar.',
    campo: 'Dato',
    esteEquipo: 'Este equipo',
    enTelefono: 'Teléfono',
    borradoAqui: 'Borrado en este equipo',
    borradoTelefono: 'Borrado en el teléfono',
    usarEste: 'Conservar el de este equipo',
    usarTelefono: 'Usar el del teléfono',
    alDia: 'Al día',
    porRevisar: '{n} por revisar'
  }
} as const;

const en: Forma<typeof es> = {
  entidades: {
    perfil: 'Profile',
    cuenta: 'Account',
    categoria: 'Category',
    bolsillo: 'Envelope',
    regla_nomina: 'Split rule',
    movimiento: 'Transaction',
    movimiento_bolsillo: 'Envelope transfer',
    meta: 'Goal',
    hito: 'Goal milestone',
    deseo: 'Wish',
    deuda: 'Debt',
    abono_deuda: 'Debt payment',
    cdt: 'Term deposit',
    inversion: 'Investment',
    operacion_inversion: 'Investment trade',
    activo: 'Asset',
    registro_activo: 'Asset income or expense',
    cliente: 'Notebook client',
    acuerdo: 'Loan or sale',
    abono: 'Payment received',
    grupo: 'Expense group',
    integrante: 'Group member',
    gasto_grupal: 'Shared expense',
    parte: 'Expense share',
    suscripcion: 'Subscription',
    producto: 'Market product',
    precio: 'Recorded price',
    tasa: 'Exchange rate',
    decision_futura: 'Your future decision',
    supuestos_futuro: 'Your future assumptions',
    cierre_mes: 'Month close',
    aviso_revisado: 'Reviewed notice',
    negocio: 'Business details',
    articulo: 'Counter item',
    entrada_mercancia: 'Stock entry',
    venta: 'Sale',
    articulo_vendido: 'Item sold',
    caja_dia: 'Till close'
  },
  enlace: {
    titulo: 'Phone',
    sub: 'Connect NB Capital Mobile to see everything you log on your phone here.',
    explicacion:
      'Your phone and this computer sync over your local network, encrypted, with no cloud or accounts. You can disconnect at any time; each device keeps working on its own.',
    activo: 'Connection active at {direccion}',
    inactivo: 'Connection stopped',
    vincular: 'Link a phone',
    sinLlavero:
      'Linking a phone needs the system password keyring (such as GNOME Keyring or KWallet), unlocked. NB Capital keeps the connection key there and never in a file.',
    qrAyuda:
      'On the phone: Settings > NB Hub > Link with your computer. The code is valid for five minutes and one use.',
    sinCamara: 'Phone camera unavailable? Use the text code',
    codigoTexto: 'Linking code as text',
    copiarCodigo: 'Copy code',
    qrRotulo: 'QR code to link the phone',
    telefonos: 'Linked phones',
    sinTelefonos: 'No phones linked yet.',
    telefonosEnPausa: 'Turn on the connection to see your linked phones.',
    telefono: 'Phone {alias}',
    ultima: 'Last synced: {cuando}',
    nunca: 'Not synced yet',
    revocar: 'Unlink',
    revocarConfirmar:
      'The phone will stop syncing with this computer. Data already received is kept.',
    registros: '{n} shared records',
    revisar: 'Changes to review',
    revisarAyuda:
      'Your phone and this computer changed the same record. Choose which version to keep; the other one is not lost until you decide.',
    sinConflictos: 'Nothing to review.',
    campo: 'Field',
    esteEquipo: 'This computer',
    enTelefono: 'Phone',
    borradoAqui: 'Deleted on this computer',
    borradoTelefono: 'Deleted on the phone',
    usarEste: 'Keep this computer’s version',
    usarTelefono: 'Use the phone’s version',
    alDia: 'Up to date',
    porRevisar: '{n} to review'
  }
};

const pt: Forma<typeof es> = {
  entidades: {
    perfil: 'Perfil',
    cuenta: 'Conta',
    categoria: 'Categoria',
    bolsillo: 'Envelope',
    regla_nomina: 'Regra de distribuição',
    movimiento: 'Movimentação',
    movimiento_bolsillo: 'Movimentação entre envelopes',
    meta: 'Meta',
    hito: 'Marco de uma meta',
    deseo: 'Desejo',
    deuda: 'Dívida',
    abono_deuda: 'Pagamento de dívida',
    cdt: 'CDB',
    inversion: 'Investimento',
    operacion_inversion: 'Operação de investimento',
    activo: 'Bem',
    registro_activo: 'Receita ou despesa de um bem',
    cliente: 'Cliente do Caderno',
    acuerdo: 'Empréstimo ou venda',
    abono: 'Pagamento recebido',
    grupo: 'Grupo de gastos',
    integrante: 'Participante de um grupo',
    gasto_grupal: 'Gasto compartilhado',
    parte: 'Parte de um gasto',
    suscripcion: 'Assinatura',
    producto: 'Produto do mercado',
    precio: 'Preço anotado',
    tasa: 'Taxa de câmbio',
    decision_futura: 'Decisão de Seu futuro',
    supuestos_futuro: 'Suposições de Seu futuro',
    cierre_mes: 'Fechamento de um mês',
    aviso_revisado: 'Aviso já revisado',
    negocio: 'Dados do negócio',
    articulo: 'Item do balcão',
    entrada_mercancia: 'Entrada de mercadoria',
    venta: 'Venda',
    articulo_vendido: 'Item vendido',
    caja_dia: 'Fechamento de caixa'
  },
  enlace: {
    titulo: 'Celular',
    sub: 'Conecte o NB Capital Mobile para ver aqui tudo o que você registra no celular.',
    explicacion:
      'O celular e este computador sincronizam pela sua rede local, criptografados, sem nuvem nem contas. Você pode desconectar quando quiser; cada aparelho continua funcionando sozinho.',
    activo: 'Conexão ativa em {direccion}',
    inactivo: 'Conexão parada',
    vincular: 'Vincular um celular',
    sinLlavero:
      'Para vincular um celular é preciso ter o chaveiro de senhas do sistema (como GNOME Keyring ou KWallet) desbloqueado. O NB Capital guarda ali a chave da conexão e nunca em um arquivo.',
    qrAyuda:
      'No celular: Ajustes > NB Hub > Vincular com o computador. O código vale cinco minutos e um único uso.',
    sinCamara: 'O celular não pode usar a câmera? Use o código em texto',
    codigoTexto: 'Código de vinculação em texto',
    copiarCodigo: 'Copiar código',
    qrRotulo: 'Código QR para vincular o celular',
    telefonos: 'Celulares vinculados',
    sinTelefonos: 'Ainda não há celulares vinculados.',
    telefonosEnPausa: 'Ative a conexão para ver os celulares vinculados.',
    telefono: 'Celular {alias}',
    ultima: 'Última sincronização: {cuando}',
    nunca: 'Ainda não sincronizado',
    revocar: 'Desvincular',
    revocarConfirmar:
      'O celular deixará de sincronizar com este computador. Os dados já recebidos são mantidos.',
    registros: '{n} registros compartilhados',
    revisar: 'Alterações para revisar',
    revisarAyuda:
      'O celular e este computador alteraram o mesmo registro. Escolha qual versão manter; a outra não se perde até você decidir.',
    sinConflictos: 'Nada para revisar.',
    campo: 'Dado',
    esteEquipo: 'Este computador',
    enTelefono: 'Celular',
    borradoAqui: 'Apagado neste computador',
    borradoTelefono: 'Apagado no celular',
    usarEste: 'Manter a deste computador',
    usarTelefono: 'Usar a do celular',
    alDia: 'Em dia',
    porRevisar: '{n} para revisar'
  }
};

export const DICCIONARIOS = { es, en, pt } as const;

/** Textos en el idioma activo; dentro de `$derived` siguen los cambios de idioma. */
export function textosExtra(): Forma<typeof es> {
  return DICCIONARIOS[idioma() as keyof typeof DICCIONARIOS] ?? es;
}
