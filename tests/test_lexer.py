from loq.lexer import Lexer
from loq.token import TokenKind


def kinds(source: str) -> list[TokenKind]:
    return [token.kind for token in Lexer(source).tokenize()]


def test_keywords_and_identifiers():
    assert kinds("let count = 12;") == [
        TokenKind.LET, TokenKind.IDENTIFIER, TokenKind.ASSIGN,
        TokenKind.INTEGER, TokenKind.SEMICOLON, TokenKind.EOF,
    ]


def test_integer_and_float_values():
    tokens = Lexer("7 3.14").tokenize()
    assert tokens[0].value == 7
    assert tokens[1].value == 3.14
    assert tokens[1].kind is TokenKind.FLOAT


def test_string_escapes():
    tokens = Lexer('"hello\\nworld"').tokenize()
    assert tokens[0].value == "hello\nworld"


def test_comments_are_ignored():
    assert kinds("let x = 1; // comment\n x") == [
        TokenKind.LET, TokenKind.IDENTIFIER, TokenKind.ASSIGN,
        TokenKind.INTEGER, TokenKind.SEMICOLON, TokenKind.IDENTIFIER,
        TokenKind.EOF,
    ]


def test_multi_character_operators():
    assert kinds("a == b && c != d") == [
        TokenKind.IDENTIFIER, TokenKind.EQUAL, TokenKind.IDENTIFIER,
        TokenKind.AND, TokenKind.IDENTIFIER, TokenKind.NOT_EQUAL,
        TokenKind.IDENTIFIER, TokenKind.EOF,
    ]


def test_unexpected_character_reports_location():
    lexer = Lexer("@")
    lexer.tokenize()
    assert len(lexer.errors) == 1
    assert (lexer.errors[0].line, lexer.errors[0].column) == (1, 1)


def test_unterminated_string_reports_error():
    lexer = Lexer('"unfinished')
    lexer.tokenize()
    assert any("Unterminated" in error.message for error in lexer.errors)

def test_non_ascii_identifier_is_rejected_by_initial_spec():
    lexer = Lexer("café")
    lexer.tokenize()
    assert lexer.errors
    assert "Unexpected character" in lexer.errors[0].message
