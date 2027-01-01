/**
 * Datos de demostración realistas para las capturas y los recorridos visuales.
 *
 * Solo trabaja sobre la carpeta aislada de QA que devuelve `verificarAislamiento()`.
 * Todo es sintético: la persona de demostración de la suite (Nathan Blackwood), con
 * seis meses de ingresos y gastos en pesos colombianos, bolsillos con reglas de
 * nómina, metas con hitos, deseos, deudas, una tarjeta, un CDT, un pequeño
 * portafolio, un apartamento en arriendo, clientes de El Cuaderno, un viaje
 * compartido, suscripciones y precios del mercado.
 *
 * Todo pasa por el puente para que la aplicación lo valide como lo haría con una
 * persona; las fechas pasadas se escriben explícitamente en cada movimiento.
 */
import { esperar } from './inspector.mjs';

export const NOMBRE_DEMO = 'Nathan Blackwood';

const dosDigitos = (n) => String(n).padStart(2, '0');
export function claveDia(fecha) {
  return `${fecha.getFullYear()}-${dosDigitos(fecha.getMonth() + 1)}-${dosDigitos(fecha.getDate())}`;
}
function haceDias(n) {
  const d = new Date();
  d.setDate(d.getDate() - n);
  return claveDia(d);
}
function enDias(n) {
  return haceDias(-n);
}
/** Ruido determinista: las capturas salen iguales en cada ejecución. */
function ruido(semilla) {
  const x = Math.sin(semilla * 12.9898) * 43758.5453;
  return x - Math.floor(x) - 0.5;
}
const pesos = (n) => Math.round(n) * 100;

/** Las respuestas de la bienvenida: lo mismo que escribiría una persona. */
export const BIENVENIDA_DEMO = {
  nombre: NOMBRE_DEMO,
  moneda: 'COP',
  pais: 'CO',
  diasDePago: [15, 30],
  cuentas: [
    cuenta('Cuenta de nómina', 'bank', 'Banco Andino', 2_350_000, { ultimosCuatro: '4821' }),
    cuenta('Efectivo', 'cash', null, 180_000),
    cuenta('Ahorros', 'savings', 'Banco Andino', 6_400_000),
    cuenta('Tarjeta Platino', 'credit_card', 'Banco Andino', 0, {
      cupoMinor: pesos(8_000_000),
      diaCorte: 25,
      diaPago: 10,
      tasaEaBp: 2_890,
      cuotaManejoMinor: pesos(32_900),
      ultimosCuatro: '9034'
    }),
    cuenta('Billetera digital', 'digital_wallet', null, 95_000)
  ]
};

function cuenta(nombre, tipo, entidad, saldo, extra = {}) {
  return {
    nombre,
    tipo,
    entidad,
    moneda: 'COP',
    saldoInicialMinor: pesos(saldo),
    cupoMinor: null,
    diaCorte: null,
    diaPago: null,
    tasaEaBp: null,
    cuotaManejoMinor: null,
    ultimosCuatro: null,
    enPatrimonio: true,
    ...extra
  };
}

/**
 * Siembra la demostración completa. `invocar(comando, argumentos)` llama al puente
 * de la aplicación aislada y devuelve su resultado.
 */
export async function sembrar({ invocar }) {
  const cuentas = await invocar('cuentas_listar', { conArchivadas: false });
  const id = (nombre) => cuentas.find((c) => c.nombre === nombre).id;
  const nomina = id('Cuenta de nómina');
  const efectivo = id('Efectivo');
  const ahorros = id('Ahorros');
  const tarjeta = id('Tarjeta Platino');
  const billetera = id('Billetera digital');

  const categorias = await invocar('categorias_listar', {});
  const cat = (clave) => categorias.find((c) => c.clave === clave)?.id ?? null;

  // Bolsillos y reglas de reparto de la nómina.
  const bolsillo = async (nombre, tipo, meta, icono, acumula = true) =>
    invocar('bolsillo_crear', {
      bolsillo: { nombre, tipo, metaMensualMinor: pesos(meta), icono, acumula }
    });
  const mercado = await bolsillo('Mercado', 'spending', 900_000, 'carrito', false);
  const hogar = await bolsillo('Hogar y servicios', 'spending', 1_450_000, 'casa', false);
  const transporte = await bolsillo('Transporte', 'spending', 380_000, 'carro', false);
  const salidas = await bolsillo('Salidas', 'spending', 300_000, 'boleto', false);
  const emergencias = await bolsillo('Fondo de emergencia', 'emergency', 500_000, 'billetera');
  const viaje = await bolsillo('Viaje a Cartagena', 'goal', 350_000, 'metas');
  await invocar('bolsillos_guardar_reglas', {
    reglas: [
      { bolsillo: hogar, modo: 'fixed', valor: pesos(1_450_000) },
      { bolsillo: mercado, modo: 'fixed', valor: pesos(900_000) },
      { bolsillo: transporte, modo: 'fixed', valor: pesos(380_000) },
      { bolsillo: emergencias, modo: 'percent', valor: 1_500 },
      { bolsillo: viaje, modo: 'percent', valor: 1_000 },
      { bolsillo: salidas, modo: 'remainder', valor: 0 }
    ]
  });

  // Seis meses de movimientos con un patrón visible.
  const mover = (m) =>
    invocar('movimiento_crear', {
      movimiento: {
        comercio: null,
        categoria: null,
        bolsillo: null,
        contrapartida: null,
        cuotas: null,
        notas: null,
        pendiente: null,
        ...m
      }
    });
  let semilla = 1;
  for (let mes = 5; mes >= 0; mes--) {
    const base = mes * 30;
    for (const dia of [15, 0]) {
      const n = base + dia;
      if (n < 1) continue;
      await mover({
        cuenta: nomina,
        tipo: 'income',
        montoMinor: pesos(3_250_000),
        fecha: haceDias(n),
        descripcion: 'Nómina',
        comercio: 'Empresa Demo SAS',
        categoria: cat('salary')
      });
      await invocar('bolsillos_distribuir', { total: pesos(3_250_000) });
    }
    if (mes % 2 === 0 && base + 9 >= 1) {
      await mover({
        cuenta: nomina,
        tipo: 'income',
        montoMinor: pesos(1_200_000),
        fecha: haceDias(base + 9),
        descripcion: 'Arriendo apartamento',
        comercio: 'Inquilino',
        categoria: cat('other_in')
      });
    }
    const gastos = [
      [1, nomina, 1_150_000, 'Arriendo', 'Inmobiliaria Centro', 'housing', hogar],
      [3, nomina, 186_000, 'Energía', 'Empresa de Energía', 'utilities', hogar],
      [4, nomina, 92_000, 'Agua', 'Acueducto', 'utilities', hogar],
      [5, billetera, 79_900, 'Internet hogar', 'Fibra Total', 'internet', hogar],
      [2, tarjeta, 312_000, 'Mercado quincenal', 'Supermercado La Cosecha', 'groceries', mercado],
      [16, tarjeta, 287_000, 'Mercado quincenal', 'Supermercado La Cosecha', 'groceries', mercado],
      [9, efectivo, 64_000, 'Plaza de mercado', 'Plaza', 'groceries', mercado],
      [6, billetera, 120_000, 'Gasolina', 'Estación Norte', 'vehicle', transporte],
      [20, billetera, 118_000, 'Gasolina', 'Estación Norte', 'vehicle', transporte],
      [12, tarjeta, 96_000, 'Cena', 'Restaurante Brasa', 'restaurants', salidas],
      [23, tarjeta, 54_000, 'Cine', 'Cine Plaza', 'leisure', salidas],
      [26, efectivo, 38_000, 'Farmacia', 'Droguería', 'health', null]
    ];
    for (const [dia, c, monto, descripcion, comercio, categoria, b] of gastos) {
      const n = base + dia;
      if (n < 1) continue;
      const variacion = 1 + ruido(semilla++) * 0.18 + (5 - mes) * 0.012;
      await mover({
        cuenta: c,
        tipo: 'expense',
        montoMinor: pesos(Math.round((monto * variacion) / 100) * 100),
        fecha: haceDias(n),
        descripcion,
        comercio,
        categoria: cat(categoria),
        bolsillo: b
      });
    }
    // Una fuga invisible: un cobro pequeño que se repite.
    for (const dia of [7, 14, 21, 28]) {
      const n = base + dia;
      if (n < 1) continue;
      await mover({
        cuenta: billetera,
        tipo: 'expense',
        montoMinor: pesos(6_900),
        fecha: haceDias(n),
        descripcion: 'Café de la oficina',
        comercio: 'Café Origen',
        categoria: cat('restaurants')
      });
    }
    if (base + 18 >= 1) {
      await mover({
        cuenta: nomina,
        tipo: 'transfer',
        montoMinor: pesos(400_000),
        fecha: haceDias(base + 18),
        descripcion: 'Ahorro del mes',
        contrapartida: ahorros
      });
    }
    // Recargas de efectivo y de la billetera, como haría cualquier persona.
    for (const [dia, hacia, monto, descripcion] of [
      [1, billetera, 450_000, 'Recarga de la billetera'],
      [2, efectivo, 150_000, 'Retiro en cajero']
    ]) {
      if (base + dia < 1) continue;
      await mover({
        cuenta: nomina,
        tipo: 'transfer',
        montoMinor: pesos(monto),
        fecha: haceDias(base + dia),
        descripcion,
        contrapartida: hacia
      });
    }
  }
  // Una compra a cuotas y un cobro duplicado reciente.
  await mover({
    cuenta: tarjeta,
    tipo: 'expense',
    montoMinor: pesos(1_890_000),
    fecha: haceDias(24),
    descripcion: 'Portátil',
    comercio: 'Tienda Tecno',
    categoria: cat('other_out'),
    cuotas: 12
  });
  for (let i = 0; i < 2; i++) {
    await mover({
      cuenta: tarjeta,
      tipo: 'expense',
      montoMinor: pesos(44_900),
      fecha: haceDias(3),
      descripcion: 'Streaming',
      comercio: 'StreamPlus',
      categoria: cat('subscriptions')
    });
  }
  await invocar('bolsillos_mover', {
    desde: null,
    hacia: emergencias,
    monto: pesos(2_600_000),
    nota: 'Colchón inicial'
  });

  // Metas, hitos y deseos.
  const meta = async (titulo, historia, objetivo, dias, b, escena = null, ritmo = 'monthly') =>
    invocar('meta_crear', {
      meta: {
        titulo,
        historia,
        objetivoMinor: pesos(objetivo),
        moneda: 'COP',
        fechaLimite: dias ? enDias(dias) : null,
        bolsillo: b,
        ritmo,
        foto: null,
        escena
      }
    });
  const cartagena = await meta(
    'Viaje a Cartagena',
    'Una semana con la familia en vacaciones de mitad de año.',
    4_800_000,
    190,
    viaje,
    'travel'
  );
  await invocar('hito_crear', {
    meta: cartagena,
    titulo: 'Tiquetes',
    monto: pesos(1_600_000),
    fecha: enDias(60)
  });
  await invocar('hito_crear', {
    meta: cartagena,
    titulo: 'Hotel',
    monto: pesos(2_200_000),
    fecha: enDias(120)
  });
  await meta('Fondo de seis meses', 'Dormir tranquilo si algo pasa.', 18_000_000, 540, emergencias, 'rainy');
  await meta('Cuota inicial de vivienda', 'Dejar de pagar arriendo.', 60_000_000, 1460, null, 'home');
  await meta('Curso de inglés', null, 2_400_000, 120, null, 'study', 'weekly');
  for (const [titulo, precio, prioridad, nivel, dias] of [
    ['Silla ergonómica', 890_000, 1, 'need', 45],
    ['Audífonos inalámbricos', 420_000, 2, 'want', 30],
    ['Bicicleta', 2_300_000, 3, 'want', 150],
    ['Consola de videojuegos', 2_900_000, 3, 'want', null]
  ]) {
    await invocar('deseo_crear', {
      deseo: {
        titulo,
        precioMinor: pesos(precio),
        moneda: 'COP',
        prioridad,
        nivel,
        bolsillo: null,
        paraCuando: dias ? enDias(dias) : null
      }
    });
  }

  // Deudas: la tarjeta la calcula su cuenta; estas son préstamos aparte.
  const deuda = async (nombre, acreedor, tipo, inicial, saldo, tasa, cuota, dia, plazo, inicio) =>
    invocar('deuda_crear', {
      deuda: {
        nombre,
        acreedor,
        tipo,
        capitalInicialMinor: pesos(inicial),
        saldoMinor: pesos(saldo),
        moneda: 'COP',
        tasaEaBp: tasa,
        cuotaMinimaMinor: pesos(cuota),
        diaPago: dia,
        plazoMeses: plazo,
        inicio: haceDias(inicio),
        cuenta: null
      }
    });
  const libre = await deuda(
    'Crédito de libre inversión',
    'Banco Andino',
    'loan',
    15_000_000,
    11_420_000,
    2_140,
    520_000,
    5,
    36,
    330
  );
  await deuda(
    'Crédito del carro',
    'Financiera Ruta',
    'vehicle',
    32_000_000,
    24_800_000,
    1_690,
    890_000,
    12,
    60,
    600
  );
  await deuda(
    'Préstamo de mi hermana',
    'Familia',
    'personal',
    1_500_000,
    900_000,
    0,
    150_000,
    28,
    null,
    120
  );
  await invocar('deuda_abonar', {
    deuda: libre,
    monto: pesos(520_000),
    extra: pesos(200_000),
    fecha: haceDias(14),
    cuenta: nomina
  });

  await invocar('cdt_crear', {
    cdt: {
      entidad: 'Banco Andino',
      capitalMinor: pesos(10_000_000),
      moneda: 'COP',
      tasaEaBp: 1_050,
      plazoDias: 180,
      retencionBp: 400,
      apertura: haceDias(160),
      renovacionAutomatica: false
    }
  });

  // Portafolio con precios manuales (sin red) y un apartamento en arriendo.
  const inversion = async (simbolo, nombre, tipo, moneda) =>
    invocar('inversion_crear', {
      inversion: { simbolo, nombre, tipo, moneda, cotizacionEnLinea: false }
    });
  // Cantidades y precios viajan como texto decimal; el runtime los guarda en decimal fijo.
  const operar = (inv, lado, cantidad, precio, dias, comisionMinor = 0) =>
    invocar('inversion_operar', {
      operacion: {
        inversion: inv,
        lado,
        cantidad: String(cantidad),
        precio: String(precio),
        comisionMinor,
        fecha: haceDias(dias),
        nota: null
      }
    });
  const fijarPrecio = (id, precio) => invocar('inversion_fijar_precio', { id, precio });
  const fondo = await inversion('ANDX', 'Fondo Índice Andino', 'etf', 'USD');
  await operar(fondo, 'buy', 2, 455.2, 170, 150);
  await operar(fondo, 'buy', 1.5, 492.8, 60);
  await fijarPrecio(fondo, '521.4');
  const lumen = await inversion('LUMEN', 'Lumen', 'crypto', 'USD');
  await operar(lumen, 'buy', 0.012, 61_500, 140);
  await fijarPrecio(lumen, '68900');
  // Una cripto de fracciones de centavo: el precio conserva sus ocho decimales.
  const grano = await inversion('GRANO', 'Grano', 'crypto', 'USD');
  await operar(grano, 'buy', '12500000', '0.0000071', 90);
  await fijarPrecio(grano, '0.0000098');
  const cafetal = await inversion('CAFETAL', 'Cafetales del Sur', 'stock', 'COP');
  await operar(cafetal, 'buy', 40, 34_200, 200);
  await operar(cafetal, 'sell', 10, 38_900, 30);
  await operar(cafetal, 'dividend', 1, 42_000, 20);
  await fijarPrecio(cafetal, '37450');
  await invocar('tasa_fijar', { moneda: 'USD', base: 'COP', tasa: 4_050 });
  await invocar('tasa_fijar', { moneda: 'EUR', base: 'COP', tasa: 4_420 });

  const apto = await invocar('activo_crear', {
    activo: {
      nombre: 'Apartamento Laureles',
      tipo: 'property',
      valorMinor: pesos(240_000_000),
      moneda: 'COP',
      adquirido: '2019-06-01',
      notas: null,
      enArriendo: true
    }
  });
  for (let mes = 0; mes < 6; mes++) {
    await invocar('activo_registrar', {
      activo: apto,
      tipo: 'income',
      monto: pesos(1_200_000),
      fecha: haceDias(mes * 30 + 9),
      nota: null
    });
  }
  await invocar('activo_registrar', {
    activo: apto,
    tipo: 'fee',
    monto: pesos(210_000),
    fecha: haceDias(40),
    nota: 'Administración'
  });
  await invocar('activo_registrar', {
    activo: apto,
    tipo: 'tax',
    monto: pesos(1_150_000),
    fecha: haceDias(100),
    nota: 'Predial'
  });
  await invocar('activo_crear', {
    activo: {
      nombre: 'Carro',
      tipo: 'vehicle',
      valorMinor: pesos(48_000_000),
      moneda: 'COP',
      adquirido: '2023-02-10',
      notas: null,
      enArriendo: false
    }
  });

  // El Cuaderno.
  const cliente = (nombre, telefono) =>
    invocar('cuaderno_cliente_crear', { cliente: { nombre, telefono, notas: null } });
  const acuerdo = (c, tipo, descripcion, total, interes, cuotas, cada, inicio) =>
    invocar('cuaderno_acuerdo_crear', {
      acuerdo: {
        cliente: c,
        tipo,
        descripcion,
        totalMinor: pesos(total),
        moneda: 'COP',
        interesBp: interes,
        cuotas,
        cadaDias: cada,
        inicio: haceDias(inicio)
      }
    });
  const marta = await cliente('Marta Ríos', '300 555 0101');
  const venta = await acuerdo(marta, 'sale', 'Nevera de segunda', 1_200_000, 1_000, 6, 30, 100);
  await invocar('cuaderno_abonar', {
    acuerdo: venta,
    monto: pesos(220_000),
    fecha: haceDias(70),
    nota: null
  });
  await invocar('cuaderno_abonar', {
    acuerdo: venta,
    monto: pesos(220_000),
    fecha: haceDias(40),
    nota: null
  });
  const jorge = await cliente('Jorge Peña', '301 555 0202');
  const prestamo = await acuerdo(jorge, 'loan', 'Préstamo para el taller', 800_000, 0, 8, 15, 75);
  await invocar('cuaderno_abonar', {
    acuerdo: prestamo,
    monto: pesos(300_000),
    fecha: haceDias(45),
    nota: 'Pagó dos cuotas'
  });
  const lucia = await cliente('Lucía Gómez', null);
  await acuerdo(lucia, 'sale', 'Celular', 650_000, 500, 4, 30, 10);

  // Gastos compartidos.
  const grupo = await invocar('grupo_crear', {
    grupo: {
      nombre: 'Paseo a Guatapé',
      moneda: 'COP',
      tipo: 'trip',
      integrantes: ['Ana', 'Camilo', 'Sofía']
    }
  });
  const integrantes = (await invocar('grupos_listar', {})).find((g) => g.id === grupo).integrantes;
  const persona = (nombre) => integrantes.find((i) => i.nombre === nombre).id;
  const yo = integrantes.find((i) => i.soyYo)?.id ?? integrantes[0].id;
  const todos = integrantes.map((i) => i.id);
  const gasto = (pagador, descripcion, monto, dias) =>
    invocar('grupo_gastar', {
      gasto: {
        grupo,
        pagador,
        descripcion,
        montoMinor: pesos(monto),
        fecha: haceDias(dias),
        partes: [],
        entre: todos
      }
    });
  await gasto(yo, 'Cabaña dos noches', 960_000, 12);
  await gasto(persona('Ana'), 'Mercado del paseo', 248_000, 12);
  await gasto(persona('Camilo'), 'Gasolina y peajes', 186_000, 11);
  await gasto(persona('Sofía'), 'Lancha', 160_000, 11);

  // Suscripciones y mercado.
  const suscripcion = (nombre, monto, ciclo, dias, prueba = null, c = tarjeta) =>
    invocar('suscripcion_crear', {
      suscripcion: {
        nombre,
        montoMinor: pesos(monto),
        moneda: 'COP',
        ciclo,
        proximoCobro: enDias(dias),
        finPrueba: prueba === null ? null : enDias(prueba),
        cuenta: c,
        categoria: cat('subscriptions'),
        avisarDiasAntes: 3
      }
    });
  await suscripcion('StreamPlus', 44_900, 'monthly', 4);
  await suscripcion('Música Libre', 16_900, 'monthly', 11);
  await suscripcion('Nube de fotos', 9_900, 'monthly', 19, null, billetera);
  await suscripcion('Gimnasio', 119_000, 'monthly', 2, null, nomina);
  await suscripcion('Diseño Pro', 89_000, 'monthly', 6, 5);
  await suscripcion('Antivirus', 149_000, 'yearly', 140);

  const precio = (producto, nombre, unidad, tienda, valor, cantidad, dias) =>
    invocar('mercado_registrar', {
      precio: {
        producto,
        nombre,
        marca: null,
        unidad,
        codigo: null,
        tienda,
        precioMinor: pesos(valor),
        moneda: 'COP',
        cantidad,
        fecha: haceDias(dias)
      }
    });
  const cafe = await precio(null, 'Café molido', 'g', 'Supermercado La Cosecha', 18_900, 500, 120);
  await precio(cafe, null, null, 'Supermercado La Cosecha', 21_400, 500, 30);
  await precio(cafe, null, null, 'Tienda Barrio', 12_500, 250, 20);
  await precio(cafe, null, null, 'Mayorista', 38_900, 1000, 10);
  const aceite = await precio(null, 'Aceite', 'ml', 'Supermercado La Cosecha', 15_900, 1000, 90);
  await precio(aceite, null, null, 'Mayorista', 42_000, 3000, 15);
  const huevos = await precio(null, 'Huevos', 'unit', 'Plaza', 16_500, 30, 60);
  await precio(huevos, null, null, 'Supermercado La Cosecha', 19_800, 30, 7);

  // Tu futuro: un plan con carro y otro con casa.
  const mesEn = (n) => enDias(30 * n).slice(0, 7);
  const decision = (datos) =>
    invocar('futuro_guardar_decision', {
      decision: {
        id: null,
        plan: 1,
        titulo: null,
        meses: 0,
        precioMinor: 0,
        inicialMinor: 0,
        tasaEaBp: 0,
        mensualMinor: 0,
        unicoMinor: 0,
        ingresoMinor: 0,
        parteBp: 0,
        deuda: null,
        activa: true,
        ...datos
      }
    });
  await decision({
    tipo: 'purchase',
    plantilla: 'car',
    empieza: mesEn(8),
    meses: 48,
    precioMinor: pesos(52_000_000),
    inicialMinor: pesos(12_000_000),
    tasaEaBp: 1_750,
    mensualMinor: pesos(350_000)
  });
  await decision({ tipo: 'job', plantilla: 'job', empieza: mesEn(4), ingresoMinor: pesos(9_200_000) });
  await decision({
    plan: 2,
    tipo: 'expense',
    plantilla: 'trip',
    empieza: mesEn(6),
    meses: 0,
    unicoMinor: pesos(4_800_000)
  });

  // El Mostrador: una tienda pequeña de repostería.
  await invocar('mostrador_guardar_negocio', {
    negocio: { nombre: 'Dulce Nube', contacto: '300 555 0147', logo: null, cuenta: billetera }
  });
  const articulo = (nombre, precio, costo, icono, iniciales = null, avisarEn = 3) =>
    invocar('mostrador_crear_articulo', {
      articulo: {
        nombre,
        precioMinor: pesos(precio),
        costoMinor: costo === null ? null : pesos(costo),
        conExistencias: iniciales !== null,
        avisarEn,
        foto: null,
        icono,
        iniciales: iniciales ?? 0
      }
    });
  const torta = await articulo('Torta de zanahoria', 58_000, 27_000, 'regalo', 6);
  const galletas = await articulo('Galletas x 6', 14_000, 5_200, 'cubiertos', 24, 6);
  const brownie = await articulo('Brownie', 6_500, 2_400, 'cubiertos', 30, 8);
  const cafeListo = await articulo('Café', 4_000, 1_100, 'corazon');
  await articulo('Domicilio', 7_000, null, 'bus');
  const vender = (lineas, metodo, extra = {}) =>
    invocar('mostrador_registrar_venta', {
      venta: {
        lineas: lineas.map(([id, nombre, cantidad, precio]) => ({
          articulo: id,
          nombre,
          cantidad,
          precioMinor: pesos(precio)
        })),
        descuentoMinor: 0,
        metodo,
        cuenta: metodo === 'credit' ? null : billetera,
        cliente: null,
        cuotas: 1,
        cadaDias: 30,
        nota: null,
        ...extra
      }
    });
  await vender([[brownie, 'Brownie', 4, 6_500], [cafeListo, 'Café', 4, 4_000]], 'cash');
  await vender([[torta, 'Torta de zanahoria', 1, 58_000]], 'transfer');
  await vender([[galletas, 'Galletas x 6', 3, 14_000]], 'card', { descuentoMinor: pesos(2_000) });
  await vender([[torta, 'Torta de zanahoria', 2, 58_000]], 'credit', { cliente: marta, cuotas: 2 });
  await vender([[brownie, 'Brownie', 20, 6_500]], 'cash');

  await esperar(200);
}
