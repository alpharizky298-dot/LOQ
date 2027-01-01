use std::fmt;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TokenKind { Eof, Identifier, Integer, Float, String, Let, Const, Fn, Return, If, Else, While, True, False, Null, Plus, Minus, Star, Slash, Percent, Assign, Equal, NotEqual, Less, LessEqual, Greater, GreaterEqual, Bang, And, Or, PlusAssign, MinusAssign, Arrow, LeftParen, RightParen, LeftBrace, RightBrace, LeftBracket, RightBracket, Comma, Colon, Semicolon, Dot }
#[derive(Debug, Clone, PartialEq)]
pub enum TokenValue { Integer(i64), Float(f64), String(String), Identifier(String), Boolean(bool), Null }
#[derive(Debug, Clone, PartialEq)]
pub struct Token { pub kind: TokenKind, pub lexeme: String, pub value: Option<TokenValue>, pub line: usize, pub column: usize }
impl Token { pub fn new(kind: TokenKind, lexeme: String, value: Option<TokenValue>, line: usize, column: usize) -> Self { Self { kind, lexeme, value, line, column } } }
impl fmt::Display for Token { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{:?} {:?} at {}:{}", self.kind, self.lexeme, self.line, self.column) } }
