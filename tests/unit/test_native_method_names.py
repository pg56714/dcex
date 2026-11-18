"""Every native method a Python client calls exists on the native class it wraps."""

from __future__ import annotations

import ast
from pathlib import Path

from dcex import _native

PACKAGE = Path(__file__).resolve().parents[2] / "dcex"


def _native_uses() -> list[tuple[str, str, set[str], set[str]]]:
    """Per class: file, class name, the native classes it builds and the methods it calls."""
    uses = []
    for path in sorted(PACKAGE.rglob("*.py")):
        tree = ast.parse(path.read_text(encoding="utf-8"))
        for node in ast.walk(tree):
            if not isinstance(node, ast.ClassDef):
                continue
            classes: set[str] = set()
            methods: set[str] = set()
            for sub in ast.walk(node):
                if not isinstance(sub, ast.Attribute):
                    continue
                if isinstance(sub.value, ast.Name) and sub.value.id == "_native":
                    if sub.attr[:1].isupper():
                        classes.add(sub.attr)
                elif isinstance(sub.value, ast.Attribute) and sub.value.attr == "_native_client":
                    methods.add(sub.attr)
            if classes and methods:
                uses.append((path.relative_to(PACKAGE).as_posix(), node.name, classes, methods))
    return uses


def test_python_clients_only_call_existing_native_methods() -> None:
    """A method missing from the native class would only fail when a user calls it."""
    uses = _native_uses()
    assert len(uses) > 50
    missing = []
    for path, class_name, classes, methods in uses:
        available: set[str] = set()
        for name in classes:
            assert hasattr(_native, name), f"{path}:{class_name} builds missing _native.{name}"
            available |= set(dir(getattr(_native, name)))
        missing += [f"{path}:{class_name}.{method}" for method in sorted(methods - available)]
    assert missing == []
