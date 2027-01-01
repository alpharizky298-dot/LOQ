# LOQ Syntax Guide (Draft)

This document describes the subset accepted by the current Rust parser. Execution semantics are not implemented yet.

## Declarations

```loq
let answer = 42;
const language = "LOQ";
```

## Expressions

```loq
let result = (2 + 3) * 4;
let ratio = 3.14;
let enabled = true;
```

Supported operators: equality (`==`, `!=`), comparisons (`<`, `<=`, `>`, `>=`), arithmetic (`+`, `-`, `*`, `/`, `%`), unary (`!`, `+`, `-`), and grouping (`(...)`).

## Lexical conventions

Identifiers begin with an ASCII letter or underscore and may contain ASCII letters, digits, and underscores. Strings use double quotes. Supported escapes are `\\n`, `\\r`, `\\t`, `\\"`, and `\\\\`. Line comments begin with `//`.

## Current parser scope

The initial parser accepts variable declarations and expression statements. Functions, control flow, assignment expressions, collections, modules, and runtime execution remain planned features.
