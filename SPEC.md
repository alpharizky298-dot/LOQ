# LOQ Language Specification — Draft 0.1

This document defines the initial lexical and syntactic direction of LOQ. It is a
living specification; changes may be made before the first stable release.

## Goals

- General-purpose programming with readable, modern syntax.
- A small and predictable core language.
- Hybrid execution: interpreter/virtual machine first, compiler backends later.
- Clear diagnostics and portable tooling.

## Execution architecture

The planned pipeline is:

`source → lexer → parser → AST → semantic analysis → bytecode → virtual machine`

A later compiler layer may lower the same intermediate representation to native
machine code or WebAssembly. The initial milestone implements lexical analysis.

## Lexical rules

- Source text is UTF-8.
- Identifiers begin with an ASCII letter or underscore and may contain digits.
- Keywords are reserved and case-sensitive.
- Integers and decimal numbers use a dot as the decimal separator.
- Strings use double quotes; common escapes include `\\n`, `\\t`, `\\r`,
  `\\\\`, and `\\"`.
- Line comments begin with `//`.
- Whitespace separates tokens and is otherwise ignored.

## Initial keywords

`let`, `const`, `fn`, `return`, `if`, `else`, `while`, `for`,
`in`, `true`, `false`, `null`, `class`, `new`, `import`, `from`,
`as`, `break`, `continue`.

## Operators and punctuation

Operators: `+`, `-`, `*`, `/`, `%`, `=`, `==`, `!=`, `<`,
`<=`, `>`, `>=`, `!`, `&&`, `||`, `+=`, `-=`, `->`.

Punctuation: `()`, `{}`, `[]`, `,`, `:`, `;`, `.`.

## Planned milestones

1. Lexer and token diagnostics.
2. Parser and AST.
3. Interpreter with lexical scopes and functions.
4. Bytecode format and virtual machine.
5. Standard library, package tooling, and compiler backends.
