# Arquitectura

```text
 .cbm -> cbm-cbm (parser)  ----> cbm-core (AST + validación)
 .cob -> cbm-cobol (parser) ---> cbm-core
 AST  -> cbm-cbm (emisor)  ----> .cbm
 AST  -> cbm-cobol (emisor) ---> .cob -> cobc -> ejecutable
                            cbm-cli coordina las operaciones
```

## Workspace de Rust
- cbm-core: tipos Program/Field/Statement, validación y utilidades de lectura.
- cbm-cbm: parser y emisor experimental CBM; sin dependencia del backend COBOL.
- cbm-cobol: parser y emisor COBOL restringido; sin dependencia del frontend CBM.
- cbm-cli: comandos, E/S, integración cobc y pruebas cross-crate.

No hay dependencias externas en la primera prueba. Los parsers por líneas son
deliberadamente limitados; no son lexers COBOL de producción. El compilador externo
recibe argumentos separados, no una shell. No se ejecuta el programa en build.

## Evolución prevista
Separar lexer y parser de cada dialecto usando spans y tokens; introducir CST
para preservar comentarios, mapas de origen, diagnósticos y preprocesamiento;
resolver símbolos, tipos, layouts y control de flujo en una IR semántica.
Mantener el emisor como adaptador por dialecto. Agregar gestión de proyectos,
copybooks, configuración, LSP y depuración después de validar el corazón.
Nunca generar código parcial como si una migración completa hubiera sucedido.
