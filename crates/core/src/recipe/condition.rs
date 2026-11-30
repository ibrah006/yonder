//! The tiny language of a recipe's `if` and `show_if`: `shorebird`,
//! `target == 'windows'`, `target in ['apk', 'appbundle'] and not obfuscate`.
//!
//! Yonder evaluates it itself; nothing reaches a shell. Names are option ids or
//! `platform` (the machine's OS: `windows`, `macos`, `linux`).

use std::collections::BTreeMap;
use std::fmt;

/// A value an option (or `platform`) has.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Bool(bool),
    Text(String),
    Number(f64),
    List(Vec<Value>),
    /// An option that has no value (hidden, or optional and left empty).
    None,
}

impl Value {
    /// How a value reads as a condition: true, non-empty text or list, non-zero.
    pub fn truthy(&self) -> bool {
        match self {
            Value::Bool(b) => *b,
            Value::Text(t) => !t.is_empty(),
            Value::Number(n) => *n != 0.0,
            Value::List(l) => !l.is_empty(),
            Value::None => false,
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Bool(b) => write!(f, "{b}"),
            Value::Text(t) => f.write_str(t),
            Value::Number(n) => write!(f, "{n}"),
            Value::List(l) => {
                let parts: Vec<String> = l.iter().map(ToString::to_string).collect();
                f.write_str(&parts.join(","))
            }
            Value::None => Ok(()),
        }
    }
}

/// Names and their values, for evaluating conditions.
pub type Scope = BTreeMap<String, Value>;

/// A parsed condition.
#[derive(Debug, Clone, PartialEq)]
pub struct Condition(Expr);

#[derive(Debug, Clone, PartialEq)]
enum Expr {
    Name(String),
    Literal(Value),
    List(Vec<Expr>),
    Not(Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Eq(Box<Expr>, Box<Expr>),
    Ne(Box<Expr>, Box<Expr>),
    In(Box<Expr>, Box<Expr>),
}

impl Condition {
    pub fn parse(text: &str) -> Result<Condition, String> {
        let tokens = tokenize(text)?;
        let mut parser = Parser { tokens, at: 0 };
        let expr = parser.or()?;
        if parser.at != parser.tokens.len() {
            return Err(format!(
                "unexpected {} in `{text}`",
                parser.tokens[parser.at]
            ));
        }
        Ok(Condition(expr))
    }

    /// Whether the condition holds. Unknown names are empty (false).
    pub fn holds(&self, scope: &Scope) -> bool {
        eval(&self.0, scope).truthy()
    }

    /// The names it reads, to check they exist when a recipe is loaded.
    pub fn names(&self) -> Vec<String> {
        let mut out = Vec::new();
        collect(&self.0, &mut out);
        out
    }
}

fn collect(expr: &Expr, out: &mut Vec<String>) {
    match expr {
        Expr::Name(n) => out.push(n.clone()),
        Expr::Literal(_) => {}
        Expr::List(items) => items.iter().for_each(|e| collect(e, out)),
        Expr::Not(e) => collect(e, out),
        Expr::And(a, b) | Expr::Or(a, b) | Expr::Eq(a, b) | Expr::Ne(a, b) | Expr::In(a, b) => {
            collect(a, out);
            collect(b, out);
        }
    }
}

fn eval(expr: &Expr, scope: &Scope) -> Value {
    match expr {
        Expr::Name(n) => scope.get(n).cloned().unwrap_or(Value::None),
        Expr::Literal(v) => v.clone(),
        Expr::List(items) => Value::List(items.iter().map(|e| eval(e, scope)).collect()),
        Expr::Not(e) => Value::Bool(!eval(e, scope).truthy()),
        Expr::And(a, b) => Value::Bool(eval(a, scope).truthy() && eval(b, scope).truthy()),
        Expr::Or(a, b) => Value::Bool(eval(a, scope).truthy() || eval(b, scope).truthy()),
        Expr::Eq(a, b) => Value::Bool(eval(a, scope) == eval(b, scope)),
        Expr::Ne(a, b) => Value::Bool(eval(a, scope) != eval(b, scope)),
        Expr::In(a, b) => {
            let needle = eval(a, scope);
            Value::Bool(match eval(b, scope) {
                Value::List(items) => items.contains(&needle),
                Value::Text(hay) => matches!(&needle, Value::Text(n) if hay.contains(n.as_str())),
                _ => false,
            })
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Name(String),
    Text(String),
    Number(f64),
    Eq,
    Ne,
    Open,
    Close,
    OpenList,
    CloseList,
    Comma,
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Token::Name(n) => write!(f, "`{n}`"),
            Token::Text(t) => write!(f, "'{t}'"),
            Token::Number(n) => write!(f, "{n}"),
            Token::Eq => f.write_str("`==`"),
            Token::Ne => f.write_str("`!=`"),
            Token::Open => f.write_str("`(`"),
            Token::Close => f.write_str("`)`"),
            Token::OpenList => f.write_str("`[`"),
            Token::CloseList => f.write_str("`]`"),
            Token::Comma => f.write_str("`,`"),
        }
    }
}

fn tokenize(text: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(&c) = chars.peek() {
        match c {
            ' ' | '\t' | '\n' => {
                chars.next();
            }
            '(' => push(&mut chars, &mut tokens, Token::Open),
            ')' => push(&mut chars, &mut tokens, Token::Close),
            '[' => push(&mut chars, &mut tokens, Token::OpenList),
            ']' => push(&mut chars, &mut tokens, Token::CloseList),
            ',' => push(&mut chars, &mut tokens, Token::Comma),
            '=' | '!' => {
                chars.next();
                if chars.next() != Some('=') {
                    return Err(format!("`{c}` must be followed by `=` in `{text}`"));
                }
                tokens.push(if c == '=' { Token::Eq } else { Token::Ne });
            }
            '\'' | '"' => {
                chars.next();
                let mut value = String::new();
                loop {
                    match chars.next() {
                        Some(q) if q == c => break,
                        Some(ch) => value.push(ch),
                        None => return Err(format!("unclosed text in `{text}`")),
                    }
                }
                tokens.push(Token::Text(value));
            }
            c if c.is_ascii_digit() || c == '-' => {
                let mut number = String::new();
                while let Some(&d) = chars.peek() {
                    if d.is_ascii_digit() || d == '.' || (number.is_empty() && d == '-') {
                        number.push(d);
                        chars.next();
                    } else {
                        break;
                    }
                }
                let n = number
                    .parse()
                    .map_err(|_| format!("`{number}` isn't a number in `{text}`"))?;
                tokens.push(Token::Number(n));
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let mut name = String::new();
                while let Some(&d) = chars.peek() {
                    if d.is_ascii_alphanumeric() || d == '_' || d == '.' {
                        name.push(d);
                        chars.next();
                    } else {
                        break;
                    }
                }
                tokens.push(Token::Name(name));
            }
            other => return Err(format!("unexpected `{other}` in `{text}`")),
        }
    }
    Ok(tokens)
}

fn push(
    chars: &mut std::iter::Peekable<std::str::Chars<'_>>,
    tokens: &mut Vec<Token>,
    token: Token,
) {
    chars.next();
    tokens.push(token);
}

struct Parser {
    tokens: Vec<Token>,
    at: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.at)
    }

    fn word(&self, w: &str) -> bool {
        matches!(self.peek(), Some(Token::Name(n)) if n == w)
    }

    fn word_at(&self, offset: usize, w: &str) -> bool {
        matches!(self.tokens.get(self.at + offset), Some(Token::Name(n)) if n == w)
    }

    fn or(&mut self) -> Result<Expr, String> {
        let mut left = self.and()?;
        while self.word("or") {
            self.at += 1;
            left = Expr::Or(Box::new(left), Box::new(self.and()?));
        }
        Ok(left)
    }

    fn and(&mut self) -> Result<Expr, String> {
        let mut left = self.not()?;
        while self.word("and") {
            self.at += 1;
            left = Expr::And(Box::new(left), Box::new(self.not()?));
        }
        Ok(left)
    }

    fn not(&mut self) -> Result<Expr, String> {
        if self.word("not") {
            self.at += 1;
            return Ok(Expr::Not(Box::new(self.not()?)));
        }
        self.compare()
    }

    fn compare(&mut self) -> Result<Expr, String> {
        let left = self.atom()?;
        let op = match self.peek() {
            Some(Token::Eq) => {
                self.at += 1;
                Expr::Eq as fn(Box<Expr>, Box<Expr>) -> Expr
            }
            Some(Token::Ne) => {
                self.at += 1;
                Expr::Ne
            }
            _ if self.word("in") => {
                self.at += 1;
                Expr::In
            }
            _ if self.word("not") && self.word_at(1, "in") => {
                self.at += 2;
                let right = self.atom()?;
                return Ok(Expr::Not(Box::new(Expr::In(
                    Box::new(left),
                    Box::new(right),
                ))));
            }
            _ => return Ok(left),
        };
        let right = self.atom()?;
        Ok(op(Box::new(left), Box::new(right)))
    }

    fn atom(&mut self) -> Result<Expr, String> {
        let token = self
            .tokens
            .get(self.at)
            .cloned()
            .ok_or_else(|| "the condition ends too early".to_string())?;
        self.at += 1;
        Ok(match token {
            Token::Name(n) if n == "true" => Expr::Literal(Value::Bool(true)),
            Token::Name(n) if n == "false" => Expr::Literal(Value::Bool(false)),
            Token::Name(n) if matches!(n.as_str(), "and" | "or" | "not" | "in") => {
                return Err(format!("`{n}` needs something before it"));
            }
            Token::Name(n) => Expr::Name(n),
            Token::Text(t) => Expr::Literal(Value::Text(t)),
            Token::Number(n) => Expr::Literal(Value::Number(n)),
            Token::Open => {
                let inner = self.or()?;
                if self.peek() != Some(&Token::Close) {
                    return Err("a `(` isn't closed".into());
                }
                self.at += 1;
                inner
            }
            Token::OpenList => {
                let mut items = Vec::new();
                while self.peek() != Some(&Token::CloseList) {
                    items.push(self.atom()?);
                    match self.peek() {
                        Some(Token::Comma) => self.at += 1,
                        Some(Token::CloseList) => {}
                        _ => return Err("a `[` list isn't closed".into()),
                    }
                }
                self.at += 1;
                Expr::List(items)
            }
            other => return Err(format!("unexpected {other}")),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scope() -> Scope {
        Scope::from([
            ("target".into(), Value::Text("windows".into())),
            ("shorebird".into(), Value::Bool(true)),
            ("obfuscate".into(), Value::Bool(false)),
            ("platform".into(), Value::Text("windows".into())),
            ("defines".into(), Value::List(vec![])),
        ])
    }

    fn holds(text: &str) -> bool {
        Condition::parse(text).unwrap().holds(&scope())
    }

    #[test]
    fn names_comparisons_and_lists() {
        assert!(holds("shorebird"));
        assert!(!holds("obfuscate"));
        assert!(holds("target == 'windows'"));
        assert!(holds("target != \"web\""));
        assert!(holds("target in ['windows', 'macos']"));
        assert!(holds("target not in ['apk', 'appbundle']"));
        assert!(!holds("defines"));
        assert!(!holds("missing"));
    }

    #[test]
    fn and_binds_tighter_than_or() {
        assert!(holds("obfuscate and shorebird or target == 'windows'"));
        assert!(!holds("obfuscate and (shorebird or target == 'windows')"));
        assert!(holds("not obfuscate and shorebird"));
        assert!(holds("platform == 'windows' and not (target == 'web')"));
    }

    #[test]
    fn mistakes_are_explained() {
        for bad in [
            "",
            "target ==",
            "target = 'x'",
            "(shorebird",
            "['a'",
            "'open",
            "and x",
            "a b",
            "x & y",
        ] {
            assert!(Condition::parse(bad).is_err(), "{bad} should fail");
        }
    }

    #[test]
    fn names_are_listed() {
        let c =
            Condition::parse("target in ['a'] and not shorebird or platform == 'linux'").unwrap();
        assert_eq!(c.names(), ["target", "shorebird", "platform"]);
    }
}
