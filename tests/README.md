# Pruebas

- `crates/cbm-cli/tests/conversion.rs`: pruebas de integración de Rust para AST,
  roundtrip, validación, errores y protección de archivos.
- `scripts/equivalence.py`: comparación ejecutable con GnuCOBOL.
- `examples/`: pares de referencia. La suite no sustituye pruebas de sistemas reales.

Ejecutar desde la raíz según README. Añadir fixtures específicos al incorporar
nuevas características y mantener una matriz de dialectos separada.
