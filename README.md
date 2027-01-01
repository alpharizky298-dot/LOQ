# LOQ

**LOQ** is an open-source, general-purpose programming language with modern,
readable syntax and a planned hybrid execution architecture.

The long-term design combines an interpreter and virtual machine with compiler
backends, with portability and developer experience as core goals.

> **Status:** Pre-alpha. The lexer prototype is implemented; parser, runtime,
> bytecode VM, and compiler backends are planned.

## Current capabilities

- Tokenizes identifiers, keywords, numeric and string literals.
- Recognizes operators, punctuation, and line comments.
- Reports lexical errors with line and column locations.
- Provides a `loq tokenize` command-line tool.

## Quick start

Requires Python 3.10 or newer.

```bash
python -m pip install -e ".[dev]"
loq tokenize examples/hello.loq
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
├── src/loq/           # Python reference tooling
├── tests/             # Automated tests
├── SPEC.md            # Draft language specification
└── pyproject.toml     # Packaging and tooling configuration
```

## Roadmap

1. Lexer and diagnostics
2. Parser and abstract syntax tree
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
