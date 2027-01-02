use std::cmp::Ordering;
use std::collections::HashMap;

use crate::ast::{Expr, Program, Stmt};
use crate::token::TokenValue;


/// Compares an exact i64 value with an f64 without first rounding the integer
/// to f64. Returns None for NaN, following IEEE-754 comparison semantics.
fn compare_integer_float(integer: i64, float: f64) -> Option<Ordering> {
    if float.is_nan() {
        return None;
    }
    // 2^63 is exactly representable; i64::MAX as f64 rounds up to this value.
    const I64_UPPER_EXCLUSIVE: f64 = 9_223_372_036_854_775_808.0;
    const I64_LOWER_INCLUSIVE: f64 = -9_223_372_036_854_775_808.0;
    if float >= I64_UPPER_EXCLUSIVE {
        return Some(Ordering::Less);
    }
    if float < I64_LOWER_INCLUSIVE {
        return Some(Ordering::Greater);
    }

    let truncated = float.trunc() as i64;
    match integer.cmp(&truncated) {
        Ordering::Equal => {
            if float.fract() > 0.0 { Some(Ordering::Less) }
            else if float.fract() < 0.0 { Some(Ordering::Greater) }
            else { Some(Ordering::Equal) }
        }
        ordering => Some(ordering),
    }
}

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

#[derive(Debug, Clone)]
struct Function {
    parameters: Vec<String>,
    body: Vec<Stmt>,
}

#[derive(Debug, Clone, PartialEq)]
enum Flow {
    Continue,
    Return(Value),
}

/// Small tree-walk runtime used as LOQ's semantic reference implementation.
#[derive(Debug)]
pub struct Interpreter {
    scopes: Vec<HashMap<String, Binding>>,
    functions: HashMap<String, Function>,
}

impl Default for Interpreter {
    fn default() -> Self { Self::new() }
}

impl Interpreter {
    pub fn new() -> Self {
        Self { scopes: vec![HashMap::new()], functions: HashMap::new() }
    }

    /// Executes a parsed program and returns values of expression statements.
    pub fn execute(&mut self, program: &Program) -> Result<Vec<Value>, RuntimeError> {
        let mut output = Vec::new();
        for statement in &program.statements {
            match self.execute_statement(statement, &mut output)? {
                Flow::Continue => {}
                Flow::Return(_) => return Err(RuntimeError {
                    message: "return is only valid inside a function".into(),
                }),
            }
        }
        Ok(output)
    }

    fn execute_statement(&mut self, statement: &Stmt, output: &mut Vec<Value>) -> Result<Flow, RuntimeError> {
        match statement {
            Stmt::Function { name, parameters, body } => {
                if self.functions.contains_key(name) {
                    return Err(RuntimeError { message: format!("function '{name}' is already declared") });
                }
                self.functions.insert(name.clone(), Function {
                    parameters: parameters.clone(),
                    body: body.clone(),
                });
            }
            Stmt::Return(value) => {
                let value = match value {
                    Some(expression) => self.evaluate(expression)?,
                    None => Value::Null,
                };
                return Ok(Flow::Return(value));
            }
            Stmt::Variable { name, mutable, initializer } => {
                if self.scopes.last().unwrap().contains_key(name) {
                    return Err(RuntimeError { message: format!("'{name}' is already declared in this scope") });
                }
                let value = match initializer {
                    Some(expr) => self.evaluate(expr)?,
                    None => Value::Null,
                };
                self.scopes.last_mut().unwrap().insert(name.clone(), Binding { value, mutable: *mutable });
            }
            Stmt::Expression(expr) => {
                let value = self.evaluate(expr)?;
                output.push(value);
            }
            Stmt::Block(statements) => {
                self.scopes.push(HashMap::new());
                let result = (|| {
                    for statement in statements {
                        let flow = self.execute_statement(statement, output)?;
                        if flow != Flow::Continue { return Ok(flow); }
                    }
                    Ok(Flow::Continue)
                })();
                self.scopes.pop();
                return result;
            }
            Stmt::If { condition, then_branch, else_branch } => {
                let flow = match self.evaluate(condition)? {
                    Value::Boolean(true) => self.execute_statement(then_branch, output)?,
                    Value::Boolean(false) => {
                        if let Some(branch) = else_branch {
                            self.execute_statement(branch, output)?
                        } else {
                            Flow::Continue
                        }
                    }
                    value => return Err(RuntimeError {
                        message: format!("if condition must be boolean, got {value}"),
                    }),
                };
                if flow != Flow::Continue { return Ok(flow); }
            }
            Stmt::While { condition, body } => loop {
                match self.evaluate(condition)? {
                    Value::Boolean(true) => {
                        let flow = self.execute_statement(body, output)?;
                        if flow != Flow::Continue { return Ok(flow); }
                    }
                    Value::Boolean(false) => break,
                    value => return Err(RuntimeError {
                        message: format!("while condition must be boolean, got {value}"),
                    }),
                }
            }
        }
        Ok(Flow::Continue)
    }

    fn evaluate(&mut self, expr: &Expr) -> Result<Value, RuntimeError> {
        match expr {
            Expr::Call { callee, arguments } => {
                let Expr::Identifier(name) = callee.as_ref() else {
                    return Err(RuntimeError { message: "only named functions can be called".into() });
                };
                let function = self.functions.get(name).cloned()
                    .ok_or_else(|| RuntimeError { message: format!("undefined function '{name}'") })?;
                if arguments.len() != function.parameters.len() {
                    return Err(RuntimeError { message: format!(
                        "function '{name}' expects {} argument(s), got {}",
                        function.parameters.len(), arguments.len()
                    ) });
                }
                let mut values = Vec::with_capacity(arguments.len());
                for argument in arguments {
                    values.push(self.evaluate(argument)?);
                }
                // Keep the global environment, but hide the caller's local frames.
                // This gives functions lexical global scope rather than dynamic scope.
                let caller_scopes = self.scopes.split_off(1);
                self.scopes.push(HashMap::new());
                for (parameter, value) in function.parameters.iter().zip(values) {
                    self.scopes.last_mut().unwrap().insert(parameter.clone(),
                        Binding { value, mutable: true });
                }
                let result = (|| {
                    let mut function_output = Vec::new();
                    let mut returned = Value::Null;
                    for statement in &function.body {
                        match self.execute_statement(statement, &mut function_output)? {
                            Flow::Continue => {}
                            Flow::Return(value) => { returned = value; break; }
                        }
                    }
                    Ok(returned)
                })();
                self.scopes.pop();
                self.scopes.extend(caller_scopes);
                result
            }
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
                "/" if a == i64::MIN && b == -1 => Err(RuntimeError { message: "integer overflow".into() }),
                "/" if a % b == 0 => a.checked_div(b).map(Integer).ok_or_else(|| RuntimeError { message: "integer overflow".into() }),
                "/" => Ok(Float(a as f64 / b as f64)),
                "%" if b == 0 => Err(RuntimeError { message: "remainder by zero".into() }),
                "%" => a.checked_rem(b).map(Integer).ok_or_else(|| RuntimeError { message: "integer overflow".into() }),
                "==" => Ok(Boolean(a == b)), "!=" => Ok(Boolean(a != b)),
                "<" => Ok(Boolean(a < b)), "<=" => Ok(Boolean(a <= b)),
                ">" => Ok(Boolean(a > b)), ">=" => Ok(Boolean(a >= b)),
                _ => Err(error()),
            },
            (Integer(a), Float(b)) => {
                let ordering = compare_integer_float(a, b);
                match op {
                    "+" => Ok(Float(a as f64 + b)), "-" => Ok(Float(a as f64 - b)),
                    "*" => Ok(Float(a as f64 * b)),
                    "/" if b == 0.0 => Err(RuntimeError { message: "division by zero".into() }),
                    "/" => Ok(Float(a as f64 / b)),
                    "%" if b == 0.0 => Err(RuntimeError { message: "remainder by zero".into() }),
                    "%" => Ok(Float((a as f64) % b)),
                    "==" => Ok(Boolean(ordering == Some(Ordering::Equal))),
                    "!=" => Ok(Boolean(ordering != Some(Ordering::Equal))),
                    "<" => Ok(Boolean(ordering == Some(Ordering::Less))),
                    "<=" => Ok(Boolean(matches!(ordering, Some(Ordering::Less | Ordering::Equal)))),
                    ">" => Ok(Boolean(ordering == Some(Ordering::Greater))),
                    ">=" => Ok(Boolean(matches!(ordering, Some(Ordering::Greater | Ordering::Equal)))),
                    _ => Err(error()),
                }
            }
            (Float(a), Integer(b)) => {
                let ordering = compare_integer_float(b, a).map(Ordering::reverse);
                match op {
                    "+" => Ok(Float(a + b as f64)), "-" => Ok(Float(a - b as f64)),
                    "*" => Ok(Float(a * b as f64)),
                    "/" if b == 0 => Err(RuntimeError { message: "division by zero".into() }),
                    "/" => Ok(Float(a / b as f64)),
                    "%" if b == 0 => Err(RuntimeError { message: "remainder by zero".into() }),
                    "%" => Ok(Float(a % b as f64)),
                    "==" => Ok(Boolean(ordering == Some(Ordering::Equal))),
                    "!=" => Ok(Boolean(ordering != Some(Ordering::Equal))),
                    "<" => Ok(Boolean(ordering == Some(Ordering::Less))),
                    "<=" => Ok(Boolean(matches!(ordering, Some(Ordering::Less | Ordering::Equal)))),
                    ">" => Ok(Boolean(ordering == Some(Ordering::Greater))),
                    ">=" => Ok(Boolean(matches!(ordering, Some(Ordering::Greater | Ordering::Equal)))),
                    _ => Err(error()),
                }
            }
            (Float(a), Float(b)) => match op {
                "+" => Ok(Float(a + b)), "-" => Ok(Float(a - b)), "*" => Ok(Float(a * b)),
                "/" if b == 0.0 => Err(RuntimeError { message: "division by zero".into() }),
                "/" => Ok(Float(a / b)), "%" if b == 0.0 => Err(RuntimeError { message: "remainder by zero".into() }),
                "%" => Ok(Float(a % b)), "==" => Ok(Boolean(a == b)), "!=" => Ok(Boolean(a != b)),
                "<" => Ok(Boolean(a < b)), "<=" => Ok(Boolean(a <= b)),
                ">" => Ok(Boolean(a > b)), ">=" => Ok(Boolean(a >= b)), _ => Err(error()),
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
    fn mixed_numeric_comparison_preserves_large_integer_precision() {
        assert_eq!(run("9007199254740993 == 9007199254740992.0;").unwrap(),
            vec![Value::Boolean(false)]);
        assert_eq!(run("9007199254740993 > 9007199254740992.0;").unwrap(),
            vec![Value::Boolean(true)]);
        assert_eq!(run("9007199254740992.0 == 9007199254740993;").unwrap(),
            vec![Value::Boolean(false)]);
    }

    #[test]
    fn mixed_numeric_comparison_handles_fractional_values() {
        assert_eq!(run("2 < 2.5; 3 > 2.5; 2 == 2.0;").unwrap(),
            vec![Value::Boolean(true), Value::Boolean(true), Value::Boolean(true)]);
    }

    #[test]
    fn compare_integer_float_handles_i64_boundaries() {
        const I64_UPPER_EXCLUSIVE: f64 = 9_223_372_036_854_775_808.0;
        const I64_LOWER_INCLUSIVE: f64 = -9_223_372_036_854_775_808.0;
        const BELOW_UPPER: f64 = 9_223_372_036_854_774_784.0;
        const ABOVE_LOWER: f64 = -9_223_372_036_854_774_784.0;

        assert_eq!(compare_integer_float(i64::MAX, I64_UPPER_EXCLUSIVE), Some(Ordering::Less));
        assert_eq!(compare_integer_float(i64::MAX, BELOW_UPPER), Some(Ordering::Greater));
        assert_eq!(compare_integer_float(i64::MIN, I64_LOWER_INCLUSIVE), Some(Ordering::Equal));
        assert_eq!(compare_integer_float(i64::MIN, ABOVE_LOWER), Some(Ordering::Less));
        assert_eq!(compare_integer_float(i64::MAX, f64::INFINITY), Some(Ordering::Less));
        assert_eq!(compare_integer_float(i64::MIN, f64::NEG_INFINITY), Some(Ordering::Greater));
    }

    #[test]
    fn compare_integer_float_handles_nan_and_signed_zero() {
        assert_eq!(compare_integer_float(0, f64::NAN), None);
        assert_eq!(compare_integer_float(0, 0.0), Some(Ordering::Equal));
        assert_eq!(compare_integer_float(0, -0.0), Some(Ordering::Equal));
        assert_eq!(compare_integer_float(1, -0.0), Some(Ordering::Greater));
        assert_eq!(compare_integer_float(-1, 0.0), Some(Ordering::Less));
    }

    #[test]
    fn compare_integer_float_handles_positive_and_negative_fractions() {
        assert_eq!(compare_integer_float(2, 2.5), Some(Ordering::Less));
        assert_eq!(compare_integer_float(3, 2.5), Some(Ordering::Greater));
        assert_eq!(compare_integer_float(-2, -2.5), Some(Ordering::Greater));
        assert_eq!(compare_integer_float(-3, -2.5), Some(Ordering::Less));
        assert_eq!(compare_integer_float(-2, -2.0), Some(Ordering::Equal));
    }

    #[test]
    fn mixed_numeric_comparison_handles_i64_edges() {
        assert_eq!(
            run("9223372036854775807 < 9223372036854775808.0; -9223372036854775807 - 1 == -9223372036854775808.0;").unwrap(),
            vec![Value::Boolean(true), Value::Boolean(true)]
        );
        assert_eq!(
            run("9223372036854775808.0 > 9223372036854775807; -9223372036854775808.0 == -9223372036854775807 - 1;").unwrap(),
            vec![Value::Boolean(true), Value::Boolean(true)]
        );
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
    fn reports_integer_division_overflow() {
        assert_eq!(
            run("(-9223372036854775807 - 1) / -1;").unwrap_err().message,
            "integer overflow"
        );
    }

    #[test]
    fn reports_integer_remainder_overflow() {
        assert_eq!(
            run("(-9223372036854775807 - 1) % -1;").unwrap_err().message,
            "integer overflow"
        );
    }

    #[test]
    fn reports_integer_addition_overflow() {
        assert_eq!(
            run("9223372036854775807 + 1;").unwrap_err().message,
            "integer overflow"
        );
        assert_eq!(
            run("(-9223372036854775807 - 1) + (-1);").unwrap_err().message,
            "integer overflow"
        );
    }

    #[test]
    fn reports_integer_subtraction_overflow() {
        assert_eq!(
            run("(-9223372036854775807 - 1) - 1;").unwrap_err().message,
            "integer overflow"
        );
        assert_eq!(
            run("9223372036854775807 - (-1);").unwrap_err().message,
            "integer overflow"
        );
    }

    #[test]
    fn reports_integer_multiplication_overflow() {
        assert_eq!(
            run("9223372036854775807 * 2;").unwrap_err().message,
            "integer overflow"
        );
        assert_eq!(
            run("(-9223372036854775807 - 1) * -1;").unwrap_err().message,
            "integer overflow"
        );
    }

    #[test]
    fn reports_integer_negation_overflow() {
        assert_eq!(
            run("-(-9223372036854775807 - 1);").unwrap_err().message,
            "integer overflow"
        );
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
    fn executes_if_branch_and_skips_else() {
        assert_eq!(run("let value = 0; if (true) { value = 1; } else { value = 2; } value;").unwrap(),
            vec![Value::Integer(1), Value::Integer(1)]);
    }

    #[test]
    fn executes_else_branch_when_condition_is_false() {
        assert_eq!(run("if (false) 1; else 2;").unwrap(), vec![Value::Integer(2)]);
    }

    #[test]
    fn if_without_else_can_skip_branch() {
        assert_eq!(run("if (false) 1; 3;").unwrap(), vec![Value::Integer(3)]);
    }

    #[test]
    fn nested_if_uses_nearest_else() {
        assert_eq!(run("if (true) if (false) 1; else 2;").unwrap(), vec![Value::Integer(2)]);
    }

    #[test]
    fn rejects_non_boolean_if_condition() {
        assert!(run("if (1) 2;").unwrap_err().message.contains("if condition must be boolean"));
    }

    #[test]
    fn if_block_scope_does_not_leak() {
        assert!(run("if (true) { let hidden = 7; } hidden;").unwrap_err().message.contains("undefined variable"));
    }

    #[test]
    fn while_repeats_until_condition_becomes_false() {
        assert_eq!(run("let i = 0; while (i < 3) { i = i + 1; } i;").unwrap(),
            vec![Value::Integer(1), Value::Integer(2), Value::Integer(3), Value::Integer(3)]);
    }

    #[test]
    fn while_false_skips_body() {
        assert_eq!(run("let i = 0; while (false) { i = 1; } i;").unwrap(), vec![Value::Integer(0)]);
    }

    #[test]
    fn while_requires_boolean_condition() {
        assert!(run("while (1) 2;").unwrap_err().message.contains("while condition must be boolean"));
    }

    #[test]
    fn while_body_block_scope_is_recreated_per_iteration() {
        assert_eq!(run("let i = 0; while (i < 2) { let local = i; i = i + 1; } i;").unwrap(),
            vec![Value::Integer(1), Value::Integer(2), Value::Integer(2)]);
    }

    #[test]
    fn calls_functions_with_parameters_and_returns_values() {
        assert_eq!(run("fn add(a, b) { return a + b; } add(20, 22);").unwrap(),
            vec![Value::Integer(42)]);
    }

    #[test]
    fn supports_zero_argument_functions_and_implicit_null_return() {
        assert_eq!(run("fn empty() { return; } empty();").unwrap(), vec![Value::Null]);
        assert_eq!(run("fn implicit() { 7; } implicit();").unwrap(),
            vec![Value::Null]);
    }

    #[test]
    fn supports_nested_calls_and_recursion() {
        assert_eq!(run("fn twice(x) { return x * 2; } fn sum(a, b) { return a + b; } sum(twice(3), twice(4));").unwrap(),
            vec![Value::Integer(14)]);
        assert_eq!(run("fn factorial(n) { if (n <= 1) { return 1; } return n * factorial(n - 1); } factorial(5);").unwrap(),
            vec![Value::Integer(120)]);
    }

    #[test]
    fn return_propagates_out_of_nested_blocks_and_loops() {
        assert_eq!(run("fn find() { while (true) { if (true) { return 9; } } return 0; } find();").unwrap(),
            vec![Value::Integer(9)]);
    }

    #[test]
    fn function_calls_restore_local_scope() {
        assert_eq!(run("let x = 3; fn change(x) { x = 8; return x; } change(1); x;").unwrap(),
            vec![Value::Integer(8), Value::Integer(3)]);
    }

    #[test]
    fn functions_do_not_capture_or_inherit_caller_local_scopes() {
        assert_eq!(run("let value = 90; { let value = 2; fn read() { return value; } read(); }").unwrap(),
            vec![Value::Integer(90)]);
    }

    #[test]
    fn reports_function_arity_and_unknown_function_errors() {
        assert!(run("fn one(x) { return x; } one();").unwrap_err().message.contains("expects 1 argument"));
        assert!(run("missing();").unwrap_err().message.contains("undefined function"));
    }

    #[test]
    fn rejects_return_outside_function() {
        assert!(run("return 1;").unwrap_err().message.contains("only valid inside a function"));
    }

    #[test]
    fn rejects_duplicate_declarations() {
        assert!(run("let x = 1; let x = 2;").unwrap_err().message.contains("already declared"));
    }
}
