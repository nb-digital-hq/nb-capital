// Escribe en NB Capital Mobile los textos de los módulos, desde los catálogos de aquí.
// Una sola fuente en los tres idiomas: los dos equipos dicen siempre lo mismo.
//
//   node scripts/exportar-textos-movil.mjs [--comprobar] [ruta de NB_Capital_Mobile]
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import ts from 'typescript';

const raiz = join(dirname(fileURLToPath(import.meta.url)), '..');
const args = process.argv.slice(2);
const comprobar = args.includes('--comprobar');
const movil = resolve(
  args.find((a) => !a.startsWith('--')) ?? join(raiz, '..', 'NB_Capital_Mobile')
);
const IDIOMAS = ['es', 'en', 'pt'];

const mayus = (s) => s[0].toUpperCase() + s.slice(1);
// Palabras de Dart que no pueden ser nombre de campo.
const campo = (s) => (['final', 'default', 'in', 'is', 'new'].includes(s) ? `${s}_` : s);
const cadena = (s) =>
  `'${s.replace(/\\/g, '\\\\').replace(/'/g, "\\'").replace(/\$/g, '\\$').replace(/\n/g, '\\n')}'`;
const nombreDe = (n) => (ts.isStringLiteral(n) ? n.text : n.getText());

function objetoDe(fuente) {
  let o;
  const pelar = (n) =>
    ts.isAsExpression(n) || ts.isSatisfiesExpression(n) ? pelar(n.expression) : n;
  fuente.forEachChild((n) => {
    if (!ts.isVariableStatement(n)) return;
    for (const d of n.declarationList.declarations) {
      if (/Capital$/.test(d.name.getText()) && d.initializer) o = pelar(d.initializer);
    }
  });
  return o;
}

/** Una expresión de TypeScript de las que usan los catálogos, en Dart. */
function dart(n) {
  if (ts.isParenthesizedExpression(n)) return `(${dart(n.expression)})`;
  if (ts.isStringLiteral(n) || ts.isNoSubstitutionTemplateLiteral(n)) return cadena(n.text);
  if (ts.isNumericLiteral(n) || ts.isIdentifier(n)) return n.getText();
  if (ts.isArrayLiteralExpression(n)) return `<String>[${n.elements.map(dart).join(', ')}]`;
  if (ts.isTemplateExpression(n)) {
    const crudo = (t) => cadena(t).slice(1, -1);
    return `'${crudo(n.head.text)}${n.templateSpans
      .map((s) => `\${${dart(s.expression)}}${crudo(s.literal.text)}`)
      .join('')}'`;
  }
  if (ts.isConditionalExpression(n))
    return `${dart(n.condition)} ? ${dart(n.whenTrue)} : ${dart(n.whenFalse)}`;
  if (ts.isBinaryExpression(n)) {
    const op = n.operatorToken.getText().replace('===', '==').replace('!==', '!=');
    return `${dart(n.left)} ${op} ${dart(n.right)}`;
  }
  if (ts.isCallExpression(n) && n.expression.getText() === 'pl')
    return `_pl(${n.arguments.map(dart).join(', ')})`;
  throw new Error(`No sé llevar a Dart: ${n.getText()}`);
}

const TIPOS = { number: 'int', string: 'String' };
const parametros = (f) =>
  f.parameters.map((p) => `${TIPOS[p.type.getText()] ?? 'Object'} ${p.name.getText()}`).join(', ');

/** Un objeto donde todo es texto se consulta por clave: los tipos de cuenta, las monedas… */
const esMapa = (o) => o.properties.every((p) => ts.isStringLiteralLike(p.initializer));

const clases = new Map();

function valor(n, ruta) {
  if (ts.isObjectLiteralExpression(n)) {
    const porClave =
      ruta.length === 2 ? ['monedas', 'paises', 'vencimientos'].includes(ruta[1]) : ruta.length > 2;
    if (porClave && esMapa(n))
      return {
        tipo: 'Map<String, String>',
        texto: `<String, String>{${n.properties
          .map((p) => `${cadena(nombreDe(p.name))}: ${dart(p.initializer)}`)
          .join(', ')}}`
      };
    const clase = `Textos${ruta.map(mayus).join('')}`;
    const hijos = n.properties.map((p) => ({
      nombre: campo(nombreDe(p.name)),
      ...valor(p.initializer, [...ruta, nombreDe(p.name)])
    }));
    const forma = hijos.map((h) => `${h.tipo} ${h.nombre}`).join(';');
    if (!clases.has(clase)) clases.set(clase, { hijos, forma });
    else if (clases.get(clase).forma !== forma) throw new Error(`${clase} cambia entre idiomas`);
    return {
      tipo: clase,
      texto: `${clase}(${hijos.map((h) => `${h.nombre}: ${h.texto}`).join(', ')})`
    };
  }
  if (ts.isArrowFunction(n))
    return {
      tipo: `String Function(${parametros(n)})`,
      texto: `(${parametros(n)}) => ${dart(n.body)}`
    };
  return { tipo: ts.isArrayLiteralExpression(n) ? 'List<String>' : 'String', texto: dart(n) };
}

const cuerpos = IDIOMAS.map((idioma) => {
  const ruta = join(raiz, 'src', 'lib', 'i18n', 'capital', `${idioma}.ts`);
  const fuente = ts.createSourceFile(
    ruta,
    readFileSync(ruta, 'utf8'),
    ts.ScriptTarget.Latest,
    true
  );
  return `final TextosCapital textos${mayus(idioma)} = ${valor(objetoDe(fuente), ['capital']).texto};`;
});
const declaraciones = [...clases].map(
  ([clase, { hijos }]) => `class ${clase} {
  const ${clase}({${hijos.map((h) => `required this.${h.nombre}`).join(', ')}});
${hijos.map((h) => `  final ${h.tipo} ${h.nombre};`).join('\n')}
}`
);
const salida = `// GENERADO por scripts/exportar-textos-movil.mjs de NB Capital. No se edita a mano.
// ignore_for_file: type=lint
// dart format off

String _pl(Object n, String uno, String varios) => '$n \${'$n' == '1' ? uno : varios}';

${declaraciones.join('\n\n')}

${cuerpos.join('\n\n')}
`;

const destino = join(movil, 'lib', 'core', 'l10n', 'textos_capital.dart');
if (comprobar) {
  if (!existsSync(destino)) {
    console.log('Textos del móvil: NB Capital Mobile no está en este equipo; no se comprueba.');
  } else if (readFileSync(destino, 'utf8') === salida) {
    console.log('Textos del móvil: al día.');
  } else {
    console.error('Los textos del móvil no están al día: node scripts/exportar-textos-movil.mjs');
    process.exit(1);
  }
} else {
  writeFileSync(destino, salida);
  console.log(`Escrito ${destino}`);
}
