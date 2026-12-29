# Verificación del prototipo

## Entorno Windows comprobado

- Windows x64, Rust/Cargo 1.101.0 (stable, MSVC).
- Visual Studio Build Tools 2022 con MSVC 14.44 y Windows SDK 10.0.26100.0.
- Python 3.12.10.
- GnuCOBOL 3.2+svn.5686 está instalado en el perfil de usuario, con compilador C
  MinGW y su runtime.
- `C:\Users\legen\Downloads\gnucobol-3.2_win` contiene el código fuente y los
  proyectos de Visual Studio, no el compilador precompilado. Se instaló el
  paquete Windows All-in-One firmado de GnuCOBOL 3.2.
- El comando WSL está instalado, pero WSL2 no inicia porque la virtualización
  está deshabilitada; no hay una distribución Linux disponible en WSL.

Cargo no encontró automáticamente las rutas de SDK en esta sesión. Las pruebas
se ejecutaron después de establecer `PATH` para MSVC y `LIB` para las bibliotecas
MSVC, UCRT y Windows SDK.

## Resultados observados

- `cargo test --workspace --locked`: correcto; 6 pruebas de integración pasaron,
  ninguna falló. Los demás targets no contienen pruebas unitarias.
- `cargo fmt --all -- --check`: correcto después de aplicar el formato estándar
  de Rust a los cuatro crates.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: correcto.
- `python -B` compiló el archivo `scripts/equivalence.py` sin errores de sintaxis.
- `python -B scripts/equivalence.py`: correcto con GnuCOBOL 3.2. Pasaron `hello`
  y `ledger`, comparando COBOL original, COBOL generado, roundtrip y `cbm build`.

La validación local Linux/WSL se reserva para la fase final: WSL2 no inicia porque
la virtualización está deshabilitada y no hay una distribución disponible. El
workflow CI para Windows/Linux existe, pero no se ejecutó en esta sesión. La carpeta
examinada en `Documentos/Repos/CBM` no contiene metadatos `.git`, por lo que no se
pudo generar ni revisar un `git diff`.

## Límites

Los ejemplos y las pruebas Rust verifican únicamente el subconjunto experimental
documentado. La equivalencia ejecutable pasó en Windows con GnuCOBOL; Linux/WSL y
CI siguen pendientes. Véanse `docs/COMPATIBILITY.md` y `docs/ROADMAP.md`.
