"""Writes assets/rush/licences/libraries.txt: every library compiled into the
Android app, its licence, its copyright lines, and the licence texts.

Usage (from the repository root, with the crates downloaded):
    python3 tools/rush/licences.py
"""
import collections, json, pathlib, re, subprocess

meta = json.loads(subprocess.run(
    ["cargo", "metadata", "--format-version", "1", "--locked", "--offline", "--filter-platform", "aarch64-linux-android"],
    check=True, capture_output=True, text=True).stdout)
pkgs = {p["id"]: p for p in meta["packages"]}
nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
start = next(p["id"] for p in meta["packages"] if p["name"] == "rustudio-android")
seen, todo = set(), [start]
while todo:
    i = todo.pop()
    if i in seen:
        continue
    seen.add(i)
    for d in nodes[i]["deps"]:
        if any(k["kind"] is None for k in d["dep_kinds"]):
            todo.append(d["pkg"])

NAMES = re.compile(r"^(licen[cs]e|copying|notice|copyright|unlicense)", re.I)
COPY = re.compile(r"^\W*(copyright\s+(?:\(c\)|©|[12]\d{3}|the |by )|\(c\)\s|©).*", re.I)
TEXTS = {}
rows = []
for i in sorted(seen, key=lambda i: (pkgs[i]["name"].lower(), pkgs[i]["version"])):
    p = pkgs[i]
    if p["name"].startswith("rustudio"):
        continue
    folder = pathlib.Path(p["manifest_path"]).parent
    lines = []
    for f in sorted(folder.rglob("*")):
        if len(f.relative_to(folder).parts) > 3 or not NAMES.match(f.name) or not f.is_file():
            continue
        s = f.read_text(errors="replace")
        for l in s.splitlines():
            l = " ".join(l.strip(" *#>/-\t").split())
            if COPY.match(l) and "[yyyy]" not in l and "{yyyy}" not in l and "notice" not in l.lower() and "owner" not in l.lower() and "you must" not in l.lower() and len(l) < 200 and l not in lines:
                lines.append(l)
        low = s.lower()
        for key, mark in (("MIT", "permission is hereby granted, free of charge"), ("ISC", "permission to use, copy, modify, and/or distribute"),
                          ("BSD-3-Clause", "neither the name"), ("BSD-2-Clause", "redistributions in binary form"), ("Zlib", "altered source versions"),
                          ("Apache-2.0", "terms and conditions for use, reproduction"), ("Unicode-3.0", "unicode license v3"), ("MPL-2.0", "mozilla public license version 2.0"),
                          ("BSL-1.0", "boost software license"), ("CC0-1.0", "cc0 1.0 universal")):
            if mark in low and key not in TEXTS and (key != "MIT" or len(s) < 1400):
                TEXTS[key] = s.strip()
    if not lines and p["authors"]:
        lines = ["By " + ", ".join(re.sub(r"\s*<[^>]*>", "", a) for a in p["authors"])]
    rows.append((p["name"], p["version"], p["license"] or "see its folder", lines))

out = ["Libraries inside RushStudio, with their licences and copyright lines.",
       "Where a library offers a choice of licences, any of them applies.", ""]
for n, v, l, c in rows:
    out.append(f"{n} {v}: {l}")
    out += ["  " + x for x in c]
used = " ".join(r[2] for r in rows)
for key, text in sorted(TEXTS.items()):
    if key.split("-")[0] in used:
        out += ["", "=" * 40, f"Licence text: {key}", ""]
        if key in ("MIT", "ISC", "BSD-2-Clause", "BSD-3-Clause", "Zlib"):
            text = "\n".join(x for x in text.splitlines() if not COPY.match(" ".join(x.strip(" *#").split())))
        out.append(re.sub(r"\n{3,}", "\n\n", text).strip())
path = pathlib.Path("assets/rush/licences/libraries.txt")
path.parent.mkdir(parents=True, exist_ok=True)
path.write_text("\n".join(x.rstrip() for x in out) + "\n")
print(len(rows), "libraries,", path.stat().st_size, "bytes;", collections.Counter(r[2] for r in rows).most_common(20))
print("no copyright line:", [r[0] for r in rows if not r[3]])
print("texts:", sorted(TEXTS))
