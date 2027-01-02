<!-- LOQ / project overview -->

<div align="center">

# LOQ

**A language taking shape.**

A general-purpose programming language built in Rust, designed around a small, explicit core and a hybrid execution model.

[![CI](https://github.com/alpharizky298-dot/LOQ/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/alpharizky298-dot/LOQ/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-8b9cf7.svg)](LICENSE)
[![Rust 1.85+](https://img.shields.io/badge/rust-1.85%2B-orange.svg)](https://www.rust-lang.org/)

</div>

---

> **Development status — pre-alpha**
>
> LOQ currently has a working lexer, parser, AST, and tree-walk reference interpreter. Its syntax and runtime behavior are still evolving. It is an experimental project, not yet suitable for production use.

## Direction

LOQ is being developed as a language first, not as a syntax skin over another runtime.

The implementation is written in **Rust**. The intended execution architecture is hybrid:

- **Reference interpreter** — a straightforward implementation used to establish and test language semantics.
- **Bytecode virtual machine** — the planned portable execution target.
- **Native and WebAssembly backends** — planned compilation targets built on the same language foundation.

The goal is to keep the language specification independent from any single execution engine. Performance decisions will be measured as the implementation matures.

## A first look

A small program using the syntax supported today:

```loq
const language = "LOQ";

let answer = 6 * 7;
answer = answer + 1;

language + " / " + answer;
answer >= 42;
```

The current interpreter evaluates expression statements and prints their results.

## What works today

| Area | Current state |
| --- | --- |
| Lexer | Identifiers, keywords, literals, operators, line comments |
| Parser | Declarations and expression statements |
| Values | Integers, floats, booleans, strings, null |
| Bindings | Mutable `let`, immutable `const`, assignment |
| Expressions | Arithmetic, comparisons, unary operators |
| Logic | Boolean `&&` and `||` with short-circuit evaluation |
| Runtime checks | Undefined names, duplicate declarations, division by zero, integer overflow |
| CLI | `tokenize`, `parse`, and `run` |

This table describes the implemented subset, not the final language specification.

## Run from source

**Requirements:** Rust 1.85 or newer and Cargo.

```bash
git clone https://github.com/alpharizky298-dot/LOQ.git
cd LOQ

cargo build --release
cargo test

cargo run -- run examples/hello.loq
```

The CLI accepts a source file for each command:

```bash
cargo run -- tokenize examples/hello.loq
cargo run -- parse examples/hello.loq
cargo run -- run examples/hello.loq
```

## Architecture

The current execution path is intentionally simple:

```text
Source file
    |
    v
  Lexer
    |
    v
  Tokens
    |
    v
  Parser
    |
    v
   AST
    |
    v
Reference interpreter
```

The planned direction adds a semantic layer and an intermediate representation before execution backends:

```text
                 +--> Bytecode VM
Source -> Frontend -> Semantic model -> IR
                 +--> Native backend
                 +--> WebAssembly backend
```

The second diagram is a design target; those backends are not implemented yet.

## Roadmap

- [x] Rust project foundation
- [x] Lexer, token model, AST, and parser
- [x] Tree-walk reference interpreter
- [x] Core values, declarations, assignment, and logical operators
- [ ] Lexical scopes and control-flow statements
- [ ] Function declarations and calls
- [ ] Semantic analysis and a documented type model
- [ ] Bytecode format and virtual machine
- [ ] Standard library and package tooling
- [ ] Native and WebAssembly targets
- [ ] Formatter, language server, and debugger

Items are milestones, not release-date promises.

## Project principles

- **Explicit semantics.** Language behavior should be documented and testable.
- **Small foundations.** Add complexity when the core design can support it.
- **Portable execution.** Keep the language separate from its runtime targets.
- **Measured engineering.** Benchmark memory and performance instead of making assumptions.
- **Open development.** Keep implementation decisions and limitations visible.

## Contributing

LOQ is in an early design and implementation phase. Bug reports, focused issues, and carefully scoped pull requests are welcome.

Before proposing a language feature, check the current [syntax guide](docs/SYNTAX.md) and existing [examples](examples/). For substantial changes, open an issue first so the semantics can be discussed before implementation.

## License

LOQ is released under the [MIT License](LICENSE).
