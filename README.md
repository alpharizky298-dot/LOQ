# LOQ

**LOQ** is an open-source, general-purpose programming language with modern,
readable syntax and a hybrid execution architecture under active development.

The design starts with a portable language front end and is intended to grow
toward an interpreter, bytecode virtual machine, and optional native/WebAssembly
compiler backends.

> **Status:** Pre-alpha. The lexer and first recursive-descent parser are
> implemented. Runtime execution and code generation are not implemented yet.

## Current capabilities

- Tokenizes identifiers, keywords, numeric and string literals.
- Recognizes operators, punctuation, and line comments.
- Reports lexical and syntax errors with line and column locations.
- Builds a typed abstract syntax tree (AST).
- Parses variable declarations, functions, return statements, blocks,
  conditionals, while loops, calls, assignments, and precedence-aware expressions.
- Provides `loq tokenize` and `loq parse` command-line tools.

## Quick start

Requires Python 3.10 or newer.

```bash
python -m pip install -e ".[dev]"
loq tokenize examples/hello.loq
loq parse examples/hello.loq
```

Run the test suite:

```bash
python -m pytest
```

## Project layout

```text
LOQ/
├── docs/              # Language documentation
├── examples/          # Example LOQ programs
├── src/loq/           # Lexer, parser, AST, and CLI
├── tests/             # Automated tests
├── SPEC.md            # Draft language specification
└── pyproject.toml     # Packaging and tooling configuration
```

## Roadmap

1. Lexer and diagnostics — implemented
2. Parser and abstract syntax tree — initial implementation
3. Tree-walk interpreter and lexical scopes
4. Bytecode format and virtual machine
5. Standard library and package tooling
6. Native and WebAssembly compiler backends

## Design principles

- **Clarity:** predictable syntax and useful diagnostics.
- **Portability:** a language core independent of a single host platform.
- **Pragmatism:** implement and test each milestone before expanding scope.
- **Transparency:** document implemented features separately from planned ones.

## Contributing

LOQ is in an early design and implementation phase. Issues and focused pull
requests are welcome. Please include tests for behavior changes.

## License

LOQ is distributed under the MIT License. See [LICENSE](LICENSE).
