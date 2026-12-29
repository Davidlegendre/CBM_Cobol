# Gramática experimental 0.1 — NO APROBADA

Esta es una sintaxis de prueba, no un contrato público. El objetivo es probar el
pipeline, no fijar el diseño final. UTF-8 sin BOM, texto ASCII en literales,
LF o CRLF; líneas vacías e indentación exterior se ignoran. Comentarios,
directivas, declaraciones múltiples por línea y formatos no listados se rechazan.

## Ejemplo

```cbm
program ledger {
    uint(6) balance = 5000;
    main {
        balance += 250;
        balance -= 1200;
        print("Available balance:");
        print(balance);
    }
}
```

## Reglas

- Una sola unidad de compilación autónoma sin argumentos.
- Identificadores ASCII: letra inicial, después letras/dígitos, 1–30 caracteres.
  Se normalizan a minúsculas; se rechaza una lista inicial de palabras reservadas.
  Otras palabras reservadas del dialecto podrían ser rechazadas por cobc.
- Palabras clave CBM en minúsculas; COBOL en mayúsculas en el importador actual.
- Campos de almacenamiento independientes, sin grupos, con ancho de 1 a 18
  dígitos decimales sin signo y valor inicial obligatorio que cabe en el campo.
- Constantes enteras decimales no negativas de hasta 18 dígitos.
- Literales de 1–60 caracteres ASCII imprimibles, sin comillas interiores ni
  barra invertida. Se conservan espacios internos y mayúsculas.
- Un encabezado y cada delimitador o sentencia ocupan su propia línea.
  Usar exactamente el estilo de los ejemplos para encabezados y print.
- STOP RUN es implícito al cerrar main. No se permiten retornos prematuros.

| CBM provisional | COBOL destino |
|---|---|
| program ledger / main | IDENTIFICATION / PROCEDURE DIVISION |
| uint(6) balance = 5000; | 01 balance PIC 9(6) VALUE 5000. |
| balance = 42; | MOVE 42 TO balance. |
| balance += 250; | ADD 250 TO balance. |
| balance -= 1200; | SUBTRACT 1200 FROM balance. |
| print(balance); | DISPLAY balance. |
| print("Hi"); | DISPLAY "Hi". |

El adaptador no calcula valores ni simula enteros de Rust: el compilador COBOL
aplica las reglas reales de MOVE/ADD/SUBTRACT, incluidos ancho, presentación con
ceros y tratamiento de exceso de rango. Esta semántica no equivale a uint de C#.
Los casos límite necesitan pruebas adicionales antes de considerar el subconjunto
estable. La representación de decimales financieros queda pendiente.

## Contrato de reversibilidad actual
El roundtrip recupera el AST de este subconjunto; no garantiza bytes originales,
nombres con mayúsculas, espacios ni formato idéntico. No hay comentarios admitidos.
El importador falla explícitamente ante construcciones desconocidas y no transforma
archivos modificados automáticamente. Los nombres no se vinculan externamente.
