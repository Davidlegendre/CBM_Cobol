# Compatibilidad y estrategia de pruebas

## Matriz inicial
| Construcción | Estado |
|---|---|
| Programa único, formato libre canónico | Implementado, pendiente ejecutar |
| PIC 9(n), VALUE, DISPLAY, MOVE, ADD, SUBTRACT | Subconjunto implementado |
| Literales ASCII y campos independientes | Implementado |
| Sintaxis libre general, comentarios y formato fijo | No soportado |
| PIC S, V, COMP, COMP-3, grupos, OCCURS, REDEFINES | No soportado |
| IF, EVALUATE, PERFORM, GO TO, párrafos y secciones | No soportado |
| COPY/REPLACING, llamadas, linkage, SQL embebido | No soportado |
| Archivos, VSAM, CICS, DB2, JCL, EBCDIC | No soportado |
| IBM Enterprise COBOL, Micro Focus y otros dialectos | No verificado |

## Prueba de referencia
Con GnuCOBOL, compilar el COBOL original, el CBM equivalente transpilado,
el COBOL regenerado vía COBOL → CBM → COBOL y el ejecutable de cbm build.
Comparar stdout, stderr y código de salida; comprobar también un resultado
esperado independiente para evitar falsos positivos. El script falla si no hay
compilador. Las pruebas de Rust verifican AST, rechazo de sintaxis, roundtrip y
protección contra sobreescritura. Dos ejemplos no representan una suite empresarial.

## Pruebas futuras
Extender a precisión, redondeo, overflow, signos, layouts y representación byte
a byte, estado de archivos, errores, subprogramas y variantes de configuración.
Usar oráculos con el compilador y runtime del cliente, especificaciones oficiales
y suites autorizadas. Incorporar fuzzing y corpus sanitizados. Registrar versión,
flags, sistema operativo, encoding y resultados reproducibles. No usar datos
reales ni lanzar programas desconocidos en entornos de producción.

GnuCOBOL no prueba automáticamente IBM Enterprise COBOL ni sus integraciones.
