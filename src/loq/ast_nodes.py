"""Abstract syntax tree nodes for LOQ."""

from __future__ import annotations

from dataclasses import dataclass


@dataclass(frozen=True, slots=True)
class Program:
    statements: list[Statement]


@dataclass(frozen=True, slots=True)
class Statement:
    pass


@dataclass(frozen=True, slots=True)
class Expression:
    pass


@dataclass(frozen=True, slots=True)
class Block(Statement):
    statements: list[Statement]


@dataclass(frozen=True, slots=True)
class VariableDeclaration(Statement):
    name: str
    initializer: Expression | None
    mutable: bool


@dataclass(frozen=True, slots=True)
class FunctionDeclaration(Statement):
    name: str
    parameters: list[str]
    body: Block


@dataclass(frozen=True, slots=True)
class ReturnStatement(Statement):
    value: Expression | None


@dataclass(frozen=True, slots=True)
class IfStatement(Statement):
    condition: Expression
    then_branch: Statement
    else_branch: Statement | None = None


@dataclass(frozen=True, slots=True)
class WhileStatement(Statement):
    condition: Expression
    body: Statement


@dataclass(frozen=True, slots=True)
class ExpressionStatement(Statement):
    expression: Expression


@dataclass(frozen=True, slots=True)
class Literal(Expression):
    value: object


@dataclass(frozen=True, slots=True)
class Identifier(Expression):
    name: str


@dataclass(frozen=True, slots=True)
class Unary(Expression):
    operator: str
    operand: Expression


@dataclass(frozen=True, slots=True)
class Binary(Expression):
    left: Expression
    operator: str
    right: Expression


@dataclass(frozen=True, slots=True)
class Assignment(Expression):
    target: Expression
    operator: str
    value: Expression


@dataclass(frozen=True, slots=True)
class Call(Expression):
    callee: Expression
    arguments: list[Expression]
