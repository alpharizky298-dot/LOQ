<div align="center">

<picture>
  <source srcset="assets/loq-logo.svg" type="image/svg+xml">
  <img src="assets/loq-logo.png" alt="LOQ programming language logo" width="360" />
</picture>

### A language taking shape.

**A general-purpose programming language with a Rust-powered foundation and a hybrid execution vision.**

[![CI](https://github.com/alpharizky298-dot/LOQ/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/alpharizky298-dot/LOQ/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-64748b?style=flat-square)](LICENSE)
[![Rust](https://img.shields.io/badge/built_with-Rust-000000?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![Stage](https://img.shields.io/badge/stage-pre--alpha-f59e0b?style=flat-square)](#project-status)

[Overview](#overview) · [Features](#implemented-today) · [Quick start](#quick-start) · [Architecture](#architecture) · [Roadmap](#roadmap) · [Contributing](#contributing)

</div>

---

> [!IMPORTANT]
> **LOQ is pre-alpha software.** The lexer, parser, AST, and tree-walk reference interpreter are under active development. Syntax and runtime behavior may change. It is not ready for production workloads.

## Overview

LOQ is an experimental programming language being built from the ground up.

Its implementation is written in **Rust**. The project is exploring a **hybrid execution architecture**: begin with a small reference interpreter, introduce a portable bytecode virtual machine, and later investigate native and WebAssembly compilation targets.

The central engineering constraint is simple: language semantics should remain understandable and consistent as execution strategies evolve.

### Design priorities

| Priority | What it means |
| --- | --- |
| **Clear semantics** | Syntax and runtime behavior are specified, tested, and documented. |
| **Portable execution** | The language is not designed around one operating system or backend. |
| **Resource awareness** | Memory and performance claims must be supported by measurement. |
| **Incremental design** | Build a dependable core before expanding the language surface. |
| **Open development** | Decisions, limitations, and unfinished work remain visible. |

## Implemented today

The current implementation includes:

- **Frontend:** lexer, token model, AST, and recursive-descent parser.
- **Values:** integers, floating-point numbers, booleans, strings, and null.
- **Bindings:** mutable `let`, immutable `const`, and assignment expressions.
- **Expressions:** arithmetic, equality, comparisons, grouping, and unary operators.
- **Boolean logic:** `&&` and `||` with short-circuit evaluation.
- **Runtime checks:** undefined names, duplicate declarations, immutable assignment, division by zero, and integer overflow.
- **CLI:** source tokenization, parsing, and execution through `loq tokenize`, `loq parse`, and `loq run`.

This is a snapshot of the implemented subset, not a promise that every planned language feature already works.

## Quick start

### Requirements

- Rust **1.85+**
- Cargo (included with the Rust toolchain)

### Build

```bash
git clone https://github.com/alpharizky298-dot/LOQ.git
cd LOQ

cargo build --release
cargo test
```

### Run an example

```bash
cargo run -- run examples/logic.loq
```

Inspect the frontend at each stage:

```bash
cargo run -- tokenize examples/logic.loq
cargo run -- parse examples/logic.loq
cargo run -- run examples/logic.loq
```

## Language preview

The following uses syntax supported by the current parser and interpreter:

```loq
// Bindings
const limit = 42;
let value = 40;

// Assignment
value = value + 2;

// Expressions
value == limit;
value >= 40;

// Short-circuit boolean logic
let ready = true;
let connected = false;

ready && true;
connected || ready;
!connected;
```

Expression statements are evaluated and their values are printed by the current CLI. Variable declarations themselves do not print.

For more detail, see the [syntax guide](docs/SYNTAX.md) and runnable [examples](examples/).

## Architecture

### Current execution path

The current runtime is intentionally small. The tree-walk interpreter acts as the first executable definition of language behavior.

```text
  LOQ source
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

### Intended direction

The longer-term design separates the frontend from execution backends:

```text
                    +------------------+
                    |    LOQ source    |
                    +--------+---------+
                             |
                    +--------v---------+
                    |     Frontend     |
                    | Lexer / Parser   |
                    +--------+---------+
                             |
                    +--------v---------+
                    | Semantic model   |
                    |      + IR        |
                    +---+----------+---+
                        |          |
              +---------v--+   +---v-------------+
              | Bytecode VM|   | Native / WASM   |
              +------------+   +-----------------+
```

**Only the lexer, parser, AST, and reference interpreter exist today.** The semantic layer, IR, bytecode VM, and native/WASM backends are design targets, not implemented capabilities.

## Roadmap

The roadmap is organized around language maturity rather than release dates.

- [x] Rust project foundation
- [x] Lexer and token model
- [x] AST and expression parser
- [x] Tree-walk reference interpreter
- [x] Primitive values and variable declarations
- [x] Assignment and short-circuit boolean operators
- [ ] Lexical scopes and block statements
- [ ] Control flow: `if`, `else`, and loops
- [ ] Function declarations, calls, and returns
- [ ] Semantic analysis and a documented type model
- [ ] Intermediate representation
- [ ] Bytecode format and virtual machine
- [ ] Standard library and package tooling
- [ ] Native and WebAssembly targets
- [ ] Formatter, language server, and debugger

Completed items describe the current codebase; unchecked items are future work.

## Project status

LOQ is currently focused on strengthening its language foundation:

1. Keep lexer and parser behavior predictable.
2. Define scope, control-flow, and function semantics.
3. Expand runtime tests and error reporting.
4. Establish the intermediate representation before introducing additional backends.

There are no production-readiness or performance claims at this stage.

## Repository map

```text
LOQ/
├── .github/       # CI workflows
├── docs/          # Language and design documentation
├── examples/      # Small LOQ programs
├── src/
│   ├── ast.rs
│   ├── interpreter.rs
│   ├── lexer.rs
│   ├── parser.rs
│   └── ...
├── Cargo.toml
└── README.md
```

## Contributing

Contributions are welcome, especially focused bug reports, tests, documentation improvements, and small implementation changes.

Before opening a pull request:

1. Check whether the behavior is already documented in the [syntax guide](docs/SYNTAX.md).
2. Keep changes scoped and include tests for new behavior.
3. Run formatting, linting, and tests locally:

   ```bash
   cargo fmt --all -- --check
   cargo clippy --all-targets --all-features -- -D warnings
   cargo test --all-targets
   ```

For larger language changes, open an issue first to discuss syntax and semantics before implementation.

## License

LOQ is distributed under the [MIT License](LICENSE).

---

<div align="center">

**LOQ is early by design. The foundation comes first.**

</div>
