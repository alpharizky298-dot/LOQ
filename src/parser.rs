use crate::ast::{Expr, Program, Stmt};
use crate::token::{Token, TokenKind, TokenValue};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError { pub message: String, pub line: usize, pub column: usize }
impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}: {}", self.line, self.column, self.message)
    }
}

pub struct Parser { tokens: Vec<Token>, current: usize, errors: Vec<ParseError> }
impl Parser {
    pub fn new(mut tokens: Vec<Token>) -> Self {
        if !tokens.last().is_some_and(|token| token.kind == TokenKind::Eof) {
            let (line, column) = tokens.last().map_or((1, 1), |token| {
                (token.line, token.column + token.lexeme.chars().count())
            });
            tokens.push(Token::new(TokenKind::Eof, String::new(), None, line, column));
        }
        Self { tokens, current: 0, errors: Vec::new() }
    }
    pub fn parse(mut self) -> (Program, Vec<ParseError>) {
        let mut program = Program::default();
        while !self.check(TokenKind::Eof) {
            let before = self.current;
            if let Some(statement) = self.declaration() { program.statements.push(statement); }
            else { self.synchronize(); }
            if before == self.current && !self.is_declaration_start() && !self.check(TokenKind::Eof) { self.advance(); }
        }
        (program, self.errors)
    }
    fn declaration(&mut self) -> Option<Stmt> {
        if self.matches(&[TokenKind::Let]) { return self.variable(true); }
        if self.matches(&[TokenKind::Fn]) { return self.function_declaration(); }
        if self.matches(&[TokenKind::Return]) { return self.return_statement(); }
        if self.matches(&[TokenKind::Const]) { return self.variable(false); }
        if self.matches(&[TokenKind::If]) { return self.if_statement(); }
        if self.matches(&[TokenKind::While]) { return self.while_statement(); }
        if self.matches(&[TokenKind::LeftBrace]) { return self.block(); }
        self.expression_statement()
    }
    fn function_declaration(&mut self) -> Option<Stmt> {
        let name_token = self.consume(TokenKind::Identifier, "expected function name")?;
        let name = match name_token.value {
            Some(TokenValue::Identifier(name)) => name,
            _ => name_token.lexeme,
        };
        self.consume(TokenKind::LeftParen, "expected '(' after function name")?;
        let mut parameters = Vec::new();
        if !self.check(TokenKind::RightParen) {
            loop {
                let parameter = self.consume(TokenKind::Identifier, "expected parameter name")?;
                let parameter_name = match parameter.value {
                    Some(TokenValue::Identifier(name)) => name,
                    _ => parameter.lexeme,
                };
                if parameters.contains(&parameter_name) {
                    self.error("duplicate function parameter");
                    return None;
                }
                parameters.push(parameter_name);
                if !self.matches(&[TokenKind::Comma]) { break; }
            }
        }
        self.consume(TokenKind::RightParen, "expected ')' after parameters")?;
        self.consume(TokenKind::LeftBrace, "expected '{' before function body")?;
        let Stmt::Block(body) = self.block()? else { unreachable!() };
        Some(Stmt::Function { name, parameters, body })
    }

    fn return_statement(&mut self) -> Option<Stmt> {
        let value = if self.check(TokenKind::Semicolon) { None } else { Some(self.expression()?) };
        self.consume(TokenKind::Semicolon, "expected ';' after return value")?;
        Some(Stmt::Return(value))
    }

    fn if_statement(&mut self) -> Option<Stmt> {
        self.consume(TokenKind::LeftParen, "expected '(' after 'if'")?;
        let condition = self.expression()?;
        self.consume(TokenKind::RightParen, "expected ')' after if condition")?;
        let then_branch = Box::new(self.statement()?);
        let else_branch = if self.matches(&[TokenKind::Else]) {
            Some(Box::new(self.statement()?))
        } else {
            None
        };
        Some(Stmt::If { condition, then_branch, else_branch })
    }

    fn while_statement(&mut self) -> Option<Stmt> {
        self.consume(TokenKind::LeftParen, "expected '(' after 'while'")?;
        let condition = self.expression()?;
        self.consume(TokenKind::RightParen, "expected ')' after while condition")?;
        let body = Box::new(self.statement()?);
        Some(Stmt::While { condition, body })
    }

    fn statement(&mut self) -> Option<Stmt> {
        if self.matches(&[TokenKind::LeftBrace]) { return self.block(); }
        if self.matches(&[TokenKind::Return]) { return self.return_statement(); }
        if self.matches(&[TokenKind::If]) { return self.if_statement(); }
        if self.matches(&[TokenKind::While]) { return self.while_statement(); }
        self.expression_statement()
    }

    fn block(&mut self) -> Option<Stmt> {
        let mut statements = Vec::new();
        while !self.check(TokenKind::RightBrace) && !self.check(TokenKind::Eof) {
            let before = self.current;
            if let Some(statement) = self.declaration() { statements.push(statement); }
            else { self.synchronize(); }
            if before == self.current
                && !self.is_declaration_start()
                && !self.check(TokenKind::RightBrace)
                && !self.check(TokenKind::Eof)
            {
                self.advance();
            }
        }
        self.consume(TokenKind::RightBrace, "expected '}' after block")?;
        Some(Stmt::Block(statements))
    }

    fn variable(&mut self, mutable: bool) -> Option<Stmt> {
        let token = self.consume(TokenKind::Identifier, "expected variable name")?;
        let initializer = if self.matches(&[TokenKind::Assign]) { Some(self.expression()?) } else { None };
        self.consume(TokenKind::Semicolon, "expected ';' after declaration")?;
        let name = match token.value { Some(TokenValue::Identifier(name)) => name, _ => token.lexeme };
        Some(Stmt::Variable { name, mutable, initializer })
    }
    fn expression_statement(&mut self) -> Option<Stmt> {
        let expression = self.expression()?;
        self.consume(TokenKind::Semicolon, "expected ';' after expression")?;
        Some(Stmt::Expression(expression))
    }
    fn expression(&mut self) -> Option<Expr> { self.assignment() }
    fn assignment(&mut self) -> Option<Expr> {
        let expr = self.logical_or()?;
        if self.matches(&[TokenKind::Assign]) {
            let value = self.assignment()?;
            if let Expr::Identifier(name) = expr {
                return Some(Expr::Assign { name, value: Box::new(value) });
            }
            self.error("invalid assignment target");
        }
        Some(expr)
    }
    fn logical_or(&mut self) -> Option<Expr> {
        let mut expr = self.logical_and()?;
        while self.matches(&[TokenKind::Or]) {
            let operator = self.previous().lexeme.clone();
            let right = self.logical_and()?;
            expr = Expr::Logical { left: Box::new(expr), operator, right: Box::new(right) };
        }
        Some(expr)
    }
    fn logical_and(&mut self) -> Option<Expr> {
        let mut expr = self.equality()?;
        while self.matches(&[TokenKind::And]) {
            let operator = self.previous().lexeme.clone();
            let right = self.equality()?;
            expr = Expr::Logical { left: Box::new(expr), operator, right: Box::new(right) };
        }
        Some(expr)
    }
    fn equality(&mut self) -> Option<Expr> {
        let mut expr = self.comparison()?;
        while self.matches(&[TokenKind::Equal, TokenKind::NotEqual]) {
            let operator = self.previous().lexeme.clone();
            let right = self.comparison()?;
            expr = Expr::Binary { left: Box::new(expr), operator, right: Box::new(right) };
        }
        Some(expr)
    }
    fn comparison(&mut self) -> Option<Expr> {
        let mut expr = self.term()?;
        while self.matches(&[TokenKind::Less, TokenKind::LessEqual, TokenKind::Greater, TokenKind::GreaterEqual]) {
            let operator = self.previous().lexeme.clone();
            let right = self.term()?;
            expr = Expr::Binary { left: Box::new(expr), operator, right: Box::new(right) };
        }
        Some(expr)
    }
    fn term(&mut self) -> Option<Expr> {
        let mut expr = self.factor()?;
        while self.matches(&[TokenKind::Plus, TokenKind::Minus]) {
            let operator = self.previous().lexeme.clone();
            let right = self.factor()?;
            expr = Expr::Binary { left: Box::new(expr), operator, right: Box::new(right) };
        }
        Some(expr)
    }
    fn factor(&mut self) -> Option<Expr> {
        let mut expr = self.unary()?;
        while self.matches(&[TokenKind::Star, TokenKind::Slash, TokenKind::Percent]) {
            let operator = self.previous().lexeme.clone();
            let right = self.unary()?;
            expr = Expr::Binary { left: Box::new(expr), operator, right: Box::new(right) };
        }
        Some(expr)
    }
    fn unary(&mut self) -> Option<Expr> {
        if self.matches(&[TokenKind::Bang, TokenKind::Minus, TokenKind::Plus]) {
            let operator = self.previous().lexeme.clone();
            return Some(Expr::Unary { operator, right: Box::new(self.unary()?) });
        }
        self.call()
    }
    fn call(&mut self) -> Option<Expr> {
        let mut expr = self.primary()?;
        loop {
            if self.matches(&[TokenKind::LeftParen]) {
                let mut arguments = Vec::new();
                if !self.check(TokenKind::RightParen) {
                    loop {
                        arguments.push(self.expression()?);
                        if !self.matches(&[TokenKind::Comma]) { break; }
                    }
                }
                self.consume(TokenKind::RightParen, "expected ')' after arguments")?;
                expr = Expr::Call { callee: Box::new(expr), arguments };
            } else {
                break;
            }
        }
        Some(expr)
    }
    fn primary(&mut self) -> Option<Expr> {
        if self.matches(&[TokenKind::True]) { return Some(Expr::Literal(TokenValue::Boolean(true))); }
        if self.matches(&[TokenKind::False]) { return Some(Expr::Literal(TokenValue::Boolean(false))); }
        if self.matches(&[TokenKind::Null]) { return Some(Expr::Literal(TokenValue::Null)); }
        if self.matches(&[TokenKind::Integer, TokenKind::Float, TokenKind::String]) {
            let token = self.previous();
            if let Some(value) = token.value.clone() {
                return Some(Expr::Literal(value));
            }
            self.errors.push(ParseError {
                message: format!("invalid {:?} literal", token.kind).to_lowercase(),
                line: token.line,
                column: token.column,
            });
            return None;
        }
        if self.matches(&[TokenKind::Identifier]) {
            let token = self.previous();
            return Some(Expr::Identifier(match &token.value {
                Some(TokenValue::Identifier(name)) => name.clone(), _ => token.lexeme.clone()
            }));
        }
        if self.matches(&[TokenKind::LeftParen]) {
            let expr = self.expression()?;
            self.consume(TokenKind::RightParen, "expected ')' after expression")?;
            return Some(Expr::Grouping(Box::new(expr)));
        }
        self.error("expected expression");
        None
    }
    fn matches(&mut self, kinds: &[TokenKind]) -> bool {
        if kinds.iter().any(|kind| self.check(*kind)) { self.advance(); true } else { false }
    }
    fn check(&self, kind: TokenKind) -> bool { self.peek().kind == kind }
    fn advance(&mut self) -> &Token {
        if !self.check(TokenKind::Eof) {
            self.current = (self.current + 1).min(self.tokens.len() - 1);
        }
        self.previous()
    }
    fn peek(&self) -> &Token { &self.tokens[self.current.min(self.tokens.len() - 1)] }
    fn previous(&self) -> &Token {
        &self.tokens[self.current.saturating_sub(1).min(self.tokens.len() - 1)]
    }
    fn consume(&mut self, kind: TokenKind, message: &str) -> Option<Token> {
        if self.check(kind) { Some(self.advance().clone()) } else { self.error(message); None }
    }
    fn error(&mut self, message: &str) {
        self.errors.push(ParseError { message: message.into(), line: self.peek().line, column: self.peek().column });
    }
    fn is_declaration_start(&self) -> bool {
        matches!(self.peek().kind, TokenKind::Let | TokenKind::Const | TokenKind::Fn | TokenKind::Return | TokenKind::If | TokenKind::While)
    }
    fn synchronize(&mut self) {
        if self.is_declaration_start() || self.check(TokenKind::RightBrace) || self.check(TokenKind::Eof) {
            return;
        }
        self.advance();
        while !self.check(TokenKind::Eof) {
            if self.previous().kind == TokenKind::Semicolon { return; }
            if self.is_declaration_start() || self.check(TokenKind::RightBrace) { return; }
            self.advance();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;
    fn parse(source: &str) -> (Program, Vec<ParseError>) {
        let (tokens, lex_errors) = Lexer::new(source).tokenize();
        assert!(lex_errors.is_empty());
        Parser::new(tokens).parse()
    }
    #[test]
    fn precedence() {
        let (program, errors) = parse("let answer=1+2*3;");
        assert!(errors.is_empty());
        let Stmt::Variable { name, initializer: Some(Expr::Binary { operator, right, .. }), .. } = &program.statements[0] else { panic!("expected variable"); };
        assert_eq!(name, "answer"); assert_eq!(operator, "+");
        assert!(matches!(right.as_ref(), Expr::Binary { operator, .. } if operator == "*"));
    }
    #[test]
    fn logical_precedence() {
        let (program, errors) = parse("true || false && false;");
        assert!(errors.is_empty());
        let Stmt::Expression(Expr::Logical { operator, right, .. }) = &program.statements[0] else { panic!("expected logical expression"); };
        assert_eq!(operator, "||");
        assert!(matches!(right.as_ref(), Expr::Logical { operator, .. } if operator == "&&"));
    }
    #[test]
    fn assignment_is_right_associative() {
        let (program, errors) = parse("let a = 0; let b = 0; a = b = 3;");
        assert!(errors.is_empty());
        assert!(matches!(&program.statements[2], Stmt::Expression(Expr::Assign { value, .. })
            if matches!(value.as_ref(), Expr::Assign { .. })));
    }
    #[test]
    fn empty_token_stream_parses_without_panicking() {
        let (program, errors) = Parser::new(Vec::new()).parse();
        assert!(program.statements.is_empty());
        assert!(errors.is_empty());
    }

    #[test]
    fn token_stream_without_eof_is_terminated_safely() {
        let (tokens, lex_errors) = Lexer::new("1;").tokenize();
        assert!(lex_errors.is_empty());
        let tokens_without_eof = tokens.into_iter()
            .filter(|token| token.kind != TokenKind::Eof)
            .collect();
        let (program, errors) = Parser::new(tokens_without_eof).parse();
        assert!(errors.is_empty());
        assert_eq!(program.statements.len(), 1);
    }

    #[test]
    fn invalid_numeric_token_value_reports_parse_error_without_panicking() {
        let tokens = vec![
            Token::new(TokenKind::Float, "1.0e9999".into(), None, 1, 1),
            Token::new(TokenKind::Semicolon, ";".into(), None, 1, 8),
            Token::new(TokenKind::Eof, String::new(), None, 1, 9),
        ];
        let (program, errors) = Parser::new(tokens).parse();
        assert!(program.statements.is_empty());
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].message, "invalid float literal");
        assert_eq!((errors[0].line, errors[0].column), (1, 1));
    }

    #[test]
    fn recovers_at_next_top_level_declaration_after_missing_semicolon() {
        let (program, errors) = parse("let broken = 1 let kept = 2;");
        assert!(!errors.is_empty());
        assert_eq!(program.statements.len(), 1);
        assert!(matches!(&program.statements[0], Stmt::Variable { name, .. } if name == "kept"));
    }

    #[test]
    fn recovers_at_next_block_declaration_after_missing_semicolon() {
        let (program, errors) = parse("{ let broken = 1 let kept = 2; }");
        assert!(!errors.is_empty());
        let [Stmt::Block(statements)] = program.statements.as_slice() else {
            panic!("expected one recovered block");
        };
        assert_eq!(statements.len(), 1);
        assert!(matches!(&statements[0], Stmt::Variable { name, .. } if name == "kept"));
    }

    #[test]
    fn previous_token_is_safe_before_any_token_is_consumed() {
        let parser = Parser::new(vec![Token::new(TokenKind::Eof, String::new(), None, 1, 1)]);
        assert_eq!(parser.previous().kind, TokenKind::Eof);
    }

    #[test]
    fn advancing_at_eof_is_safe_and_does_not_move_past_stream() {
        let mut parser = Parser::new(Vec::new());
        assert_eq!(parser.advance().kind, TokenKind::Eof);
        assert_eq!(parser.current, 0);
        assert_eq!(parser.advance().kind, TokenKind::Eof);
        assert_eq!(parser.current, 0);
    }

    #[test]
    fn parses_if_with_else_blocks() {
        let (program, errors) = parse("if (true) { 1; } else { 2; }");
        assert!(errors.is_empty());
        assert!(matches!(program.statements.as_slice(), [Stmt::If { else_branch: Some(_), .. }]));
    }

    #[test]
    fn else_binds_to_nearest_if() {
        let (program, errors) = parse("if (true) if (false) 1; else 2;");
        assert!(errors.is_empty());
        let [Stmt::If { then_branch, else_branch: None, .. }] = program.statements.as_slice() else {
            panic!("expected outer if without else");
        };
        assert!(matches!(then_branch.as_ref(), Stmt::If { else_branch: Some(_), .. }));
    }

    #[test]
    fn reports_missing_if_parentheses() {
        let (_, errors) = parse("if true 1;");
        assert!(!errors.is_empty());
    }

    #[test]
    fn parses_while_with_block_body() {
        let (program, errors) = parse("while (true) { 1; }");
        assert!(errors.is_empty());
        assert!(matches!(program.statements.as_slice(), [Stmt::While { body, .. }] if matches!(body.as_ref(), Stmt::Block(_))));
    }

    #[test]
    fn reports_missing_while_parentheses() {
        let (_, errors) = parse("while true 1;");
        assert!(!errors.is_empty());
    }


    #[test]
    fn parses_function_declaration_with_parameters_and_body() {
        let (program, errors) = parse("fn add(a, b) { return a + b; }");
        assert!(errors.is_empty(), "{errors:?}");
        assert!(matches!(program.statements.as_slice(),
            [Stmt::Function { name, parameters, body }]
            if name == "add" && parameters == &vec!["a".to_string(), "b".to_string()]
                && matches!(body.as_slice(), [Stmt::Return(Some(Expr::Binary { .. }))])));
    }

    #[test]
    fn parses_function_calls_with_nested_arguments() {
        let (program, errors) = parse("add(1, multiply(2, 3));");
        assert!(errors.is_empty(), "{errors:?}");
        assert!(matches!(program.statements.as_slice(),
            [Stmt::Expression(Expr::Call { arguments, .. })]
            if arguments.len() == 2 && matches!(&arguments[1], Expr::Call { .. })));
    }

    #[test]
    fn parses_return_without_value() {
        let (program, errors) = parse("fn stop() { return; }");
        assert!(errors.is_empty(), "{errors:?}");
        assert!(matches!(program.statements.as_slice(),
            [Stmt::Function { body, .. }] if matches!(body.as_slice(), [Stmt::Return(None)])));
    }

    #[test]
    fn rejects_duplicate_function_parameters() {
        let (_, errors) = parse("fn invalid(value, value) { return value; }");
        assert!(errors.iter().any(|error| error.message == "duplicate function parameter"));
    }

    #[test]
    fn missing_semicolon() { let (_, errors) = parse("let x=4"); assert!(!errors.is_empty()); }
}
