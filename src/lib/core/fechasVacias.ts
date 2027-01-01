/**
 * WebKitGTK pinta en gris la fecha de hoy dentro de un campo de fecha vacío, y
 * se confunde con un valor elegido (un filtro «de hoy a hoy», una meta «para
 * hoy»). Se marca cada campo vacío con `data-vacia` para que el estilo muestre
 * solo el formato. Se revisa con eventos y con un barrido breve, porque Svelte
 * también cambia el valor sin emitir eventos (al abrir un formulario de edición).
 */
export function vigilarFechasVacias(
  raiz: Pick<Document, 'querySelectorAll' | 'addEventListener' | 'removeEventListener'> = document
): () => void {
  const marcar = () => {
    for (const campo of raiz.querySelectorAll<HTMLInputElement>('input[type="date"]')) {
      const vacia = campo.value === '';
      if (campo.hasAttribute('data-vacia') !== vacia) campo.toggleAttribute('data-vacia', vacia);
    }
  };
  marcar();
  raiz.addEventListener('input', marcar, true);
  raiz.addEventListener('change', marcar, true);
  const barrido = setInterval(marcar, 400);
  return () => {
    raiz.removeEventListener('input', marcar, true);
    raiz.removeEventListener('change', marcar, true);
    clearInterval(barrido);
  };
}
