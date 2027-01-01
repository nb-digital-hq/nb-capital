/**
 * Ocultar los montos en toda la app con un toque: para abrirla en el bus o al compartir
 * pantalla. Es de este equipo y se recuerda; no cifra ni borra nada.
 */
const CLAVE = 'sc:montos-ocultos';

function guardado(): boolean {
  try {
    return globalThis.localStorage?.getItem(CLAVE) === '1';
  } catch {
    return false;
  }
}

class Montos {
  ocultos = $state(guardado());
  alternar(): void {
    this.ocultos = !this.ocultos;
    try {
      localStorage.setItem(CLAVE, this.ocultos ? '1' : '0');
    } catch {
      // Sin almacenamiento sigue valiendo hasta cerrar la app.
    }
  }
}

export const montos = new Montos();
