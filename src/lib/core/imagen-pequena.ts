/**
 * Reduce una imagen elegida para guardarla dentro de su fila: viaja al otro equipo con ella,
 * y una fila no pasa de 64 KiB. Rust vuelve a comprobar el tipo y el tamaño.
 */
const TOPE = 47 * 1024;

export async function imagenPequena(archivo: Blob, lado = 320): Promise<string> {
  const original = await createImageBitmap(archivo);
  const mayor = Math.max(original.width, original.height);
  for (const medida of [lado, lado * 0.75, lado * 0.5]) {
    const escala = Math.min(1, medida / mayor);
    const lienzo = document.createElement('canvas');
    lienzo.width = Math.max(1, Math.round(original.width * escala));
    lienzo.height = Math.max(1, Math.round(original.height * escala));
    const c = lienzo.getContext('2d');
    if (!c) break;
    // JPEG no tiene transparencia: un logo recortado va sobre blanco.
    c.fillStyle = 'white';
    c.fillRect(0, 0, lienzo.width, lienzo.height);
    c.drawImage(original, 0, 0, lienzo.width, lienzo.height);
    for (const calidad of [0.86, 0.7, 0.55]) {
      const datos = lienzo.toDataURL('image/jpeg', calidad);
      if (datos.length <= TOPE) return datos;
    }
  }
  throw new Error('imagen');
}
