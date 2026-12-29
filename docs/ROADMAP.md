# Roadmap por fases

| Fase | Entrega | Criterio de salida |
|---|---|---|
| 0 | Visión, prototipo y decisiones | Propietario revisa misión, alcance y sintaxis provisional |
| 1 | Entorno reproducible | Cargo test y equivalencia reales en Windows; CI configurada para Windows/Linux |
| 2 | Especificación v0.2 | ADR y gramática revisados por propietario; semántica definida |
| 3 | Lexer, parser, CST, spans | Diagnósticos precisos, formato libre y preservación de comentarios |
| 4 | Tipos y almacenamiento | Casos diferenciales de PIC, decimales, campos y grupos |
| 5 | Control de flujo | IF, EVALUATE, PERFORM y semántica de párrafos comprobada |
| 6 | Migración realista | Copybooks y mapa de origen; ida/vuelta sin pérdida lógica |
| 7 | CLI y proyectos | Configuración, informes de cobertura, migración controlada y pruebas |
| 8 | LSP y VS Code | Diagnósticos, navegación, hover y vista CBM/COBOL |
| 9 | Interoperabilidad | Pruebas de llamadas, archivos y dialectos autorizados |
| 10 | Beta y documentación | Corpus representativo, evaluación con desarrolladores, revisión de seguridad y verificación Linux/WSL final |

Estado: fase 0 preparada para revisión del propietario. En fase 1, pruebas Rust,
formato, Clippy y equivalencia con GnuCOBOL pasan en Windows; el workflow CI está
configurado para Windows/Linux. La verificación Linux/WSL se reserva para la fase
10 y no bloquea el avance intermedio. WSL está instalado, pero WSL2 no inicia
porque la virtualización está deshabilitada y no hay distribución Linux disponible.
La gramática continúa experimental; no se inició la fase 2 ni se fijó sintaxis
v0.2. No hay estimaciones de tiempo ni compatibilidad universal. Las dependencias
entre fases pueden ajustarse con ADRs y revisión del propietario.
