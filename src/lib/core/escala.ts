/** Escalas de las gráficas de las experiencias. Puro. */

/** Marcas redondas (1, 2 o 5 por una potencia de diez) que cubren de `min` a `max`. */
export function marcasRedondas(min: number, max: number, cuantas = 4): number[] {
  const rango = max - min;
  if (!(rango > 0) || !Number.isFinite(rango)) return [min];
  const bruto = rango / Math.max(1, cuantas);
  const potencia = 10 ** Math.floor(Math.log10(bruto));
  const paso = ([1, 2, 5, 10].find((m) => m * potencia >= bruto) ?? 10) * potencia;
  const marcas: number[] = [];
  for (let v = Math.ceil(min / paso) * paso; v <= max + paso * 1e-9; v += paso) marcas.push(v || 0);
  return marcas;
}

/** Cada cuántos meses se escribe el eje para que quepan los rótulos. */
export function pasoDeMeses(meses: number, ancho: number, porRotulo = 64): 1 | 3 | 6 | 12 | 24 {
  const caben = Math.max(1, Math.floor(ancho / porRotulo));
  return ([1, 3, 6, 12, 24] as const).find((p) => meses / p <= caben) ?? 24;
}

/** Une puntos en un trazo de SVG. */
export function trazo(puntos: readonly (readonly [number, number])[]): string {
  return puntos.map(([x, y], i) => `${i ? 'L' : 'M'}${x.toFixed(1)} ${y.toFixed(1)}`).join('');
}
