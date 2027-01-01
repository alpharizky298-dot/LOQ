"""Recursive-descent parser for the initial LOQ grammar."""

from __future__ import annotations

from dataclasses import dataclass

from .ast_nodes import (
    Assignment, Binary, Block, Call, Expression, ExpressionStatement,
    FunctionDeclaration, Identifier, IfStatement, Literal, Program,
    ReturnStatement, Statement, Unary, VariableDeclaration, WhileStatement,
)
from .lexer import Lexer
from .token import Token, TokenKind


@dataclass(frozen=True, slots=True)
class ParseError:
    message: str
    line: int
    column: int

    def __str__(self) -> str:
        return f"{self.line}:{self.column}: {self.message}"


class Parser:
    """Parse LOQ tokens into an abstract syntax tree."""

    def __init__(self, tokens: list[Token]) -> None:
        self.tokens = tokens
        self.current = 0
        self.errors: list[ParseError] = []

    def parse(self) -> Program:
        statements: list[Statement] = []
        while not self._check(TokenKind.EOF):
            before = self.current
            try:
                statements.append(self._declaration())
            except _ParseAbort:
                self._synchronize()
            if self.current == before:
                self._advance()
        return Program(statements)

    def _declaration(self) -> Statement:
        if self._match(TokenKind.LET):
            return self._variable_declaration(mutable=True)
        if self._match(TokenKind.CONST):
            return self._variable_declaration(mutable=False)
        if self._match(TokenKind.FN):
            return self._function_declaration()
        return self._statement()

    def _variable_declaration(self, mutable: bool) -> Statement:
        name = self._consume(TokenKind.IDENTIFIER, "Expected a variable name.")
        initializer = self._expression() if self._match(TokenKind.ASSIGN) else None
        self._consume(TokenKind.SEMICOLON, "Expected ';' after variable declaration.")
        return VariableDeclaration(str(name.value), initializer, mutable)

    def _function_declaration(self) -> Statement:
        name = self._consume(TokenKind.IDENTIFIER, "Expected a function name.")
        self._consume(TokenKind.LEFT_PAREN, "Expected '(' after function name.")
        parameters: list[str] = []
        if not self._check(TokenKind.RIGHT_PAREN):
            while True:
                parameter = self._consume(TokenKind.IDENTIFIER, "Expected a parameter name.")
                parameters.append(str(parameter.value))
                if not self._match(TokenKind.COMMA):
                    break
        self._consume(TokenKind.RIGHT_PAREN, "Expected ')' after parameters.")
        body = self._block()
        return FunctionDeclaration(str(name.value), parameters, body)

    def _statement(self) -> Statement:
        if self._match(TokenKind.RETURN):
            value = None if self._check(TokenKind.SEMICOLON) else self._expression()
            self._consume(TokenKind.SEMICOLON, "Expected ';' after return value.")
            return ReturnStatement(value)
        if self._match(TokenKind.IF):
            self._consume(TokenKind.LEFT_PAREN, "Expected '(' after 'if'.")
            condition = self._expression()
            self._consume(TokenKind.RIGHT_PAREN, "Expected ')' after condition.")
            then_branch = self._statement_block_or_single()
            else_branch = None
            if self._match(TokenKind.ELSE):
                else_branch = self._statement_block_or_single()
            return IfStatement(condition, then_branch, else_branch)
        if self._match(TokenKind.WHILE):
            self._consume(TokenKind.LEFT_PAREN, "Expected '(' after 'while'.")
            condition = self._expression()
            self._consume(TokenKind.RIGHT_PAREN, "Expected ')' after condition.")
            return WhileStatement(condition, self._statement_block_or_single())
        if self._check(TokenKind.LEFT_BRACE):
            return self._block()
        expression = self._expression()
        self._consume(TokenKind.SEMICOLON, "Expected ';' after expression.")
        return ExpressionStatement(expression)

    def _statement_block_or_single(self) -> Statement:
        return self._block() if self._check(TokenKind.LEFT_BRACE) else self._statement()

    def _block(self) -> Block:
        self._consume(TokenKind.LEFT_BRACE, "Expected '{' to start block.")
        statements: list[Statement] = []
        while not self._check(TokenKind.RIGHT_BRACE) and not self._check(TokenKind.EOF):
            before = self.current
            try:
                statements.append(self._declaration())
            except _ParseAbort:
                self._synchronize()
            if self.current == before:
                self._advance()
        self._consume(TokenKind.RIGHT_BRACE, "Expected '}' after block.")
        return Block(statements)

    def _expression(self) -> Expression:
        return self._assignment()

    def _assignment(self) -> Expression:
        expression = self._logical_or()
        if self._match(TokenKind.ASSIGN, TokenKind.PLUS_ASSIGN, TokenKind.MINUS_ASSIGN):
            operator = self._previous().lexeme
            value = self._assignment()
            if not isinstance(expression, Identifier):
                self._error(self._previous(), "Invalid assignment target.")
            return Assignment(expression, operator, value)
        return expression

    def _logical_or(self) -> Expression:
        return self._binary_level(self._logical_and, (TokenKind.OR,))

    def _logical_and(self) -> Expression:
        return self._binary_level(self._equality, (TokenKind.AND,))

    def _equality(self) -> Expression:
        return self._binary_level(self._comparison, (TokenKind.EQUAL, TokenKind.NOT_EQUAL))

    def _comparison(self) -> Expression:
        return self._binary_level(self._term, (
            TokenKind.LESS, TokenKind.LESS_EQUAL, TokenKind.GREATER, TokenKind.GREATER_EQUAL
        ))

    def _term(self) -> Expression:
        return self._binary_level(self._factor, (TokenKind.PLUS, TokenKind.MINUS))

    def _factor(self) -> Expression:
        return self._binary_level(self._unary, (
            TokenKind.STAR, TokenKind.SLASH, TokenKind.PERCENT
        ))

    def _binary_level(self, next_level, operators: tuple[TokenKind, ...]) -> Expression:
        expression = next_level()
        while self._match(*operators):
            operator = self._previous().lexeme
            expression = Binary(expression, operator, next_level())
        return expression

    def _unary(self) -> Expression:
        if self._match(TokenKind.BANG, TokenKind.MINUS, TokenKind.PLUS):
            operator = self._previous().lexeme
            return Unary(operator, self._unary())
        return self._call()

    def _call(self) -> Expression:
        expression = self._primary()
        while self._match(TokenKind.LEFT_PAREN):
            arguments: list[Expression] = []
            if not self._check(TokenKind.RIGHT_PAREN):
                while True:
                    arguments.append(self._expression())
                    if not self._match(TokenKind.COMMA):
                        break
            self._consume(TokenKind.RIGHT_PAREN, "Expected ')' after arguments.")
            expression = Call(expression, arguments)
        return expression

    def _primary(self) -> Expression:
        if self._match(TokenKind.FALSE):
            return Literal(False)
        if self._match(TokenKind.TRUE):
            return Literal(True)
        if self._match(TokenKind.NULL):
            return Literal(None)
        if self._match(TokenKind.INTEGER, TokenKind.FLOAT, TokenKind.STRING):
            return Literal(self._previous().value)
        if self._match(TokenKind.IDENTIFIER):
            return Identifier(str(self._previous().value))
        if self._match(TokenKind.LEFT_PAREN):
            expression = self._expression()
            self._consume(TokenKind.RIGHT_PAREN, "Expected ')' after expression.")
            return expression
        self._error(self._peek(), "Expected an expression.")
        raise _ParseAbort

    def _match(self, *kinds: TokenKind) -> bool:
        if any(self._check(kind) for kind in kinds):
            self._advance()
            return True
        return False

    def _consume(self, kind: TokenKind, message: str) -> Token:
        if self._check(kind):
            return self._advance()
        self._error(self._peek(), message)
        raise _ParseAbort

    def _check(self, kind: TokenKind) -> bool:
        return self._peek().kind is kind

    def _advance(self) -> Token:
        if not self._check(TokenKind.EOF):
            self.current += 1
        return self._previous()

    def _peek(self) -> Token:
        return self.tokens[min(self.current, len(self.tokens) - 1)]

    def _previous(self) -> Token:
        return self.tokens[self.current - 1]

    def _error(self, token: Token, message: str) -> None:
        self.errors.append(ParseError(message, token.line, token.column))

    def _synchronize(self) -> None:
        if not self._check(TokenKind.EOF):
            self._advance()
        while not self._check(TokenKind.EOF):
            if self._previous().kind is TokenKind.SEMICOLON:
                return
            if self._peek().kind in (
                TokenKind.LET, TokenKind.CONST, TokenKind.FN, TokenKind.IF,
                TokenKind.WHILE, TokenKind.RETURN,
            ):
                return
            self._advance()


class _ParseAbort(Exception):
    pass


def parse(source: str) -> tuple[Program, list[ParseError]]:
    """Tokenize and parse source, returning its AST and diagnostics."""
    lexer = Lexer(source)
    tokens = lexer.tokenize()
    parser = Parser(tokens)
    program = parser.parse()
    return program, [*lexer.errors, *parser.errors]
