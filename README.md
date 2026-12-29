# CBM — COBOL Modern

**FreedomSoftware · Prototipo experimental v0.1**

CBM busca reducir la barrera de mantenimiento de COBOL: conservar los programas y
su infraestructura, pero presentar una sintaxis comprensible para desarrolladores
de lenguajes modernos. No es un nuevo runtime ni una reescritura a Java o .NET.

## Alcance inicial

Incluye un AST compartido, validación, dos adaptadores sintácticos, CLI, compilación
con GnuCOBOL, ejemplos y pruebas de ida y vuelta y equivalencia ejecutable.
Admite un programa principal de formato libre con campos enteros unsigned
`PIC 9(n)`, MOVE, ADD, SUBTRACT y DISPLAY básicos. No admite COBOL arbitrario.
Consulta [la especificación experimental](docs/LANGUAGE_SPEC.md). No es apto para
producción, datos financieros reales ni migraciones automáticas de sistemas críticos.

## Abrir en Codex (Windows)

1. Extrae el ZIP, por ejemplo en `C:\Dev\CBM`.
2. Instala Rust con rustup desde https://rustup.rs/ y Git desde https://git-scm.com/.
   En Windows, Rust MSVC puede necesitar Visual Studio Build Tools (C++).
3. En PowerShell, desde la carpeta extraída:

   ```powershell
   rustc --version
   cargo --version
   git init
   git add .
   git commit -m "Initial CBM prototype"
   cargo test --workspace --locked
   cargo run --locked -p cbm-cli -- transpile examples/ledger.cbm
   ```

4. En Codex, abre o agrega la carpeta local del proyecto (la que contiene
   `AGENTS.md` y `Cargo.toml`). Elige una sesión de trabajo local.
5. Pídele: «Lee AGENTS.md, valida el entorno, ejecuta las pruebas, registra el
   estado real y prepara una propuesta de sintaxis v0.2. No amplíes funcionalidades
   antes de aprobar la propuesta».

## GnuCOBOL y entorno reproducible (WSL recomendado)

Si todavía no tienes WSL, desde PowerShell ejecuta `wsl --install -d Ubuntu`;
reinicia si Windows lo solicita. En Ubuntu:

```bash
sudo apt update
sudo apt install -y gnucobol build-essential git python3 curl
# Instala Rust siguiendo https://rustup.rs/ en el propio Ubuntu
source "$HOME/.cargo/env"
cobc -V
cargo -V

# Si extrajiste el proyecto en C:\Dev\CBM:
cd /mnt/c/Dev/CBM
cargo test --workspace --locked
python3 scripts/equivalence.py
mkdir -p out
cargo run --locked -p cbm-cli -- transpile examples/ledger.cbm -o out/ledger.cob
cargo run --locked -p cbm-cli -- migrate examples/ledger.cob -o out/ledger.cbm
cargo run --locked -p cbm-cli -- build examples/ledger.cbm -o out/ledger
./out/ledger
```

Salida esperada (ejemplo, no un resultado medido en este entorno):

```text
Available balance:
004050
000042
```

Los ejecutables compilados en WSL son Linux; ejecútalos en WSL. Si tienes GnuCOBOL
nativo para Windows en PATH, puedes compilar desde PowerShell con
`-o out/ledger.exe` y ejecutar `.\out\ledger.exe`. Define COBC a la ruta de cobc
si no está en PATH. Para no mezclar ejecutables, limpia target/ al cambiar de
entorno o configura CARGO_TARGET_DIR separado (el script de equivalencia usa el
target por defecto). Por rendimiento, también puedes clonar dentro del filesystem
de WSL.

## CLI

| Comando | Función |
|---|---|
| `cbm transpile origen.cbm -o destino.cob` | CBM → COBOL |
| `cbm migrate origen.cob -o destino.cbm` | COBOL → CBM |
| `cbm check origen.cbm` | Validación del subconjunto |
| `cbm build origen.cbm -o ejecutable` | Transpila y compila vía cobc |

Sin -o, transpile/migrate imprimen el código. Los archivos de salida existentes
se rechazan. Ejecuta la CLI vía `cargo run --locked -p cbm-cli --` o instala
localmente con `cargo install --path crates/cbm-cli --locked`.

## GitHub

Crea un repositorio vacío (privado recomendado hasta decidir licencia), por
ejemplo FreedomSoftware/CBM. No inicialices README remoto si ya hiciste git init.
Desde el proyecto:

```powershell
git branch -M main
git remote add origin https://github.com/TU-ORGANIZACION/CBM.git
git push -u origin main
```

Autentícate con Git Credential Manager o tu método habitual; no pegues tokens
en archivos. GitHub Actions ejecutará la matriz Rust en Windows/Linux y
equivalencia con GnuCOBOL en Linux. No se ha publicado ningún repositorio remoto.

## Documentación

- [Visión](docs/VISION.md)
- [Especificación provisional](docs/LANGUAGE_SPEC.md)
- [Arquitectura](docs/ARCHITECTURE.md)
- [Compatibilidad](docs/COMPATIBILITY.md)
- [Roadmap](docs/ROADMAP.md)
- [Decisiones pendientes](docs/DECISIONS.md)
- [Estado de verificación](docs/VERIFICATION.md)

Licencia: pendiente de decisión del propietario. No presupone autorización
para redistribución pública.
