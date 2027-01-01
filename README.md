# LOQ

**LOQ** is an open-source, general-purpose programming language with modern syntax and a hybrid execution architecture. Its compiler and language tooling are implemented in **Rust**. The long-term runtime combines a portable bytecode VM with optional native and WebAssembly backends.

> **Status:** Pre-alpha. Rust lexer, token model, initial AST, and parser for declarations and expressions are implemented. Runtime execution is next.

## Why Rust?

- Native performance without requiring a garbage-collected host runtime.
- Ownership and borrowing provide memory safety without a garbage collector.
- Zero-cost abstractions and predictable resource management.
- Cross-platform compilation and WebAssembly support.
- Core crate currently has no third-party runtime dependencies.

Rust does not guarantee lower memory use for every workload; LOQ will be benchmarked as implementation matures.

## Current capabilities

- Tokenizes identifiers, keywords, numeric/string literals, and operators.
- Handles line comments and common string escapes.
- Reports lexical and syntax errors with source locations.
- Parses `let` and `const` declarations and arithmetic/comparison expressions.
- Provides `loq tokenize` and `loq parse` commands.

## Build from source

Install stable Rust, then run:

```bash
cargo build --release
cargo test
cargo run -- tokenize examples/hello.loq
cargo run -- parse examples/hello.loq
```

Release builds enable thin LTO, a single codegen unit, and symbol stripping.

## Architecture

```text
LOQ source -> Lexer -> Parser -> AST -> Semantic analysis
                                      -> Intermediate representation
                                           /             \\
                                      Bytecode VM     Native/WASM
```

## Roadmap

1. Rust compiler foundation — in progress
2. Complete parser and diagnostics
3. Semantic analysis and type system
4. Tree-walk reference interpreter
5. Bytecode format and virtual machine
6. Standard library and package manager
7. Native and WebAssembly backends
8. Formatter, language server, and debugger

## Principles

- **Memory-aware:** explicit ownership and measurable allocation behavior.
- **Portable:** major desktop platforms and WebAssembly.
- **Predictable:** clear semantics and stable language evolution.
- **Tested:** features ship with automated tests.
- **Open:** transparent design and contribution process.

## License

MIT. See [LICENSE](LICENSE).
