/**
 * Los meses seguidos, del primero al último con datos: un mes sin movimientos es un hueco
 * en la gráfica, no un mes que no existió.
 */
export function mesesSeguidos<T extends { mes: string }>(
  meses: readonly T[],
  vacio: (mes: string) => T
): T[] {
  const porMes = new Map(meses.map((m) => [m.mes, m]));
  const claves = [...porMes.keys()].sort();
  const [primero, ultimo] = [claves[0], claves.at(-1)];
  if (!primero || !ultimo) return [];
  const salida: T[] = [];
  let [ano, mes] = primero.split('-').map(Number) as [number, number];
  for (let clave = primero; clave <= ultimo; ) {
    salida.push(porMes.get(clave) ?? vacio(clave));
    if (++mes > 12) {
      mes = 1;
      ano += 1;
    }
    clave = `${ano}-${String(mes).padStart(2, '0')}`;
  }
  return salida;
}
