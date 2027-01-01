# LOQ Syntax Guide (Draft)

This guide describes the syntax accepted by the initial parser. Runtime
execution is not implemented yet.

## Variables

```loq
let answer = 42;
const language = "LOQ";
```

## Expressions and operators

```loq
let result = (2 + 3) * 4;
let is_ready = result >= 20 && true;
let remainder = result % 3;
answer += 1;
```

Operator precedence, from lowest to highest:

1. Assignment: `=`, `+=`, `-=`
2. Logical OR: `||`
3. Logical AND: `&&`
4. Equality: `==`, `!=`
5. Comparison: `<`, `<=`, `>`, `>=`
6. Addition and subtraction: `+`, `-`
7. Multiplication, division, and remainder: `*`, `/`, `%`
8. Unary: `!`, unary `+`, unary `-`

## Functions

```loq
fn add(a, b) {
    return a + b;
}

let total = add(20, 22);
```

## Conditions and loops

```loq
if (answer >= 42) {
    print("ready");
} else {
    print("not ready");
}

while (answer > 0) {
    answer -= 1;
}
```

## Statements

Variable declarations and expression statements end with semicolons.
Function, conditional, loop, and block bodies use braces. Parentheses group
expressions and delimit function arguments.

## Current limitations

The parser currently supports declarations, functions, return statements,
blocks, if/else, while, calls, assignments, literals, identifiers, unary
operators, and binary expressions. Arrays, classes, imports, for-loops,
break/continue, type declarations, and runtime semantics are future work.
