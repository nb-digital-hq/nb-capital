/**
 * Los temas de fábrica de NB Capital y la regla para un identificador que no es
 * del catálogo: abre con el de fábrica. Es la misma regla que `preferencias.rs`.
 */
export const TEMA_DE_FABRICA = 'capital_boveda_esmeralda';
export const TEMA_CLARO_DE_FABRICA = 'capital_papel_moneda';

export function migrarTema(id: string): string {
  if (/^(?:hub|books|selfcare|sound|capital|vault|memory|personal)_/.test(id)) return id;
  return TEMA_DE_FABRICA;
}
