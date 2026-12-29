//! Strict free-format COBOL subset. Unknown constructs fail closed.
use cbm_core::{
    at, identifier, literal, number, validate, Field, Lines, Program, Result, Statement,
};

pub fn parse(input: &str) -> Result<Program> {
    let mut lines = Lines::new(input);
    lines.expect("IDENTIFICATION DIVISION.")?;
    let (n, header) = lines.next_line()?;
    let name = at(
        n,
        header
            .strip_prefix("PROGRAM-ID. ")
            .and_then(|s| s.strip_suffix('.'))
            .ok_or_else(|| "se esperaba PROGRAM-ID. Nombre.".to_string())
            .and_then(identifier),
    )?;
    let mut fields = Vec::new();
    let (n, next) = lines.next_line()?;
    if next == "DATA DIVISION." {
        lines.expect("WORKING-STORAGE SECTION.")?;
        loop {
            let (n, line) = lines.next_line()?;
            if line == "PROCEDURE DIVISION." {
                break;
            }
            fields.push(at(n, parse_field(line))?);
        }
        if fields.is_empty() {
            return Err("WORKING-STORAGE vacío no soportado".into());
        }
    } else if next != "PROCEDURE DIVISION." {
        return Err(format!("línea {n}: división no soportada"));
    }
    let mut statements = Vec::new();
    loop {
        let (n, line) = lines.next_line()?;
        if line == "STOP RUN." {
            break;
        }
        statements.push(at(n, parse_statement(line))?);
    }
    lines.finish()?;
    let p = Program {
        name,
        fields,
        statements,
    };
    validate(&p)?;
    Ok(p)
}

fn parse_field(line: &str) -> Result<Field> {
    let body = line
        .strip_suffix('.')
        .ok_or_else(|| "falta punto".to_string())?;
    let chunks: Vec<_> = body.split_whitespace().collect();
    match chunks.as_slice() {
        ["01", name, "PIC", pic, "VALUE", value] => {
            let digits = pic
                .strip_prefix("9(")
                .and_then(|s| s.strip_suffix(')'))
                .and_then(|s| s.parse::<u8>().ok())
                .ok_or_else(|| "solo PIC 9(n)".to_string())?;
            Ok(Field {
                name: identifier(name)?,
                digits,
                initial: number(value)?,
            })
        }
        _ => Err("declaración COBOL no soportada".into()),
    }
}

fn parse_statement(line: &str) -> Result<Statement> {
    let body = line
        .strip_suffix('.')
        .ok_or_else(|| "falta punto".to_string())?;
    if let Some(arg) = body.strip_prefix("DISPLAY ") {
        return if arg.starts_with('"') {
            Ok(Statement::PrintText(literal(arg)?))
        } else {
            Ok(Statement::PrintField(identifier(arg)?))
        };
    }
    let chunks: Vec<_> = body.split_whitespace().collect();
    match chunks.as_slice() {
        ["MOVE", v, "TO", t] => Ok(Statement::Move {
            value: number(v)?,
            target: identifier(t)?,
        }),
        ["ADD", v, "TO", t] => Ok(Statement::Add {
            value: number(v)?,
            target: identifier(t)?,
        }),
        ["SUBTRACT", v, "FROM", t] => Ok(Statement::Subtract {
            value: number(v)?,
            target: identifier(t)?,
        }),
        _ => Err("instrucción COBOL no soportada".into()),
    }
}

pub fn emit(p: &Program) -> Result<String> {
    validate(p)?;
    let mut s = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {}.\n", p.name);
    if !p.fields.is_empty() {
        s.push_str("DATA DIVISION.\nWORKING-STORAGE SECTION.\n");
        for f in &p.fields {
            s.push_str(&format!(
                "01 {} PIC 9({}) VALUE {}.\n",
                f.name, f.digits, f.initial
            ));
        }
    }
    s.push_str("PROCEDURE DIVISION.\n");
    for stmt in &p.statements {
        let line = match stmt {
            Statement::PrintText(v) => format!("DISPLAY \"{v}\"."),
            Statement::PrintField(v) => format!("DISPLAY {v}."),
            Statement::Move { value, target } => format!("MOVE {value} TO {target}."),
            Statement::Add { value, target } => format!("ADD {value} TO {target}."),
            Statement::Subtract { value, target } => format!("SUBTRACT {value} FROM {target}."),
        };
        s.push_str(&format!("    {line}\n"));
    }
    s.push_str("    STOP RUN.\n");
    Ok(s)
}
