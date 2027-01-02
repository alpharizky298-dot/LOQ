use std::collections::HashMap;

use crate::ast::{Expr, Program, Stmt};
use crate::token::TokenValue;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Integer(i64),
    Float(f64),
    Boolean(bool),
    String(String),
    Null,
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Integer(v) => write!(f, "{v}"),
            Self::Float(v) => write!(f, "{v}"),
            Self::Boolean(v) => write!(f, "{v}"),
            Self::String(v) => write!(f, "{v}"),
            Self::Null => write!(f, "null"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeError {
    pub message: String,
}

impl std::fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "runtime error: {}", self.message)
    }
}

#[derive(Debug, Clone)]
struct Binding {
    value: Value,
    mutable: bool,
}

/// Small tree-walk runtime used as LOQ's semantic reference implementation.
#[derive(Debug)]
pub struct Interpreter {
    scopes: Vec<HashMap<String, Binding>>,
}

impl Default for Interpreter {
    fn default() -> Self { Self::new() }
}

impl Interpreter {
    pub fn new() -> Self {
        Self { scopes: vec![HashMap::new()] }
    }

    /// Executes a parsed program and returns values of expression statements.
    pub fn execute(&mut self, program: &Program) -> Result<Vec<Value>, RuntimeError> {
        let mut output = Vec::new();
        for statement in &program.statements {
            self.execute_statement(statement, &mut output)?;
        }
        Ok(output)
    }

    fn execute_statement(&mut self, statement: &Stmt, output: &mut Vec<Value>) -> Result<(), RuntimeError> {
        match statement {
            Stmt::Variable { name, mutable, initializer } => {
                if self.scopes.last().unwrap().contains_key(name) {
                    return Err(RuntimeError { message: format!("'{name}' is already declared in this scope") });
                }
                let value = match initializer { Some(expr) => self.evaluate(expr)?, None => Value::Null };
                self.scopes.last_mut().unwrap().insert(name.clone(), Binding { value, mutable: *mutable });
            }
            Stmt::Expression(expr) => output.push(self.evaluate(expr)?),
            Stmt::Block(statements) => {
                self.scopes.push(HashMap::new());
                let result = statements.iter().try_for_each(|statement| self.execute_statement(statement, output));
                self.scopes.pop();
                result?;
            }
        }
        Ok(())
    }

    fn evaluate(&mut self, expr: &Expr) -> Result<Value, RuntimeError> {
        match expr {
            Expr::Literal(value) => Ok(match value {
                TokenValue::Integer(v) => Value::Integer(*v),
                TokenValue::Float(v) => Value::Float(*v),
                TokenValue::Boolean(v) => Value::Boolean(*v),
                TokenValue::String(v) => Value::String(v.clone()),
                TokenValue::Null => Value::Null,
                TokenValue::Identifier(v) => return Err(RuntimeError { message: format!("invalid identifier literal '{v}'") }),
            }),
            Expr::Identifier(name) => self.scopes.iter().rev().find_map(|scope| scope.get(name))
                .map(|binding| binding.value.clone())
                .ok_or_else(|| RuntimeError { message: format!("undefined variable '{name}'") }),
            Expr::Assign { name, value } => {
                let next = self.evaluate(value)?;
                let binding = self.scopes.iter_mut().rev().find_map(|scope| scope.get_mut(name))
                    .ok_or_else(|| RuntimeError { message: format!("undefined variable '{name}'") })?;
                if !binding.mutable {
                    return Err(RuntimeError { message: format!("cannot assign to immutable binding '{name}'") });
                }
                binding.value = next.clone();
                Ok(next)
            },
            Expr::Grouping(inner) => self.evaluate(inner),
            Expr::Unary { operator, right } => {
                let value = self.evaluate(right)?;
                match (operator.as_str(), value) {
                    ("-", Value::Integer(v)) => v.checked_neg().map(Value::Integer)
                        .ok_or_else(|| RuntimeError { message: "integer overflow".into() }),
                    ("-", Value::Float(v)) => Ok(Value::Float(-v)),
                    ("+", v @ (Value::Integer(_) | Value::Float(_))) => Ok(v),
                    ("!", Value::Boolean(v)) => Ok(Value::Boolean(!v)),
                    ("!", Value::Null) => Ok(Value::Boolean(true)),
                    ("!", Value::Integer(v)) => Ok(Value::Boolean(v == 0)),
                    ("!", Value::Float(v)) => Ok(Value::Boolean(v == 0.0)),
                    ("!", Value::String(v)) => Ok(Value::Boolean(v.is_empty())),
                    (op, v) => Err(RuntimeError { message: format!("operator '{op}' does not support {v}") }),
                }
            }
            Expr::Logical { left, operator, right } => {
                let lhs = self.evaluate(left)?;
                let Value::Boolean(lhs) = lhs else {
                    return Err(RuntimeError { message: "logical operators require boolean operands".into() });
                };
                match operator.as_str() {
                    "&&" if !lhs => Ok(Value::Boolean(false)),
                    "||" if lhs => Ok(Value::Boolean(true)),
                    "&&" | "||" => match self.evaluate(right)? {
                        Value::Boolean(value) => Ok(Value::Boolean(value)),
                        value => Err(RuntimeError { message: format!("logical operators require boolean operands, got {value}") }),
                    },
                    _ => Err(RuntimeError { message: format!("unknown logical operator '{operator}'") }),
                }
            }
            Expr::Binary { left, operator, right } => {
                let lhs = self.evaluate(left)?;
                let rhs = self.evaluate(right)?;
                self.binary(lhs, operator, rhs)
            }
        }
    }

    fn binary(&self, lhs: Value, op: &str, rhs: Value) -> Result<Value, RuntimeError> {
        use Value::{Boolean, Float, Integer, String as Text};
        let error_message = format!("operator '{op}' cannot be applied to {lhs} and {rhs}");
        let error = || RuntimeError { message: error_message.clone() };
        match (lhs, rhs) {
            (Integer(a), Integer(b)) => match op {
                "+" => a.checked_add(b).map(Integer).ok_or_else(|| RuntimeError { message: "integer overflow".into() }),
                "-" => a.checked_sub(b).map(Integer).ok_or_else(|| RuntimeError { message: "integer overflow".into() }),
                "*" => a.checked_mul(b).map(Integer).ok_or_else(|| RuntimeError { message: "integer overflow".into() }),
                "/" if b == 0 => Err(RuntimeError { message: "division by zero".into() }),
                "/" if a % b == 0 => a.checked_div(b).map(Integer).ok_or_else(|| RuntimeError { message: "integer overflow".into() }),
                "/" => Ok(Float(a as f64 / b as f64)),
                "%" if b == 0 => Err(RuntimeError { message: "remainder by zero".into() }),
                "%" => a.checked_rem(b).map(Integer).ok_or_else(|| RuntimeError { message: "integer overflow".into() }),
                "==" => Ok(Boolean(a == b)), "!=" => Ok(Boolean(a != b)),
                "<" => Ok(Boolean(a < b)), "<=" => Ok(Boolean(a <= b)),
                ">" => Ok(Boolean(a > b)), ">=" => Ok(Boolean(a >= b)),
                _ => Err(error()),
            },
            (a @ (Integer(_) | Float(_)), b @ (Integer(_) | Float(_))) => {
                let number = |v: Value| match v { Integer(n) => n as f64, Float(n) => n, _ => unreachable!() };
                let (a, b) = (number(a), number(b));
                match op {
                    "+" => Ok(Float(a + b)), "-" => Ok(Float(a - b)), "*" => Ok(Float(a * b)),
                    "/" if b == 0.0 => Err(RuntimeError { message: "division by zero".into() }),
                    "/" => Ok(Float(a / b)), "%" if b == 0.0 => Err(RuntimeError { message: "remainder by zero".into() }),
                    "%" => Ok(Float(a % b)), "==" => Ok(Boolean(a == b)), "!=" => Ok(Boolean(a != b)),
                    "<" => Ok(Boolean(a < b)), "<=" => Ok(Boolean(a <= b)),
                    ">" => Ok(Boolean(a > b)), ">=" => Ok(Boolean(a >= b)), _ => Err(error()),
                }
            }
            (Text(a), Text(b)) => match op {
                "+" => Ok(Text(a + &b)), "==" => Ok(Boolean(a == b)), "!=" => Ok(Boolean(a != b)),
                "<" => Ok(Boolean(a < b)), "<=" => Ok(Boolean(a <= b)),
                ">" => Ok(Boolean(a > b)), ">=" => Ok(Boolean(a >= b)), _ => Err(error()),
            },
            (Boolean(a), Boolean(b)) => match op {
                "==" => Ok(Boolean(a == b)), "!=" => Ok(Boolean(a != b)), _ => Err(error()),
            },
            (Value::Null, Value::Null) => match op {
                "==" => Ok(Boolean(true)), "!=" => Ok(Boolean(false)), _ => Err(error()),
            },
            (a, b) => match op {
                "==" => Ok(Boolean(a == b)), "!=" => Ok(Boolean(a != b)), _ => Err(error()),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Lexer, Parser};

    fn run(source: &str) -> Result<Vec<Value>, RuntimeError> {
        let (tokens, lex_errors) = Lexer::new(source).tokenize();
        assert!(lex_errors.is_empty());
        let (program, parse_errors) = Parser::new(tokens).parse();
        assert!(parse_errors.is_empty());
        Interpreter::new().execute(&program)
    }

    #[test]
    fn evaluates_precedence_and_variables() {
        assert_eq!(run("let x = 2 + 3 * 4; x;").unwrap(), vec![Value::Integer(14)]);
    }

    #[test]
    fn evaluates_strings_and_comparisons() {
        assert_eq!(run("const label = \"LOQ\"; label + \" v1\"; 5 >= 3;").unwrap(),
            vec![Value::String("LOQ v1".into()), Value::Boolean(true)]);
    }

    #[test]
    fn reports_undefined_variables() {
        assert!(run("missing;").unwrap_err().message.contains("undefined variable"));
    }

    #[test]
    fn reports_division_by_zero() {
        assert!(run("1 / 0;").unwrap_err().message.contains("division by zero"));
    }

    #[test]
    fn assigns_mutable_variables() {
        assert_eq!(run("let count = 1; count = count + 1; count;").unwrap(),
            vec![Value::Integer(2), Value::Integer(2)]);
    }

    #[test]
    fn rejects_assignment_to_const() {
        assert!(run("const fixed = 1; fixed = 2;").unwrap_err().message.contains("immutable binding"));
    }

    #[test]
    fn rejects_assignment_to_undefined_variable() {
        assert!(run("missing = 2;").unwrap_err().message.contains("undefined variable"));
    }

    #[test]
    fn allows_shadowing_in_nested_scope() {
        assert_eq!(run("let value = 1; { let value = 2; value; } value;").unwrap(), vec![Value::Integer(2), Value::Integer(1)]);
    }

    #[test]
    fn nested_scope_can_update_outer_binding() {
        assert_eq!(run("let total = 1; { total = total + 4; } total;").unwrap(), vec![Value::Integer(5), Value::Integer(5)]);
    }

    #[test]
    fn block_bindings_do_not_escape() {
        assert!(run("{ let hidden = 7; } hidden;").unwrap_err().message.contains("undefined variable"));
    }

    #[test]
    fn rejects_duplicate_declarations() {
        assert!(run("let x = 1; let x = 2;").unwrap_err().message.contains("already declared"));
    }
}
