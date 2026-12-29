# Registro de decisiones y preguntas abiertas

| ID | Tema | Estado |
|---|---|---|
| ADR-001 | Rust como implementación inicial | Solicitado; aplicado |
| ADR-002 | AST compartido y adaptadores bidireccionales | Aplicado al prototipo; revisar evolución |
| ADR-003 | GnuCOBOL como primer backend | Solicitado; integración implementada, pendiente prueba |
| ADR-004 | Sintaxis con llaves, main, uint y print | Experimental, requiere aprobación |
| ADR-005 | Semántica decimal, truncamiento y layout explícito | Pendiente |
| ADR-006 | Preservación de comentarios y roundtrip textual | Pendiente; hoy solo AST |
| ADR-007 | Dialectos y versiones objetivo empresariales | Pendiente |
| ADR-008 | Identidad, licencia, marca y publicación | Pendiente |
| ADR-009 | Estrategia para GO TO, párrafos y flujo implícito | Pendiente |
| ADR-010 | Codificación, fixed format y copybooks | Pendiente |
| ADR-011 | Estrategia de ejecución, LSP y depuración | Pendiente |

## Preguntas para L
- ¿Sintaxis similar a C#, Rust, TypeScript o una mezcla propia?
- ¿Declaraciones con tipo primero o nombre primero?
- ¿Cómo representar de forma visible precisión, escala y uso de almacenamiento
  sin obligar a memorizar PIC?
- ¿Se editará directamente CBM como fuente principal o será una vista reversible
  sobre los archivos COBOL originales?
- ¿Primer dialecto empresarial después de GnuCOBOL y usuarios objetivo?
- ¿Licencia MIT, Apache-2.0, otra o código privado?

No fijar respuestas silenciosamente. Registrar decisión, motivación, alternativas,
consecuencias, pruebas y fecha de aprobación.
