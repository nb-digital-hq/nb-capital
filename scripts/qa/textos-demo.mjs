/**
 * Lo que «escribió» la persona de demostración, en los tres idiomas. La app no traduce los
 * datos de nadie: aquí se cambian en la base sintética para que cada captura se lea entera
 * en su idioma. Los nombres de lugares, personas y marcas inventadas se quedan como están.
 */
import { join } from 'node:path';
import { DatabaseSync } from 'node:sqlite';

const IDIOMAS = ['es', 'en', 'pt'];
/** Español, inglés y portugués. */
const TEXTOS = [
  ['Cuenta de nómina', 'Payroll account', 'Conta salário'],
  ['Efectivo', 'Cash', 'Dinheiro'],
  ['Ahorros', 'Savings', 'Poupança'],
  ['Tarjeta Platino', 'Platinum card', 'Cartão Platinum'],
  ['Billetera digital', 'Digital wallet', 'Carteira digital'],
  ['Mercado', 'Groceries', 'Mercado'],
  ['Hogar y servicios', 'Home and utilities', 'Casa e contas'],
  ['Transporte', 'Transport', 'Transporte'],
  ['Salidas', 'Going out', 'Saídas'],
  ['Fondo de emergencia', 'Emergency fund', 'Reserva de emergência'],
  ['Viaje a Cartagena', 'Trip to Cartagena', 'Viagem a Cartagena'],
  ['Nómina', 'Payroll', 'Salário'],
  ['Arriendo', 'Rent', 'Aluguel'],
  ['Energía', 'Electricity', 'Energia'],
  ['Agua', 'Water', 'Água'],
  ['Internet hogar', 'Home internet', 'Internet de casa'],
  ['Mercado quincenal', 'Fortnightly groceries', 'Mercado da quinzena'],
  ['Plaza de mercado', 'Farmers market', 'Feira'],
  ['Gasolina', 'Fuel', 'Gasolina'],
  ['Cena', 'Dinner', 'Jantar'],
  ['Cine', 'Movies', 'Cinema'],
  ['Farmacia', 'Pharmacy', 'Farmácia'],
  ['Café de la oficina', 'Office coffee', 'Café do escritório'],
  ['Ahorro del mes', 'Savings this month', 'Economia do mês'],
  ['Recarga de la billetera', 'Wallet top-up', 'Recarga da carteira'],
  ['Retiro en cajero', 'ATM withdrawal', 'Saque no caixa'],
  ['Arriendo apartamento', 'Apartment rent', 'Aluguel do apartamento'],
  ['Portátil', 'Laptop', 'Notebook'],
  ['Crédito de libre inversión', 'Personal loan', 'Crédito pessoal'],
  ['Crédito del carro', 'Car loan', 'Financiamento do carro'],
  ['Préstamo de mi hermana', 'My sister’s loan', 'Empréstimo da minha irmã'],
  ['Familia', 'Family', 'Família'],
  ['Empresa Demo SAS', 'Demo Company', 'Empresa Demo'],
  ['Inmobiliaria Centro', 'Centro Realty', 'Imobiliária Centro'],
  ['Empresa de Energía', 'Power Company', 'Companhia de Energia'],
  ['Acueducto', 'Water Company', 'Companhia de Água'],
  ['Supermercado La Cosecha', 'La Cosecha Market', 'Supermercado La Cosecha'],
  ['Plaza', 'Farmers market', 'Feira'],
  ['Estación Norte', 'North Station', 'Posto Norte'],
  ['Restaurante Brasa', 'Brasa Grill', 'Restaurante Brasa'],
  ['Cine Plaza', 'Plaza Cinema', 'Cine Plaza'],
  ['Droguería', 'Drugstore', 'Drogaria'],
  ['Inquilino', 'Tenant', 'Inquilino'],
  ['Tienda Tecno', 'Tecno Store', 'Loja Tecno'],
  ['Colchón inicial', 'Initial cushion', 'Reserva inicial'],
  ['Fondo de seis meses', 'Six-month fund', 'Reserva de seis meses'],
  ['Cuota inicial de vivienda', 'Home down payment', 'Entrada da casa própria'],
  ['Curso de inglés', 'French course', 'Curso de inglês'],
  [
    'Una semana con la familia en vacaciones de mitad de año.',
    'A week with the family over the summer break.',
    'Uma semana com a família nas férias do meio do ano.'
  ],
  ['Dormir tranquilo si algo pasa.', 'Sleep well if something happens.', 'Dormir tranquilo se algo acontecer.'],
  ['Dejar de pagar arriendo.', 'Stop paying rent.', 'Parar de pagar aluguel.'],
  ['Tiquetes', 'Tickets', 'Passagens'],
  ['Silla ergonómica', 'Ergonomic chair', 'Cadeira ergonômica'],
  ['Audífonos inalámbricos', 'Wireless headphones', 'Fones sem fio'],
  ['Bicicleta', 'Bicycle', 'Bicicleta'],
  ['Consola de videojuegos', 'Game console', 'Videogame'],
  ['Fondo Índice Andino', 'Andean Index Fund', 'Fundo Índice Andino'],
  ['Apartamento Laureles', 'Laureles apartment', 'Apartamento Laureles'],
  ['Carro', 'Car', 'Carro'],
  ['Administración', 'Building fee', 'Condomínio'],
  ['Predial', 'Property tax', 'IPTU'],
  ['Nevera de segunda', 'Second-hand fridge', 'Geladeira usada'],
  ['Préstamo para el taller', 'Loan for the workshop', 'Empréstimo para a oficina'],
  ['Celular', 'Phone', 'Celular'],
  ['Pagó dos cuotas', 'Paid two instalments', 'Pagou duas parcelas'],
  ['Paseo a Guatapé', 'Trip to Guatapé', 'Passeio a Guatapé'],
  ['Cabaña dos noches', 'Cabin, two nights', 'Cabana, duas noites'],
  ['Mercado del paseo', 'Trip groceries', 'Mercado do passeio'],
  ['Gasolina y peajes', 'Fuel and tolls', 'Gasolina e pedágios'],
  ['Lancha', 'Boat ride', 'Lancha'],
  ['Música Libre', 'Free Music', 'Música Livre'],
  ['Nube de fotos', 'Photo cloud', 'Nuvem de fotos'],
  ['Gimnasio', 'Gym', 'Academia'],
  ['Diseño Pro', 'Design Pro', 'Design Pro'],
  ['Antivirus', 'Antivirus', 'Antivírus'],
  ['Café molido', 'Ground coffee', 'Café moído'],
  ['Aceite', 'Cooking oil', 'Óleo'],
  ['Huevos', 'Eggs', 'Ovos'],
  ['Tienda Barrio', 'Corner shop', 'Mercadinho'],
  ['Mayorista', 'Wholesaler', 'Atacadista'],
  ['Torta de zanahoria', 'Carrot cake', 'Bolo de cenoura'],
  ['Galletas x 6', 'Cookies x 6', 'Biscoitos x 6'],
  ['Café', 'Coffee', 'Café'],
  ['Domicilio', 'Delivery', 'Entrega']
];
const COLUMNAS = {
  accounts: ['name'],
  pockets: ['name'],
  transactions: ['description', 'merchant'],
  pocket_movements: ['note'],
  goals: ['title', 'story'],
  goal_milestones: ['title'],
  wishes: ['title'],
  debts: ['name', 'lender'],
  investments: ['name'],
  assets: ['name'],
  asset_entries: ['note'],
  notebook_deals: ['description'],
  notebook_payments: ['note'],
  split_groups: ['name'],
  split_expenses: ['description'],
  subscriptions: ['name'],
  products: ['name'],
  price_observations: ['store'],
  shop_products: ['name'],
  shop_sale_items: ['name']
};

/** Una venta se describe con sus artículos: «3 × Galletas x 6, 2 × Café». */
export function traducido(texto, codigo) {
  const n = IDIOMAS.indexOf(codigo);
  const uno = (t) => TEXTOS.find((fila) => fila[0] === t)?.[n];
  return (
    uno(texto) ??
    texto
      .split(', ')
      .map((parte) => {
        const [, cuantos, que] = /^(\d+ × )?(.+)$/.exec(parte) ?? [null, '', parte];
        return `${cuantos ?? ''}${uno(que) ?? que}`;
      })
      .join(', ')
  );
}

const originales = new Map();

/** Deja la base sintética en un idioma. La primera vez recuerda lo sembrado, en español. */
export function traducirDemo(carpeta, codigo) {
  const db = new DatabaseSync(join(carpeta, 'datos', 'nb-capital.sqlite'));
  try {
    db.exec('PRAGMA busy_timeout = 5000; BEGIN IMMEDIATE');
    for (const [tabla, columnas] of Object.entries(COLUMNAS))
      for (const columna of columnas) {
        const clave = `${tabla}.${columna}`;
        if (!originales.has(clave))
          originales.set(
            clave,
            db
              .prepare(`SELECT rowid AS fila, ${columna} AS texto FROM ${tabla} WHERE ${columna} <> ''`)
              .all()
          );
        const poner = db.prepare(`UPDATE ${tabla} SET ${columna} = ? WHERE rowid = ?`);
        for (const { fila, texto } of originales.get(clave)) poner.run(traducido(texto, codigo), fila);
      }
    db.exec('COMMIT');
  } finally {
    db.close();
  }
}
