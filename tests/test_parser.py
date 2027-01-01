from loq.ast_nodes import (
    Binary, Call, ExpressionStatement, FunctionDeclaration, IfStatement,
    Literal, VariableDeclaration,
)
from loq.parser import parse


def test_variable_declaration_and_precedence():
    program, errors = parse("let total = 1 + 2 * 3;")
    assert not errors
    declaration = program.statements[0]
    assert isinstance(declaration, VariableDeclaration)
    assert isinstance(declaration.initializer, Binary)
    assert declaration.initializer.operator == "+"
    assert declaration.initializer.right.operator == "*"


def test_const_and_boolean_literals():
    program, errors = parse('const ready = true;')
    assert not errors
    declaration = program.statements[0]
    assert declaration.mutable is False
    assert declaration.initializer == Literal(True)


def test_function_parameters_and_return():
    program, errors = parse("fn add(a, b) { return a + b; }")
    assert not errors
    function = program.statements[0]
    assert isinstance(function, FunctionDeclaration)
    assert function.parameters == ["a", "b"]


def test_call_expression():
    program, errors = parse('print("hello");')
    assert not errors
    statement = program.statements[0]
    assert isinstance(statement, ExpressionStatement)
    assert isinstance(statement.expression, Call)


def test_if_else_statement():
    program, errors = parse("if (x > 0) { print(x); } else { print(0); }")
    assert not errors
    assert isinstance(program.statements[0], IfStatement)


def test_parser_reports_missing_semicolon():
    _, errors = parse("let value = 10")
    assert errors
    assert "Expected ';'" in errors[0].message


def test_multiple_statements_recover_after_error():
    program, errors = parse("let = ; let valid = 2;")
    assert errors
    assert any(isinstance(item, VariableDeclaration) and item.name == "valid"
               for item in program.statements)
