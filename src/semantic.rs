use std::collections::HashMap;
use crate::ast::{Expr, Program, Stmt};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticError { pub message: String }
impl std::fmt::Display for SemanticError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "semantic error: {}", self.message) }
}
#[derive(Debug, Clone, Copy)]
struct FunctionInfo { arity: usize }

#[derive(Debug, Default)]
pub struct Analyzer {
    scopes: Vec<HashMap<String, bool>>,
    functions: HashMap<String, FunctionInfo>,
    pending_functions: Vec<(Vec<String>, Vec<Stmt>)>,
    in_function: bool,
    errors: Vec<SemanticError>,
}
impl Analyzer {
    pub fn new() -> Self { Self { scopes: vec![HashMap::new()], ..Self::default() } }
    pub fn analyze(mut self, program: &Program) -> Vec<SemanticError> {
        // Analyze top-level statements in source order so early calls cannot
        // see functions that have not been declared yet.
        for stmt in &program.statements { self.statement(stmt); }

        // Function bodies execute later, so resolve their references after
        // all top-level declarations have been collected.
        let mut next_function = 0;
        while next_function < self.pending_functions.len() {
            let (parameters, body) = self.pending_functions[next_function].clone();
            next_function += 1;
            self.function_body(&parameters, &body);
        }
        self.errors
    }
    fn error(&mut self, message: impl Into<String>) { self.errors.push(SemanticError { message: message.into() }); }
    fn declare(&mut self, name: &str, mutable: bool) {
        let scope = self.scopes.last_mut().expect("root scope exists");
        let inserted = if scope.contains_key(name) {
            false
        } else {
            scope.insert(name.into(), mutable);
            true
        };
        if !inserted { self.error(format!("'{name}' is already declared in this scope")); }
    }
    fn binding_mutability(&self, name: &str) -> Option<bool> {
        self.scopes.iter().rev().find_map(|scope| scope.get(name).copied())
    }
    fn exists(&self, name: &str) -> bool { self.binding_mutability(name).is_some() }
    fn statement(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Variable { name, mutable, initializer } => {
                if let Some(expr) = initializer { self.expression(expr); }
                self.declare(name, *mutable);
            }
            Stmt::Function { name, parameters, body } => {
                if self.functions.contains_key(name) {
                    self.error(format!("function '{name}' is already declared"));
                    return;
                }
                self.functions.insert(name.clone(), FunctionInfo { arity: parameters.len() });
                self.pending_functions.push((parameters.clone(), body.clone()));
            }
            Stmt::Return(value) => {
                if !self.in_function { self.error("'return' is only valid inside a function"); }
                if let Some(expr) = value { self.expression(expr); }
            }
            Stmt::Expression(expr) => self.expression(expr),
            Stmt::Block(statements) => {
                self.scopes.push(HashMap::new());
                for statement in statements { self.statement(statement); }
                self.scopes.pop();
            }
            Stmt::If { condition, then_branch, else_branch } => {
                self.expression(condition); self.statement(then_branch);
                if let Some(branch) = else_branch { self.statement(branch); }
            }
            Stmt::While { condition, body } => { self.expression(condition); self.statement(body); }
        }
    }
    fn function_body(&mut self, parameters: &[String], body: &[Stmt]) {
        let was_in_function = self.in_function;
        self.in_function = true;
        self.scopes.push(HashMap::new());
        for parameter in parameters { self.declare(parameter, true); }
        for statement in body { self.statement(statement); }
        self.scopes.pop();
        self.in_function = was_in_function;
    }

    fn expression(&mut self, expr: &Expr) {
        match expr {
            Expr::Literal(_) => {}
            Expr::Identifier(name) => if !self.exists(name) { self.error(format!("undefined variable '{name}'")); },
            Expr::Assign { name, value } => {
                self.expression(value);
                match self.binding_mutability(name) {
                    None => self.error(format!("assignment to undefined variable '{name}'")),
                    Some(false) => self.error(format!("cannot assign to immutable binding '{name}'")),
                    Some(true) => {}
                }
            }
            Expr::Call { callee, arguments } => {
                for arg in arguments { self.expression(arg); }
                if let Expr::Identifier(name) = callee.as_ref() {
                    let arity = self.functions.get(name).map(|info| info.arity);
                    match arity {
                        Some(expected) if expected != arguments.len() => self.error(format!("function '{name}' expects {expected} argument(s), got {}", arguments.len())),
                        Some(_) => {}
                        None => self.error(format!("undefined function '{name}'")),
                    }
                } else { self.expression(callee); self.error("only named functions can be called"); }
            }
            Expr::Unary { right, .. } | Expr::Grouping(right) => self.expression(right),
            Expr::Binary { left, right, .. } | Expr::Logical { left, right, .. } => { self.expression(left); self.expression(right); }
        }
    }
}
pub fn analyze(program: &Program) -> Vec<SemanticError> { Analyzer::new().analyze(program) }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Lexer, Parser};
    fn check(source: &str) -> Vec<SemanticError> {
        let (tokens, lex) = Lexer::new(source).tokenize(); assert!(lex.is_empty());
        let (program, parse) = Parser::new(tokens).parse(); assert!(parse.is_empty());
        analyze(&program)
    }
    #[test] fn accepts_valid_recursive_function() {
        assert!(check("let x = 2; fn fact(n) { if (n <= 1) { return 1; } return n * fact(n - 1); } fact(x);").is_empty());
    }
    #[test] fn finds_unknown_variables() {
        let e=check("missing; absent = 2;");
        assert!(e.iter().any(|x|x.message.contains("undefined variable 'missing'")));
        assert!(e.iter().any(|x|x.message.contains("assignment to undefined variable 'absent'")));
    }
    #[test] fn detects_duplicates_and_allows_shadowing() {
        assert!(check("let x=1; let x=2;").iter().any(|e|e.message.contains("already declared")));
        assert!(check("let x=1; { let x=2; x; }").is_empty());
    }
    #[test] fn detects_unknown_functions_and_wrong_arity() {
        let e=check("fn f(x){return x;} f(); missing();");
        assert!(e.iter().any(|x|x.message.contains("expects 1 argument")));
        assert!(e.iter().any(|x|x.message.contains("undefined function 'missing'")));
    }
    #[test] fn detects_duplicate_function_declarations() {
        let e=check("fn f(x){return x;} fn f(){}");
        assert!(e.iter().any(|x|x.message.contains("function 'f' is already declared")));
    }
    #[test] fn detects_return_outside_function() {
        assert!(check("return 1;").iter().any(|e|e.message.contains("only valid inside a function")));
    }
    #[test] fn rejects_assignment_to_const_bindings() {
        let errors = check("const fixed = 1; fixed = 2;");
        assert!(errors.iter().any(|error|
            error.message == "cannot assign to immutable binding 'fixed'"));
    }
    #[test] fn allows_assignment_to_let_bindings() {
        assert!(check("let changing = 1; changing = 2;").is_empty());
    }
    #[test] fn duplicate_declaration_does_not_change_original_mutability() {
        let errors = check("const fixed = 1; let fixed = 2; fixed = 3;");
        assert!(errors.iter().any(|error|
            error.message == "cannot assign to immutable binding 'fixed'"));
    }
    #[test] fn assignment_uses_nearest_shadowed_binding_mutability() {
        let errors = check("const value = 1; { let value = 2; value = 3; } value;");
        assert!(errors.is_empty(), "{errors:?}");
        let errors = check("let value = 1; { const value = 2; value = 3; }");
        assert!(errors.iter().any(|error|
            error.message == "cannot assign to immutable binding 'value'"));
    }
    #[test] fn function_parameters_do_not_leak() {
        assert!(check("fn echo(value){return value;} echo(1); value;").iter().any(|e|e.message.contains("undefined variable 'value'")));
    }
    #[test] fn function_bodies_can_call_later_top_level_functions() {
        let errors = check("fn first() { return second(); } fn second() { return 42; } first();");
        assert!(errors.is_empty(), "{errors:?}");
    }
    #[test] fn function_bodies_can_reference_later_top_level_globals() {
        let errors = check("fn read_later() { return later; } let later = 7; read_later();");
        assert!(errors.is_empty(), "{errors:?}");
    }
    #[test] fn function_bodies_still_reject_unknown_functions() {
        let errors = check("fn broken() { return missing(); }");
        assert!(errors.iter().any(|error|
            error.message == "undefined function 'missing'"));
    }
    #[test] fn top_level_calls_cannot_use_later_function_declarations() {
        let errors = check("later(); fn later() { return 1; }");
        assert!(errors.iter().any(|error|
            error.message == "undefined function 'later'"));
    }
    #[test] fn deferred_function_body_checks_later_global_const_mutability() {
        let errors = check("fn change() { later = 2; } const later = 1; change();");
        assert!(errors.iter().any(|error|
            error.message == "cannot assign to immutable binding 'later'"));
    }
}