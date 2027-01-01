"""Inventory top-level Blood syntax. Never compile, execute, or grant effects."""

import argparse
import json
from importlib.metadata import version
from pathlib import Path

import tree_sitter_blood
from tree_sitter import Language, Parser


def inventory(parser, source):
    root = parser.parse(source).root_node
    if root.has_error:
        # Tree-sitter recovers partial declarations. Do not catalog them.
        return None
    functions = []
    for fn in root.named_children:
        if fn.type != "fn_item":
            continue
        record = {"lines": [fn.start_point.row + 1, fn.end_point.row + 1]}
        for field in ("name", "parameters", "return"):
            node = fn.child_by_field_name(field)
            record[field] = node.text.decode() if node else None
        for effect in ("needs", "fails"):
            # Keep the declaration verbatim, including paths and nested types.
            record[effect] = [n.text.decode() for n in fn.named_children
                              if n.type == effect + "_clause"]
        functions.append(record)
    return functions


def main():
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument("source", type=Path, nargs="?",
                      default=Path(__file__).resolve().parents[1] / "decision/main.blood")
    source = args.parse_args().source
    parser = Parser(Language(tree_sitter_blood.language()))
    functions = inventory(parser, source.read_bytes())
    needs, fails = "needs { std.sys.Stdio }", "fails { std.sys.IoError }"
    probe = f"fn probe(value: u8) -> u8 {needs} {fails} {{ value }}".encode()
    checks = {
        "main": any(f["name"] == "main" and f["parameters"] == "()" and
                    f["return"] == "u8" and f["needs"] == [needs] and
                    f["fails"] == [fails] for f in functions or []),
        "probe": inventory(parser, probe) == [
            {"lines": [1, 1], "name": "probe", "parameters": "(value: u8)",
             "return": "u8", "needs": [needs], "fails": [fails]}],
        "missing_brace_rejected": inventory(parser, probe[:-1]) is None,
    }
    print(json.dumps({
        "scope": "syntax_only", "source": source.name, "functions": functions,
        "tree_sitter": version("tree-sitter"), "tree_sitter_blood": version("tree-sitter-blood"),
        "checks": checks, "ok": all(checks.values()),
    }, separators=(",", ":")))
    return 0 if all(checks.values()) else 1


if __name__ == "__main__":
    raise SystemExit(main())
