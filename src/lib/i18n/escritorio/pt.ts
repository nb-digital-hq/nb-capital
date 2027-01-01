import type { Forma } from '../forma';
import type { TextosEscritorio } from './es';

export const ptEscritorio: Forma<TextosEscritorio> = {
  comun: {
    noEsDiagnostico:
      'O NB Capital calcula com seus dados para ajudar você a decidir; não é consultoria financeira, tributária nem de investimentos.'
  },
  perfil: {
    cambiarFoto: 'Mudar a foto de perfil',
    cambiarNombre: 'Alterar seu nome'
  },
  ajustes: {
    general: 'Geral',
    bandejaAyuda:
      'Ao fechar a janela, o NB Capital pode continuar na bandeja para que os avisos continuem chegando. Desative para que fechar encerre o aplicativo.',
    hub: 'NB Hub',
    permisos: 'Permissões',
    privacidad: 'Privacidade e rede',
    atajos: 'Atalhos e controles',
    escala: 'Tamanho da interface',
    lenguaje: 'Estilo da interface',
    muestraTexto: 'Aa Bb 123',
    crearCopia: 'Criar uma cópia agora',
    restaurarCopia: 'Restaurar uma cópia',
    cifradaTitulo: 'Esta cópia está cifrada',
    cifradaAyuda:
      'Nenhuma chave do NB Capital a abre. Escreva a frase da Chave Soberana com que foi criada; ela só é usada para abrir esta cópia e não é guardada.',
    cifradaAbrir: 'Abrir a cópia',
    frecuencia: 'Backup automático',
    frecuenciaSub:
      'É salvo na pasta de backups do app. O NB Hub também pode alterá-lo se você permitir.',
    frecuenciaConflicto: 'O NB Hub mudou a frequência logo antes: o valor dele é mostrado.',
    nunca: 'Nunca',
    diaria: 'Diário',
    semanal: 'Semanal',
    mensual: 'Mensal',
    acercaLicencia: 'Licença Apache-2.0. Aplicativo local sem nuvem obrigatória.',
    acercaTerceros:
      'Inclui componentes de código aberto cujas licenças e avisos são distribuídos junto com o aplicativo.'
  },
  lenguajes: {
    // Los mismos nombres que NB Sound, NB Hub y NB Books.
    material: { nombre: 'Tonal', texto: 'Pílulas, tela flutuante e superfícies tonais.' },
    cupertino: { nombre: 'Suave', texto: 'Barra lateral flutuante e cartões agrupados.' },
    fluent: { nombre: 'Nítido', texto: 'Fundo contínuo, traços retos e barra de destaque.' }
  },
  gruposTemas: {
    nb_capital: 'NB Capital',
    nb_hub: 'NB Hub',
    nb_books: 'NB Books',
    nb_sound: 'NB Sound',
    nb_selfcare: 'NB SelfCare',
    nb_vault: 'NB Vault',
    nb_memory: 'NB Memory',
    personal: 'Estilos pessoais'
  },
  atajos: [
    { accion: 'Nova movimentação', teclas: 'Ctrl + K' },
    { accion: 'Tela cheia', teclas: 'F11' },
    { accion: 'Sair da tela cheia ou fechar um painel', teclas: 'Esc' },
    { accion: 'Mover-se entre abas e opções', teclas: '← → ↑ ↓' },
    { accion: 'Ir ao conteúdo', teclas: 'Tab' }
  ],
  permisos: {
    titulo: 'Permissões',
    ayuda:
      'O que o NB Capital precisa do sistema. É verificado automaticamente e, se faltar algo, é pedido daqui com a janela do seu sistema.',
    telefono: 'Seu celular',
    para: 'Que seu celular vinculado chegue a este computador pela sua rede local.',
    estados: {
      abierto: 'Permitido',
      bloqueado: 'Bloqueado pelo firewall',
      sinCortafuegos: 'Permitido',
      desconocido: 'Não é possível verificar'
    },
    comprobando: 'Verificando',
    permitir: 'Permitir',
    pidiendo: 'Aguardando o sistema',
    cortafuegos: (nombre: string) =>
      `Firewall do sistema: ${({ ufw: 'ufw', firewalld: 'firewalld', windows: 'firewall', macos: 'firewall' } as Record<string, string>)[nombre] ?? nombre}.`,
    nadaMas:
      'O NB Capital não usa o microfone, a câmera nem sua localização. Fotos e arquivos só são lidos quando você os escolhe.',
    bloqueadoTitulo: 'O firewall está bloqueando',
    bloqueadoTelefono:
      'Seu celular não consegue chegar a este computador. Permita e o sistema pedirá sua confirmação.'
  },
  hub: {
    gestionadoTitulo: 'Gerenciado no NB Hub',
    gestionadoCopia:
      'O NB Hub protege as cópias de segurança do NB Capital. Seus registros continuam sendo do NB Capital e não mudam.',
    abrirHub: 'Ver a seção NB Hub',
    administradaSub:
      'As atualizações são instaladas pelo NB Hub. Abrir ao iniciar sessão não está disponível nesta cópia, porque cada atualização muda sua localização.',
    independienteSub: 'O NB Capital se atualiza sozinho. Funciona igual com ou sem o NB Hub.',
    descripcion:
      'O NB Hub pode consultar e alterar a frequência dos seus backups, só se você permitir. Ele nunca acessa seus dados financeiros.',
    noDisponible: 'O NB Hub não está conectado agora.',
    solicitud: 'Permitir acesso do NB Hub',
    alcance: (cambiar: boolean, observar: boolean) =>
      `O NB Hub pede para consultar a frequência dos seus backups${cambiar ? ', alterá-la' : ''}${observar ? ' e receber suas mudanças' : ''}. O NB Capital vai lembrar esta permissão neste computador. Você pode revogá-la em Configurações → NB Hub.`,
    permitir: 'Permitir e lembrar',
    recordadas: (n: number) => (n === 1 ? '1 permissão lembrada' : `${n} permissões lembradas`),
    ninguna: 'Não há permissões lembradas.',
    revocadas: 'Há permissões revogadas: essas conexões não podem voltar a entrar.',
    revocar: 'Revogar as permissões',
    efectoRevocar: 'As conexões abertas com essas permissões serão fechadas.',
    permitirSolicitudes: 'Voltar a aceitar pedidos',
    fallo: 'Não foi possível confirmar a permissão do NB Hub.'
  },
  puente: {
    titulo: 'Preços para o NB SelfCare',
    explicacion:
      'Compartilha com o NB SelfCare, neste computador, o último preço por quilo, litro ou unidade dos produtos que você registra no comparador. Só o nome do produto, o preço e a data: nunca contas, lojas, saldos ou movimentações.',
    activo: (n: number) => (n === 1 ? '1 produto compartilhado' : `${n} produtos compartilhados`),
    inactivo: 'Desligado',
    fallo: 'Não foi possível alterar a ponte de preços.'
  },
  suite: {
    titulo: 'Painel do NB Hub',
    explicacion:
      'Publica neste computador seus saldos, o gasto do mês e os próximos vencimentos para os widgets do painel, a Agenda de Vida e a busca do NB Hub. Nunca números de conta, instituições nem movimentações. Desligado de fábrica.',
    publicar: 'Publicar no painel',
    montos: 'Mostrar valores',
    montosAyuda:
      'Se você desligar, o painel só vê os nomes das suas contas e quanto do que entrou neste mês você já gastou.',
    discreto: 'Os avisos discretos estão ativos: os valores não são publicados.',
    sinBuzon: 'Este sistema não oferece a pasta do painel.',
    publicado: (hora: string) => `Publicado às ${hora}`,
    vincular: 'Vincular o celular',
    vincularAyuda:
      'O celular é vinculado uma única vez para toda a suíte com o código QR do NB Hub (Conexões). O NB Capital só pede estas permissões:',
    ambitos: {
      'nb.hub/mesh.presence': 'Saber se o computador está on-line',
      'nb.capital/balances.read': 'Ver seus saldos (somente leitura, nunca ordens de dinheiro)'
    } as Record<string, string>,
    modelos:
      'O NB Capital não usa modelos de IA. O ditado é transcrito pelo NB Hub com a pasta única de modelos da suíte; aqui chega só o texto e você sempre confirma antes de salvar.',
    fallo: 'Não foi possível mudar o que é publicado no painel.',
    llaveTitulo: 'Cópias cifradas com a Chave Soberana',
    llaveExplicacion:
      'As cópias automáticas são guardadas cifradas (.nbbackup) com a chave do NB Capital, derivada da sua Chave Soberana. O NB Hub a entrega ao vincular o NB Capital, sem pedir a frase; a chave fica no chaveiro do sistema e o NB Hub pode verificar e restaurar essas cópias.',
    llaveSinClave:
      'Ainda sem chave. Vincule o NB Capital no NB Hub, ou escreva aqui a frase de 12 ou 24 palavras como alternativa: o NB Capital deriva a sua chave e não guarda a frase.',
    llaveReanudar: 'Voltar a cifrar',
    llaveOlvidar: 'Esquecer a chave',
    llaveActiva: 'As cópias automáticas são cifradas.',
    llaveInactiva: 'As cópias automáticas são arquivos .sqlite sem cifrar.',
    llaveCampo: 'Frase da Chave Soberana',
    llavePoner: 'Usar esta chave',
    llaveQuitar: 'Parar de cifrar',
    llaveNoDisponible: 'Esta compilação não inclui as cópias cifradas.',
    llaveFallo: 'A frase não é válida ou o chaveiro do sistema não está disponível.',
    librosTitulo: 'Compras de livros do NB Books',
    librosExplicacion:
      'Os livros que você marca como comprados no NB Books entram aqui como gastos na categoria «Livros», cada um só uma vez.',
    librosImportados: (n: number) => (n === 1 ? '1 compra importada' : `${n} compras importadas`),
    sinBooks: 'Instale o NB Books neste computador para ativar.',
    compraTitulo: 'Compra da semana do NB SelfCare',
    compraExplicacion:
      'Mostra aqui o custo estimado da sua lista de compras do NB SelfCare. Somente leitura.',
    compraValor: (total: string, sinPrecio: number) =>
      sinPrecio > 0 ? `${total} estimados (${sinPrecio} sem preço)` : `${total} estimados`,
    compraMercado: (mes: string) => `Em Mercado você já gastou ${mes} este mês.`,
    sinSelfcare: 'Instale o NB SelfCare neste computador para ativar.',
    metasTitulo: 'Metas de economia para o NB SelfCare',
    metasExplicacion:
      'Compartilha com o NB SelfCare, neste computador, o nome, a porcentagem economizada e o prazo das suas metas, sem valores.'
  }
};
