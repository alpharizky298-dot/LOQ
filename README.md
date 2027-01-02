# LOQ

**LOQ** is an open-source, general-purpose programming language with modern syntax and a hybrid execution architecture. Compiler and language tooling are implemented in **Rust**. The long-term runtime combines a portable bytecode VM with optional native and WebAssembly backends.

> **Status:** Pre-alpha. The Rust lexer, parser, AST, and first tree-walk reference interpreter are implemented. Bytecode and VM development comes next.

## Why Rust?

- Native performance without requiring a garbage-collected host runtime.
- Memory safety through ownership and borrowing.
- Predictable resource management and cross-platform tooling.
- A compact core with no third-party runtime dependencies.

Rust does not guarantee lower memory use for every workload; LOQ will be benchmarked as implementation matures.

## Current capabilities

- Tokenizes identifiers, keywords, numeric/string literals, and operators.
- Handles line comments and common string escapes.
- Reports lexical and syntax errors with source locations.
- Parses `let` and `const` declarations and arithmetic/comparison expressions.
- Executes integer, floating-point, boolean, string, and null expressions.
- Supports variable lookup, mutable `let` bindings, immutable `const` bindings, assignment expressions, unary operators, comparisons, arithmetic, and short-circuit boolean logic (`&&`, `||`).
- Detects undefined/duplicate variables, division by zero, and integer overflow.
- Provides `loq tokenize`, `loq parse`, and `loq run` commands.

## Quick start

Install stable Rust, then run:

```bash
cargo build --release
cargo test
cargo run -- run examples/hello.loq
```

Example:

```loq
const language = "LOQ";
let answer = 6 * 7;
language + " says hello";
answer >= 42;
```

Run a source file with `loq run examples/hello.loq`.

## Architecture

```text
LOQ source -> Lexer -> Parser -> AST -> Semantic analysis
                                      -> Intermediate representation
                                           /             \\
                                      Bytecode VM     Native/WASM
```

The tree-walk interpreter is the initial semantic reference. Future execution engines must preserve its language semantics.

## Roadmap

1. Rust compiler foundation and reference interpreter — in progress
2. Complete parser, diagnostics, and semantic analysis
3. Explicit type system and lexical scopes
4. Bytecode format and virtual machine
5. Standard library and package manager
6. Native and WebAssembly backends
7. Formatter, language server, and debugger

## Principles

- **Memory-aware:** explicit ownership and measurable allocation behavior.
- **Portable:** major desktop platforms and WebAssembly.
- **Predictable:** clear semantics and stable language evolution.
- **Tested:** features ship with automated tests.
- **Open:** transparent design and contribution process.

## License

MIT. See [LICENSE](LICENSE).
