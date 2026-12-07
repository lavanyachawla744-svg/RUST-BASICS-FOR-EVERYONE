use std::fmt;
use std::io::{self, Write};

#[derive(Debug, Clone, Copy)]
enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Pow,
}

#[derive(Debug)]
enum CalcError {
    DivideByZero,
    InvalidNumber(String),
    InvalidOperator(String),
    BadFormat,
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CalcError::DivideByZero => write!(f, "cannot divide by zero"),
            CalcError::InvalidNumber(s) => write!(f, "invalid number: {}", s),
            CalcError::InvalidOperator(s) => write!(f, "invalid operator: {}", s),
            CalcError::BadFormat => write!(f, "use the format: <number> <operator> <number>"),
        }
    }
}

fn parse_op(s: &str) -> Result<Op, CalcError> {
    match s {
        "+" => Ok(Op::Add),
        "-" => Ok(Op::Sub),
        "*" => Ok(Op::Mul),
        "/" => Ok(Op::Div),
        "%" => Ok(Op::Rem),
        "^" => Ok(Op::Pow),
        other => Err(CalcError::InvalidOperator(other.to_string())),
    }
}

fn parse_num(s: &str) -> Result<f64, CalcError> {
    s.parse::<f64>().map_err(|_| CalcError::InvalidNumber(s.to_string()))
}

fn apply(a: f64, op: Op, b: f64) -> Result<f64, CalcError> {
    match op {
        Op::Add => Ok(a + b),
        Op::Sub => Ok(a - b),
        Op::Mul => Ok(a * b),
        Op::Div => {
            if b == 0.0 {
                Err(CalcError::DivideByZero)
            } else {
                Ok(a / b)
            }
        }
        Op::Rem => {
            if b == 0.0 {
                Err(CalcError::DivideByZero)
            } else {
                Ok(a % b)
            }
        }
        Op::Pow => Ok(a.powf(b)),
    }
}

fn evaluate(line: &str) -> Result<f64, CalcError> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() != 3 {
        return Err(CalcError::BadFormat);
    }
    let a = parse_num(parts[0])?;
    let op = parse_op(parts[1])?;
    let b = parse_num(parts[2])?;
    apply(a, op, b)
}

fn main() {
    println!("Simple Calculator");
    println!("Format: 12 + 5   (operators: + - * / % ^)");
    println!("Type 'quit' to exit");

    let mut last: Option<f64> = None;
    let stdin = io::stdin();

    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        let mut line = String::new();
        if stdin.read_line(&mut line).unwrap() == 0 {
            break;
        }
        let line = line.trim();

        match line {
            "" => continue,
            "quit" | "exit" => break,
            "last" => {
                match last {
                    Some(v) => println!("last = {}", v),
                    None => println!("no previous result"),
                }
                continue;
            }
            _ => {}
        }

        match evaluate(line) {
            Ok(v) => {
                println!("= {}", v);
                last = Some(v);
            }
            Err(e) => println!("error: {}", e),
        }
    }

    println!("Bye");
}
