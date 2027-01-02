use crate::token::TokenValue;

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Literal(TokenValue),
    Identifier(String),
    Assign { name: String, value: Box<Expr> },
    Call { callee: Box<Expr>, arguments: Vec<Expr> },
    Unary { operator: String, right: Box<Expr> },
    Binary { left: Box<Expr>, operator: String, right: Box<Expr> },
    Logical { left: Box<Expr>, operator: String, right: Box<Expr> },
    Grouping(Box<Expr>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Variable { name: String, mutable: bool, initializer: Option<Expr> },
    Function { name: String, parameters: Vec<String>, body: Vec<Stmt> },
    Return(Option<Expr>),
    Expression(Expr),
    Block(Vec<Stmt>),
    If { condition: Expr, then_branch: Box<Stmt>, else_branch: Option<Box<Stmt>> },
    While { condition: Expr, body: Box<Stmt> },
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Program {
    pub statements: Vec<Stmt>,
}
