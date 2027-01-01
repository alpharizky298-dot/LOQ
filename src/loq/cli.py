"""Command-line entry point for LOQ tools."""

import argparse
import sys
from pathlib import Path

from .lexer import Lexer


def main() -> int:
    parser = argparse.ArgumentParser(prog="loq", description="LOQ language tools")
    subparsers = parser.add_subparsers(dest="command", required=True)
    tokenize_parser = subparsers.add_parser("tokenize", help="print lexer tokens")
    tokenize_parser.add_argument("file", type=Path, help="LOQ source file")
    args = parser.parse_args()

    if args.command == "tokenize":
        try:
            source = args.file.read_text(encoding="utf-8")
        except OSError as exc:
            print(f"loq: cannot read {args.file}: {exc}", file=sys.stderr)
            return 2
        lexer = Lexer(source)
        for token in lexer.tokenize():
            print(token)
        for error in lexer.errors:
            print(f"lex error: {error}", file=sys.stderr)
        return 1 if lexer.errors else 0
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
