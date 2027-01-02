# LOQ Syntax Guide (Draft)

This document describes the subset accepted by the current Rust parser and reference interpreter.

## Declarations

```loq
let answer = 42;
const language = "LOQ";
```

Variables without an initializer receive `null`. A declaration name may only be defined once in the current global environment. `let` bindings are mutable; `const` bindings are immutable.

## Expressions

```loq
let result = (2 + 3) * 4;
let ratio = 3.14;
let enabled = true;
let greeting = "hello" + " LOQ";
let count = 1;
count = count + 1;
const fixed = 10;
result >= 20;
```

Logical operators `&&` and `||` require boolean operands and short-circuit from left to right. `&&` binds more tightly than `||`. Unary `!` currently supports booleans, null, numbers, and strings.\n\nExample: `cargo run -- run examples/logic.loq`.\n\nAssignment (`=`) is right-associative and may target an existing `let` binding only. Assigning to a `const` or undefined name is a runtime error. Assignment expressions evaluate to the assigned value.\n\nSupported operators: equality (`==`, `!=`), comparisons (`<`, `<=`, `>`, `>=`), arithmetic (`+`, `-`, `*`, `/`, `%`), unary (`!`, `+`, `-`), and grouping (`(...)`).

Arithmetic supports integers and floating-point numbers. Integer division returns an integer when evenly divisible and a float otherwise. Division and remainder by zero are runtime errors. String concatenation uses `+`.

## Running programs

```bash
cargo run -- run examples/hello.loq
```

Expression statements print their resulting value. Declarations do not print.

## Lexical conventions

Identifiers begin with an ASCII letter or underscore and may contain ASCII letters, digits, and underscores. Strings use double quotes. Supported escapes are `\\n`, `\\r`, `\\t`, `\\"`, and `\\\\`. Line comments begin with `//`.

## Conditional statements

`if` conditions must evaluate to a boolean. The optional `else` branch runs when the condition is false. Branches may be blocks or single expression statements; declarations should be placed inside a block to keep their scope local.

```loq
let score = 85;
if (score >= 60) {
    "passed";
} else {
    "try again";
}
```

An `else` associates with the nearest unmatched `if`. An `if` without `else` does nothing when its condition is false.

## While loops

A `while` loop reevaluates its boolean condition before every iteration. Its body may be a block or a single expression statement. A non-boolean condition is a runtime error.

```loq
let count = 0;
while (count < 3) {
    count = count + 1;
}
count; // 3
```

Block-local declarations are recreated on each iteration and do not escape the body.

## Functions

Named functions support parameters, calls, explicit and implicit returns, nested calls, and recursion:

```loq
fn add(left, right) {
    return left + right;
}

fn factorial(n) {
    if (n <= 1) {
        return 1;
    }
    return n * factorial(n - 1);
}

add(20, 22); // 42
factorial(5); // 120
```

Arguments are evaluated from left to right. The runtime checks argument count before entering a function. Parameters are mutable local bindings and may shadow outer variables. A function that reaches its end without a `return` evaluates to `null`; a bare `return;` also returns `null`. A return propagates through nested blocks, conditionals, and loops.

The current runtime supports named function declarations only. Function declarations are registered in the interpreter's function table; lexical closures, first-class function values, anonymous functions, and function overloading are not implemented. A `return` at top level is a runtime error.

## Current parser/runtime scope

The parser and reference interpreter support variables, expressions, named functions, parameter binding, calls, returns, lexical variable blocks, conditional `if`/`else` statements, and `while` loops. Collections, modules, and bytecode execution remain planned features. The `check` command performs static name, scope, function-arity, and return-context validation before execution.


## Block scopes

Blocks use braces and create a new lexical scope:

```loq
let value = 10;
{
    let value = 20; // shadows the outer binding
    value;          // 20
}
value;              // 10
```

A block can read and update mutable bindings from an enclosing scope. Declarations inside a block are local to that block and cannot be accessed after it ends. Shadowing an outer binding is allowed; duplicate declarations in the same scope are rejected.
