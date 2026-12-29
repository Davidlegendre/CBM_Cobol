# CBM — instrucciones permanentes para agentes

## Misión
FreedomSoftware desarrolla CBM para que un desarrollador habitual de C#, Java,
TypeScript o Rust pueda comprender y mantener programas COBOL sin dominar su
sintaxis histórica. Mantener runtime, compilador y comportamiento originales
es prioritario frente a modernizar a cualquier precio.

## Estado y autoridad
- Lee README.md, docs/VISION.md, docs/LANGUAGE_SPEC.md, docs/ARCHITECTURE.md,
  docs/COMPATIBILITY.md, docs/ROADMAP.md y docs/DECISIONS.md antes de cambiar el diseño.
- La gramática 0.1 es una hipótesis ejecutable, NO una sintaxis definitiva.
- No amplíes la gramática ni fijes decisiones irreversibles sin documentar una
  propuesta y obtener aprobación del propietario L. Mantén la implementación
  experimental separada del futuro contrato estable.
- No afirmes compatibilidad con ningún dialecto ni que una prueba pasó si no la ejecutaste.

## Forma de trabajo
1. Comprueba herramientas (Rust, cargo, Git, GnuCOBOL y Python). Reporta las versiones.
2. Ejecuta `cargo test --workspace --locked` y `python3 scripts/equivalence.py`.
   Si faltan herramientas, explícitalo; no simules resultados.
3. Separa cambios por fases y conserva el código de entrada. No conviertas en masa
   repositorios reales, no ejecutes código de procedencia desconocida, no publiques
   código ni uses credenciales sin autorización.
4. Mantén RUST estable, APIs pequeñas, errores con contexto y dependencias justificadas.
   Usa AST/IR compartido y adaptadores de dialecto, no reemplazo global de texto.
5. Cada nueva semántica necesita pares CBM/COBOL, casos negativos, roundtrip y pruebas
   diferenciales con el compilador real; agrega límites y casos de error.
6. Conserva precisión, almacenamiento, orden de evaluación, efectos, errores, I/O
   y comportamiento del dialecto. Nunca uses float binario para representar
   aritmética fija de COBOL.
7. Cualquier construcción desconocida debe detener la conversión con diagnóstico.
   Nunca omitas instrucciones, comentarios relevantes, directivas ni copybooks
   silenciosamente. No declares equivalencia con solo comparar AST.
8. Antes de terminar: ejecuta pruebas, revisa diff, actualiza roadmap y registra
   resultados reales. No incluyas binarios, secretos, datos empresariales ni target/.
9. En sistemas críticos, el compilador corporativo y las pruebas de integración
   originales son la autoridad; no despliegues sin revisión humana.

## Próxima tarea sugerida
Validar el prototipo en Windows y WSL, resolver fallos reproducibles y entregar
un ADR de gramática v0.2, con ejemplos equivalentes para aprobar antes de expandir.
