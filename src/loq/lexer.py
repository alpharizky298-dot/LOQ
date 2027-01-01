"""Lexical analyzer for LOQ source code."""

from dataclasses import dataclass

from .token import Token, TokenKind


KEYWORDS = {
    "let": TokenKind.LET,
    "const": TokenKind.CONST,
    "fn": TokenKind.FN,
    "return": TokenKind.RETURN,
    "if": TokenKind.IF,
    "else": TokenKind.ELSE,
    "while": TokenKind.WHILE,
    "for": TokenKind.FOR,
    "in": TokenKind.IN,
    "true": TokenKind.TRUE,
    "false": TokenKind.FALSE,
    "null": TokenKind.NULL,
    "class": TokenKind.CLASS,
    "new": TokenKind.NEW,
    "import": TokenKind.IMPORT,
    "from": TokenKind.FROM,
    "as": TokenKind.AS,
    "break": TokenKind.BREAK,
    "continue": TokenKind.CONTINUE,
}

SINGLE_CHAR_TOKENS = {
    "+": TokenKind.PLUS, "-": TokenKind.MINUS, "*": TokenKind.STAR,
    "/": TokenKind.SLASH, "%": TokenKind.PERCENT, "=": TokenKind.ASSIGN,
    "<": TokenKind.LESS, ">": TokenKind.GREATER, "!": TokenKind.BANG,
    "(": TokenKind.LEFT_PAREN, ")": TokenKind.RIGHT_PAREN,
    "{": TokenKind.LEFT_BRACE, "}": TokenKind.RIGHT_BRACE,
    "[": TokenKind.LEFT_BRACKET, "]": TokenKind.RIGHT_BRACKET,
    ",": TokenKind.COMMA, ":": TokenKind.COLON,
    ";": TokenKind.SEMICOLON, ".": TokenKind.DOT,
}

TWO_CHAR_TOKENS = {
    "==": TokenKind.EQUAL, "!=": TokenKind.NOT_EQUAL,
    "<=": TokenKind.LESS_EQUAL, ">=": TokenKind.GREATER_EQUAL,
    "&&": TokenKind.AND, "||": TokenKind.OR,
    "+=": TokenKind.PLUS_ASSIGN, "-=": TokenKind.MINUS_ASSIGN,
    "->": TokenKind.ARROW,
}


@dataclass(frozen=True, slots=True)
class LexError:
    message: str
    line: int
    column: int

    def __str__(self) -> str:
        return f"{self.line}:{self.column}: {self.message}"


class Lexer:
    """Convert LOQ source text into a sequence of tokens."""

    def __init__(self, source: str) -> None:
        self.source = source
        self.start = 0
        self.current = 0
        self.line = 1
        self.column = 1
        self.start_line = 1
        self.start_column = 1
        self.tokens: list[Token] = []
        self.errors: list[LexError] = []

    def tokenize(self) -> list[Token]:
        while not self._at_end():
            self.start = self.current
            self.start_line = self.line
            self.start_column = self.column
            self._scan_token()
        self.tokens.append(Token(TokenKind.EOF, "", self.line, self.column))
        return self.tokens

    def _at_end(self) -> bool:
        return self.current >= len(self.source)

    def _advance(self) -> str:
        char = self.source[self.current]
        self.current += 1
        if char == "\n":
            self.line += 1
            self.column = 1
        else:
            self.column += 1
        return char

    def _peek(self) -> str:
        return "\0" if self._at_end() else self.source[self.current]

    def _peek_next(self) -> str:
        index = self.current + 1
        return "\0" if index >= len(self.source) else self.source[index]

    def _match(self, expected: str) -> bool:
        if self._at_end() or self.source[self.current] != expected:
            return False
        self._advance()
        return True

    def _add(self, kind: TokenKind, value: object | None = None) -> None:
        self.tokens.append(Token(
            kind, self.source[self.start:self.current],
            self.start_line, self.start_column, value
        ))

    def _error(self, message: str) -> None:
        self.errors.append(LexError(message, self.start_line, self.start_column))

    def _scan_token(self) -> None:
        char = self._advance()

        if char in " \r\t\n":
            return
        if char == "/" and self._peek() == "/":
            while self._peek() not in ("\n", "\0"):
                self._advance()
            return

        if char == '"':
            self._string()
            return
        if char.isdigit():
            self._number()
            return
        if self._is_identifier_start(char):
            self._identifier()
            return

        pair = char + self._peek()
        if pair in TWO_CHAR_TOKENS:
            self._advance()
            self._add(TWO_CHAR_TOKENS[pair])
            return
        if char in SINGLE_CHAR_TOKENS:
            self._add(SINGLE_CHAR_TOKENS[char])
            return
        self._error(f"Unexpected character {char!r}")

    @staticmethod
    def _is_identifier_start(char: str) -> bool:
        return char == "_" or "a" <= char <= "z" or "A" <= char <= "Z"

    @classmethod
    def _is_identifier_part(cls, char: str) -> bool:
        return cls._is_identifier_start(char) or "0" <= char <= "9"

    def _identifier(self) -> None:
        while self._is_identifier_part(self._peek()):
            self._advance()
        text = self.source[self.start:self.current]
        self._add(KEYWORDS.get(text, TokenKind.IDENTIFIER), text)

    def _number(self) -> None:
        while self._peek().isdigit():
            self._advance()
        is_float = False
        if self._peek() == "." and self._peek_next().isdigit():
            is_float = True
            self._advance()
            while self._peek().isdigit():
                self._advance()
        text = self.source[self.start:self.current]
        self._add(TokenKind.FLOAT if is_float else TokenKind.INTEGER,
                  float(text) if is_float else int(text))

    def _string(self) -> None:
        chars: list[str] = []
        escapes = {"n": "\n", "r": "\r", "t": "\t", '"': '"', "\\": "\\"}
        while not self._at_end() and self._peek() != '"':
            char = self._advance()
            if char == "\n":
                self._error("Unterminated string literal")
                return
            if char == "\\":
                if self._at_end():
                    break
                escaped = self._advance()
                if escaped not in escapes:
                    self._error(f"Unknown escape sequence \\{escaped}")
                    chars.append(escaped)
                else:
                    chars.append(escapes[escaped])
            else:
                chars.append(char)
        if self._at_end():
            self._error("Unterminated string literal")
            return
        self._advance()
        self._add(TokenKind.STRING, "".join(chars))


def tokenize(source: str) -> tuple[list[Token], list[LexError]]:
    """Convenience function returning tokens and lexical errors."""
    lexer = Lexer(source)
    tokens = lexer.tokenize()
    return tokens, lexer.errors
