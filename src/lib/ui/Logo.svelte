<!--
  @component
  La marca de NB Capital: el logotipo oficial con sus colores de origen
  (`static/NB_Capital.svg`, carmesí y marfil).

  Conserva sus colores sobre cualquier tema y lenguaje de diseño, como el resto
  de la suite. No es un enlace ni responde al clic: es la firma de la ventana.
  El tamaño lo da quien la usa con `--logo-tamano`.
-->
<img class="logo" src="/NB_Capital.svg" alt="" draggable="false" />

<style>
  .logo {
    display: block;
    flex-shrink: 0;
    width: var(--logo-tamano, 4rem);
    height: var(--logo-tamano, 4rem);
    border-radius: var(--sc-radio-pleno);
    transition:
      width var(--sc-duracion-corta) var(--sc-curva),
      height var(--sc-duracion-corta) var(--sc-curva);
  }
</style>
