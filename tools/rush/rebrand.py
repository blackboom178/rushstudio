"""Rebrand user-visible 'Rustudio' product names inside Rust string literals.

Usage (from the repository root):  python3 tools/rush/rebrand.py .

Only whole-word `Rustudio` inside string literals changes, to `RushStudio`.
Skipped: comment lines, lines with `assert`, identifier-like uses
(`RustudioComments`, `RustudioWindControlGui`, ...), branding.rs, and the
KEEP_SNIPPETS data keys whose values are saved in user files or read by
tooling. Run it after merging upstream; review the diff before committing.
"""
import pathlib
import re
import sys

root = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else ".")
KEEP_FILES = {"crates/rustudio-core/src/branding.rs", "src/plugin_host/tests.rs"}
KEEP_SNIPPETS = [
    "_RustudioComments",          # attribute key saved inside places
    "RustudioOpenHandler",        # Objective-C class name
    'starts_with("Rustudio")',    # CoreGui instance-name prefix check
    'c"Rustudio"',                # Android logcat tag used by log tooling
]
LITERAL = re.compile(r'"(?:[^"\\]|\\.)*"')
WORD = re.compile(r"\bRustudio\b")

total = 0
for path in sorted(list(root.glob("src/**/*.rs")) + list(root.glob("crates/*/src/**/*.rs"))):
    rel = path.relative_to(root).as_posix()
    if rel in KEEP_FILES:
        continue
    lines = path.read_text().split("\n")
    changed = 0
    for i, line in enumerate(lines):
        if line.lstrip().startswith("//") or "assert" in line or any(k in line for k in KEEP_SNIPPETS):
            continue
        new = LITERAL.sub(lambda m: WORD.sub("RushStudio", m.group(0)), line)
        if new != line:
            lines[i] = new
            changed += 1
    if changed:
        path.write_text("\n".join(lines))
        total += changed
        print(f"{rel}: {changed}")
print(f"lines changed: {total}")
