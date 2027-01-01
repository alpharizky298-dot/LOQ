use crate::ast::{Expr,Program,Stmt}; use crate::token::{Token,TokenKind,TokenValue};
#[derive(Debug,Clone,PartialEq,Eq)] pub struct ParseError{pub message:String,pub line:usize,pub column:usize}
impl std::fmt::Display for ParseError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"{}:{}: {}",self.line,self.column,self.message)}}
pub struct Parser{tokens:Vec<Token>,current:usize,errors:Vec<ParseError>}
impl Parser{
 pub fn new(tokens:Vec<Token>)->Self{Self{tokens,current:0,errors:Vec::new()}}
 pub fn parse(mut self)->(Program,Vec<ParseError>){let mut p=Program::default();while !self.check(TokenKind::Eof){let before=self.current;match self.declaration(){Some(s)=>p.statements.push(s),None=>self.sync()}if before==self.current{self.advance();}}(p,self.errors)}
 fn declaration(&mut self)->Option<Stmt>{if self.matches(&[TokenKind::Let]){return self.variable(true)}if self.matches(&[TokenKind::Const]){return self.variable(false)}self.expr_stmt()}
 fn variable(&mut self,m:bool)->Option<Stmt>{let t=self.consume(TokenKind::Identifier,"expected variable name")?;let init=if self.matches(&[TokenKind::Assign]){Some(self.expression()?)}else{None};self.consume(TokenKind::Semicolon,"expected ';' after declaration")?;let name=match t.value{Some(TokenValue::Identifier(s))=>s,_=>t.lexeme};Some(Stmt::Variable{name,mutable:m,initializer:init})}
 fn expr_stmt(&mut self)->Option<Stmt>{let e=self.expression()?;self.consume(TokenKind::Semicolon,"expected ';' after expression")?;Some(Stmt::Expression(e))}
 fn expression(&mut self)->Option<Expr>{self.equality()}
 fn equality(&mut self)->Option<Expr>{let mut e=self.comparison()?;while self.matches(&[TokenKind::Equal,TokenKind::NotEqual]){let op=self.prev().lexeme.clone();let r=self.comparison()?;e=Expr::Binary{left:Box::new(e),operator:op,right:Box::new(r)}}Some(e)}
 fn comparison(&mut self)->Option<Expr>{let mut e=self.term()?;while self.matches(&[TokenKind::Less,TokenKind::LessEqual,TokenKind::Greater,TokenKind::GreaterEqual]){let op=self.prev().lexeme.clone();let r=self.term()?;e=Expr::Binary{left:Box::new(e),operator:op,right:Box::new(r)}}Some(e)}
 fn term(&mut self)->Option<Expr>{let mut e=self.factor()?;while self.matches(&[TokenKind::Plus,TokenKind::Minus]){let op=self.prev().lexeme.clone();let r=self.factor()?;e=Expr::Binary{left:Box::new(e),operator:op,right:Box::new(r)}}Some(e)}
 fn factor(&mut self)->Option<Expr>{let mut e=self.unary()?;while self.matches(&[TokenKind::Star,TokenKind::Slash,TokenKind::Percent]){let op=self.prev().lexeme.clone();let r=self.unary()?;e=Expr::Binary{left:Box::new(e),operator:op,right:Box::new(r)}}Some(e)}
 fn unary(&mut self)->Option<Expr>{if self.matches(&[TokenKind::Bang,TokenKind::Minus,TokenKind::Plus]){let op=self.prev().lexeme.clone();return Some(Expr::Unary{operator:op,right:Box::new(self.unary()?)})}self.primary()}
 fn primary(&mut self)->Option<Expr>{if self.matches(&[TokenKind::True]){return Some(Expr::Literal(TokenValue::Boolean(true)))}if self.matches(&[TokenKind::False]){return Some(Expr::Literal(TokenValue::Boolean(false)))}if self.matches(&[TokenKind::Null]){return Some(Expr::Literal(TokenValue::Null))}if self.matches(&[TokenKind::Integer,TokenKind::Float,TokenKind::String]){return self.prev().value.clone().map(Expr::Literal)}if self.matches(&[TokenKind::Identifier]){let t=self.prev();return Some(Expr::Identifier(match &t.value{Some(TokenValue::Identifier(s))=>s.clone(),_=>t.lexeme.clone()}))}if self.matches(&[TokenKind::LeftParen]){let e=self.expression()?;self.consume(TokenKind::RightParen,"expected ')'")?;return Some(Expr::Grouping(Box::new(e)))}self.error("expected expression");None}
 fn matches(&mut self,ks:&[TokenKind])->bool{if ks.iter().any(|k|self.check(*k)){self.advance();true}else{false}}
 fn check(&self,k:TokenKind)->bool{self.peek().kind==k}
 fn advance(&mut self)->&Token{if !self.check(TokenKind::Eof){self.current+=1;}self.prev()}
 fn peek(&self)->&Token{&self.tokens[self.current.min(self.tokens.len()-1)]}
 fn prev(&self)->&Token{&self.tokens[self.current-1]}
 fn consume(&mut self,k:TokenKind,msg:&str)->Option<Token>{if self.check(k){Some(self.advance().clone())}else{self.error(msg);None}}
 fn error(&mut self,msg:&str){let line=self.peek().line;let column=self.peek().column;self.errors.push(ParseError{message:msg.into(),line,column})}
 fn sync(&mut self){if !self.check(TokenKind::Eof){self.advance();}while !self.check(TokenKind::Eof){if self.prev().kind==TokenKind::Semicolon{return}if matches!(self.peek().kind,TokenKind::Let|TokenKind::Const){return}self.advance();}}
}
#[cfg(test)]mod tests{use super::*;use crate::lexer::Lexer;#[test]fn precedence(){let(t,e)=Lexer::new("let answer=1+2*3;").tokenize();assert!(e.is_empty());let(p,e)=Parser::new(t).parse();assert!(e.is_empty());let Stmt::Variable{name,initializer:Some(Expr::Binary{operator,right,..}),..}=&p.statements[0]else{panic!("expected variable")};assert_eq!(name,"answer");assert_eq!(operator,"+");assert!(matches!(right.as_ref(),Expr::Binary{operator,..}if operator=="*"));}#[test]fn missing_semicolon(){let(t,_)=Lexer::new("let x=4").tokenize();let(_,e)=Parser::new(t).parse();assert!(!e.is_empty());}}
