//! Semantic representation shared by both syntax adapters.
use std::collections::HashSet;

pub type Result<T> = std::result::Result<T, String>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    pub name: String,
    pub fields: Vec<Field>,
    pub statements: Vec<Statement>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    pub digits: u8,
    pub initial: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Statement {
    PrintText(String),
    PrintField(String),
    Move { value: String, target: String },
    Add { value: String, target: String },
    Subtract { value: String, target: String },
}

pub fn identifier(s: &str) -> Result<String> {
    let mut chars = s.chars();
    if !chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        || !chars.all(|c| c.is_ascii_alphanumeric())
        || s.len() > 30
    {
        return Err(format!("identificador fuera del subconjunto: {s:?}"));
    }
    let name = s.to_ascii_lowercase();
    if [
        "program",
        "main",
        "print",
        "uint",
        "return",
        "if",
        "else",
        "identification",
        "division",
        "programid",
        "data",
        "procedure",
        "display",
        "move",
        "add",
        "subtract",
        "stop",
        "run",
        "value",
        "pic",
        "to",
        "from",
        "end",
        "input",
        "output",
        "file",
        "integer",
        "decimal",
        "string",
        "accept",
        "compute",
        "perform",
        "call",
        "exit",
        "continue",
        "zero",
        "spaces",
        "workingstorage",
    ]
    .contains(&name.as_str())
    {
        return Err(format!("identificador reservado: {s}"));
    }
    Ok(name)
}

pub fn number(s: &str) -> Result<String> {
    if s.is_empty() || s.len() > 18 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("entero no soportado: {s:?}"));
    }
    let canonical = s.trim_start_matches('0');
    Ok(if canonical.is_empty() { "0" } else { canonical }.to_string())
}

pub fn literal(s: &str) -> Result<String> {
    let value = s
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .ok_or_else(|| "se esperaba una cadena entre comillas dobles".to_string())?;
    if value.is_empty()
        || value.len() > 60
        || !value
            .bytes()
            .all(|b| (32..=126).contains(&b) && b != b'"' && b != b'\\')
    {
        return Err("cadena fuera del subconjunto ASCII sin escapes (1–60 caracteres)".into());
    }
    Ok(value.into())
}

pub fn validate(p: &Program) -> Result<()> {
    if identifier(&p.name)? != p.name {
        return Err("nombre de programa no normalizado".into());
    }
    let mut names = HashSet::new();
    for f in &p.fields {
        if identifier(&f.name)? != f.name || !names.insert(f.name.as_str()) {
            return Err(format!("campo duplicado o no normalizado: {}", f.name));
        }
        if !(1..=18).contains(&f.digits)
            || number(&f.initial)? != f.initial
            || f.initial.len() > usize::from(f.digits)
        {
            return Err(format!("valor inicial o ancho inválido: {}", f.name));
        }
    }
    for s in &p.statements {
        let target = match s {
            Statement::PrintText(value) => {
                literal(&format!("\"{value}\""))?;
                continue;
            }
            Statement::PrintField(name) => name,
            Statement::Move { value, target }
            | Statement::Add { value, target }
            | Statement::Subtract { value, target } => {
                if number(value)? != *value {
                    return Err("entero no normalizado".into());
                }
                target
            }
        };
        if !names.contains(target.as_str()) {
            return Err(format!("campo no declarado: {target}"));
        }
    }
    Ok(())
}

pub struct Lines<'a> {
    lines: Vec<(usize, &'a str)>,
    index: usize,
}

impl<'a> Lines<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            lines: input
                .lines()
                .enumerate()
                .filter_map(|(n, line)| {
                    let t = line.trim();
                    (!t.is_empty()).then_some((n + 1, t))
                })
                .collect(),
            index: 0,
        }
    }
    pub fn next_line(&mut self) -> Result<(usize, &'a str)> {
        let result = self
            .lines
            .get(self.index)
            .copied()
            .ok_or_else(|| "fin inesperado del archivo".to_string())?;
        self.index += 1;
        Ok(result)
    }
    pub fn expect(&mut self, expected: &str) -> Result<()> {
        let (n, actual) = self.next_line()?;
        if actual == expected {
            Ok(())
        } else {
            Err(format!(
                "línea {n}: se esperaba {expected:?}, se recibió {actual:?}"
            ))
        }
    }
    pub fn finish(&self) -> Result<()> {
        if let Some((n, _)) = self.lines.get(self.index) {
            Err(format!(
                "línea {n}: contenido no soportado después del final"
            ))
        } else {
            Ok(())
        }
    }
}

pub fn at<T>(n: usize, result: Result<T>) -> Result<T> {
    result.map_err(|e| format!("línea {n}: {e}"))
}
