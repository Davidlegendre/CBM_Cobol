use std::{
    env, fs,
    io::{self, Write},
    path::Path,
    process::{Command, ExitCode},
};

const HELP: &str = "CBM 0.1 (experimental)\n\
  cbm transpile <archivo.cbm> [-o archivo.cob]\n\
  cbm migrate <archivo.cob> [-o archivo.cbm]\n\
  cbm check <archivo.cbm|archivo.cob>\n\
  cbm build <archivo.cbm> -o <ejecutable>\n\
  cbm --help\n\
COBC permite indicar la ruta al compilador GnuCOBOL. No sobrescribe archivos.";

fn write_new(path: &Path, text: &str) -> Result<(), String> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    file.write_all(text.as_bytes()).map_err(|e| e.to_string())
}

fn run(args: &[String]) -> Result<(), String> {
    let command = args.first().map(String::as_str).unwrap_or("--help");
    if command == "--help" || command == "-h" {
        println!("{HELP}");
        return Ok(());
    }
    let input = Path::new(args.get(1).ok_or_else(|| HELP.to_string())?);
    let output = match args.len() {
        2 => None,
        4 if args[2] == "-o" => Some(Path::new(&args[3])),
        _ => return Err(HELP.into()),
    };
    if !["transpile", "migrate", "check", "build"].contains(&command) {
        return Err(HELP.into());
    }
    let ext = input.extension().and_then(|v| v.to_str()).unwrap_or("");
    let source = fs::read_to_string(input).map_err(|e| format!("{}: {e}", input.display()))?;
    let p = match (command, ext) {
        ("transpile" | "build" | "check", "cbm") => cbm_cbm::parse(&source)?,
        ("migrate" | "check", "cob") => cbm_cobol::parse(&source)?,
        _ => return Err("extensión de entrada incompatible con el comando".into()),
    };
    match command {
        "check" if output.is_none() => {
            println!("OK (subconjunto experimental)");
            Ok(())
        }
        "transpile" | "migrate" => {
            let generated = if command == "transpile" {
                cbm_cobol::emit(&p)?
            } else {
                cbm_cbm::emit(&p)?
            };
            if let Some(path) = output {
                write_new(path, &generated)
            } else {
                print!("{generated}");
                Ok(())
            }
        }
        "build" => {
            let target = output.ok_or_else(|| "build requiere -o <ejecutable>".to_string())?;
            if target.exists() {
                return Err("el ejecutable ya existe; elige otra ruta".into());
            }
            // An isolated sibling file is created exclusively, then removed after compilation.
            let temp = target.with_extension(format!("cbm-{}.cob", std::process::id()));
            write_new(&temp, &cbm_cobol::emit(&p)?)?;
            let result = Command::new(env::var_os("COBC").unwrap_or_else(|| "cobc".into()))
                .arg("-x")
                .arg("-free")
                .arg("-o")
                .arg(target)
                .arg(&temp)
                .status();
            if let Err(e) = fs::remove_file(&temp) {
                eprintln!("Aviso: no se pudo borrar {}: {e}", temp.display());
            }
            let status = result.map_err(|e| format!("no se pudo invocar GnuCOBOL (cobc): {e}"))?;
            if status.success() {
                Ok(())
            } else {
                Err(format!("GnuCOBOL falló: {status}"))
            }
        }
        _ => Err(HELP.into()),
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            let _ = writeln!(io::stderr(), "CBM: {e}");
            ExitCode::FAILURE
        }
    }
}
