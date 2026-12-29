//! Experimental CBM syntax (not a stable language specification).
use cbm_core::{
    at, identifier, literal, number, validate, Field, Lines, Program, Result, Statement,
};

pub fn parse(input: &str) -> Result<Program> {
    let mut lines = Lines::new(input);
    let (n, header) = lines.next_line()?;
    let name = at(
        n,
        header
            .strip_prefix("program ")
            .and_then(|s| s.strip_suffix(" {"))
            .ok_or_else(|| "se esperaba program Nombre {".to_string())
            .and_then(identifier),
    )?;
    let mut fields = Vec::new();
    loop {
        let (n, line) = lines.next_line()?;
        if line == "main {" {
            break;
        }
        fields.push(at(n, parse_field(line))?);
    }
    let mut statements = Vec::new();
    loop {
        let (n, line) = lines.next_line()?;
        if line == "}" {
            break;
        }
        statements.push(at(n, parse_statement(line))?);
    }
    lines.expect("}")?;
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
        .strip_suffix(';')
        .ok_or_else(|| "falta ;".to_string())?;
    let chunks: Vec<_> = body.split_whitespace().collect();
    match chunks.as_slice() {
        [kind, name, "=", value] => {
            let digits = kind
                .strip_prefix("uint(")
                .and_then(|s| s.strip_suffix(')'))
                .and_then(|s| s.parse::<u8>().ok())
                .ok_or_else(|| "se esperaba uint(n)".to_string())?;
            Ok(Field {
                name: identifier(name)?,
                digits,
                initial: number(value)?,
            })
        }
        _ => Err("declaración no soportada; se esperaba uint(n) campo = valor;".into()),
    }
}

fn parse_statement(line: &str) -> Result<Statement> {
    if let Some(arg) = line
        .strip_prefix("print(")
        .and_then(|s| s.strip_suffix(");"))
    {
        return if arg.starts_with('"') {
            Ok(Statement::PrintText(literal(arg)?))
        } else {
            Ok(Statement::PrintField(identifier(arg)?))
        };
    }
    let body = line
        .strip_suffix(';')
        .ok_or_else(|| "falta ;".to_string())?;
    let chunks: Vec<_> = body.split_whitespace().collect();
    match chunks.as_slice() {
        [target, op, value] => {
            let target = identifier(target)?;
            let value = number(value)?;
            match *op {
                "=" => Ok(Statement::Move { value, target }),
                "+=" => Ok(Statement::Add { value, target }),
                "-=" => Ok(Statement::Subtract { value, target }),
                _ => Err("operador no soportado".into()),
            }
        }
        _ => Err("instrucción CBM no soportada".into()),
    }
}

pub fn emit(p: &Program) -> Result<String> {
    validate(p)?;
    let mut s = format!("program {} {{\n", p.name);
    for f in &p.fields {
        s.push_str(&format!(
            "    uint({}) {} = {};\n",
            f.digits, f.name, f.initial
        ));
    }
    s.push_str("    main {\n");
    for stmt in &p.statements {
        let line = match stmt {
            Statement::PrintText(v) => format!("print(\"{v}\");"),
            Statement::PrintField(v) => format!("print({v});"),
            Statement::Move { value, target } => format!("{target} = {value};"),
            Statement::Add { value, target } => format!("{target} += {value};"),
            Statement::Subtract { value, target } => format!("{target} -= {value};"),
        };
        s.push_str(&format!("        {line}\n"));
    }
    s.push_str("    }\n}\n");
    Ok(s)
}
