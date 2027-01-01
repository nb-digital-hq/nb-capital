import type { Textos } from './es';
export const pt = {
  comun: {
    cerrar: 'Fechar',
    cancelar: 'Cancelar',
    guardar: 'Salvar',
    borrar: 'Excluir',
    cargando: 'Carregando…',
    reintentar: 'Tentar novamente',
    guardado: 'Alterações salvas.',
    eliminarMensaje: 'Esta ação exclui o registro. Deseja continuar?',
    editar: 'Editar',
    archivar: 'Arquivar'
  },
  avisos: {
    region: 'Avisos',
    veces: 'Vezes: {n}',
    regionFallos: 'Problemas',
    cerrar: 'Fechar aviso',
    ventanaNoVisible: 'Não foi possível mostrar a janela.'
  },
  nav: {
    principal: 'Navegação principal',
    panel: 'Painel',
    movimientos: 'Movimentações',
    cuentas: 'Contas e produtos',
    bolsillos: 'Envelopes',
    metas: 'Metas e desejos',
    deudas: 'Dívidas',
    inversiones: 'Investimentos e bens',
    cuaderno: 'O Caderno',
    grupos: 'Gastos compartilhados',
    suscripciones: 'Assinaturas e mercado',
    laboratorio: 'Laboratório',
    wrapped: 'Seu ano',
    perfil: 'Perfil',
    ajustes: 'Configurações',
    tuDinero: 'Seu dinheiro',
    planea: 'Planeje',
    negocio: 'Negócios e pessoas',
    herramientas: 'Ferramentas',
    pantallaCompleta: 'Tela cheia',
    salirPantallaCompleta: 'Sair da tela cheia',
    colapsarLateral: 'Recolher',
    expandirLateral: 'Expandir barra lateral'
  },
  ui: {
    buscarMovimientos: 'Buscar movimentações',
    dictadoHub: 'Rascunho ditado no NB Hub: revise antes de salvar.',
    hayVencimientos: 'Você tem cobranças ou vencimentos nos próximos dias.',
    inicioHub:
      'Em uma cópia administrada pelo NB Hub, abrir ao iniciar a sessão não está disponível: cada atualização muda sua localização.',
    dispositivos: 'Dispositivos',
    dispositivosSub: 'Seu celular vinculado e o que ele compartilha com este computador.',
    irContenido: 'Ir para o conteúdo',
    bienvenida: 'Seu dinheiro em ordem',
    bienvenidaSub: 'Comece pelo essencial. Seus registros ficam neste dispositivo.',
    registroRapido: 'Nova movimentação',
    apariencia: 'Aparência',
    idioma: 'Idioma',
    tipografia: 'Tipografia',
    avisos: 'Lembretes de desktop',
    bandeja: 'Continuar na bandeja ao fechar',
    inicioSistema: 'Abrir ao iniciar sessão',
    copias: 'Cópias de segurança',
    restaurar: 'Restaurar cópia',
    restaurarAviso:
      'A restauração substitui os dados atuais e salva uma cópia anterior. Não combina históricos.',
    copiaPrivada:
      'As cópias contêm seus dados financeiros sem criptografia. Guarde-as em um local protegido.',
    registros: 'Registros',
    origen: 'Origem',
    desktop: 'Desktop',
    mobile: 'Celular',
    permitirRed: 'Permitir conexões autorizadas',
    actualizaciones: 'Atualizações',
    actualizacionesConsentimiento:
      'Permite consultar versões e baixar pacotes assinados do servidor de versões.',
    actualizacionesHub: 'O NB Hub gerencia as atualizações desta cópia.',
    buscarActualizacion: 'Buscar atualização',
    instalarActualizacion: 'Instalar atualização',
    sinActualizacion: 'Nenhuma versão mais recente disponível.',
    acerca: 'Sobre',
    sinTelemetria: 'Sem contas, anúncios ou telemetria.'
  },
  errores: {
    FILE_NOT_FOUND: 'O arquivo escolhido não foi encontrado.',
    PATH_NOT_ALLOWED: 'Esta localização ou preferência não é permitida.',
    STORAGE_FAILURE: 'Não foi possível ler ou salvar os dados.',
    SCHEMA_MISMATCH: 'Estes dados precisam de uma versão compatível mais recente.',
    COMPONENT_UNAVAILABLE: 'Esta função não está disponível nesta instalação.',
    NETWORK_DISABLED: 'As conexões estão desativadas. Você pode revisá-las nas Configurações.',
    CONSENT_REQUIRED: 'Autorize este serviço nas Configurações antes de usá-lo.',
    NETWORK_FAILURE: 'A conexão falhou. Seus registros locais continuam disponíveis.',
    INTEGRITY_MISMATCH: 'A assinatura ou integridade não confere. O download não foi instalado.',
    CANCELLED: 'A operação foi cancelada.',
    INVALID_INPUT: 'Revise os dados: algum valor está fora dos limites permitidos.',
    PASSWORD_REQUIRED: 'O arquivo está protegido com uma senha.',
    NAME_TAKEN: 'Já existe um registro com esse nome.',
    ACCOUNT_IN_USE:
      'Esta conta já tem movimentações: não pode ser excluída nem mudar de moeda. Você pode arquivá-la.',
    CURRENCY_MISMATCH:
      'As duas contas precisam ter a mesma moeda. Para trocar de moeda, registre um ajuste em cada uma.',
    EXCHANGE_RATE_MISSING:
      'Falta a taxa de câmbio entre essas moedas. Digite-a no Laboratório, no conversor de moedas.',
    BACKUP_INVALID: 'O arquivo não é uma cópia compatível do NB Capital.',
    NOT_FOUND: 'O registro não está mais disponível. Atualize a tela.',
    INTERNAL: 'Não foi possível concluir a operação. Tente novamente.'
  },
  app: {
    nombre: 'NB Capital'
  }
} satisfies Textos;
