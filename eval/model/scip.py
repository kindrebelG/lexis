"""What rust-analyzer says every name in a repository stands for, out of its
SCIP index: the columns tsc.mjs writes, and the files it saw. Reads only.
   rust-analyzer scip DIR --output index.scip
   python3 -I scip.py DIR index.scip files.txt [prefix] > truth.tsv
`prefix` is where the indexed crate lies inside the repository."""
import os, re, sys, collections

SKIPPED = ("vendor/", "third_party/")
# Said by the language, not named by anybody.
KEYWORDS = {"self", "Self", "super", "crate"}
# What tsc.mjs leaves out of TypeScript: bringing a name in is not using it.
BRINGS = re.compile(rb"(?m)^[ \t]*(?:pub(?:\([^)]*\))?[ \t]+)?(?:use\s[^;]*;|mod[ \t]+\w+[ \t]*;|extern[ \t]+crate[^;]*;)")

def varint(b, i):
    r = s = 0
    while True:
        c = b[i]; i += 1; r |= (c & 127) << s; s += 7
        if c < 128: return r, i

def fields(b):
    i = 0
    while i < len(b):
        k, i = varint(b, i)
        if k & 7 == 0: v, i = varint(b, i)
        elif k & 7 == 2: n, i = varint(b, i); v = b[i:i + n]; i += n
        else: n = 8 if k & 7 == 1 else 4; v = b[i:i + n]; i += n
        yield k >> 3, v

def numbers(b):
    i = 0
    while i < len(b):
        v, i = varint(b, i)
        yield v

def occurrences(document):
    for k, v in fields(document):
        if k != 2: continue
        o = dict(fields(v))
        r = list(numbers(o[1]))
        # (line, start, end line, end)
        yield (r[0], r[1], r[0], r[2]) if len(r) == 3 else tuple(r), o.get(2, b"").decode(), o.get(3, 0) & 1

def shared(a, b):
    return next((i for i, (x, y) in enumerate(zip(a, b)) if x != y), min(len(a), len(b)))

def read(root, index, prefix=""):
    """(user file, name, defining file, defined name, line) of every use, and the files."""
    documents = {}
    for k, v in fields(open(index, "rb").read()):
        if k != 2: continue
        path = prefix + next(x for n, x in fields(v) if n == 1).decode()
        if not path.startswith(SKIPPED) and os.path.isfile(os.path.join(root, path)):
            documents[path] = list(occurrences(v))
    texts = {p: open(os.path.join(root, p), "rb").read() for p in documents}
    starts = {p: [0] + [m.end() for m in re.finditer(rb"\n", t)] for p, t in texts.items()}
    text = lambda p, r: texts[p][starts[p][r[0]] + r[1]:starts[p][r[2]] + r[3]].decode(errors="replace").removeprefix("r#")

    defined = collections.defaultdict(set)
    for path, found in documents.items():
        for r, symbol, is_definition in found:
            if is_definition and not symbol.startswith("local "):
                # A module that is a file is defined by the whole of it.
                whole = symbol.endswith("/") and r[0] != r[2]
                defined[symbol].add((path, "*" if whole else text(path, r)))

    out = set()
    for path, found in documents.items():
        brought = [m.span() for m in BRINGS.finditer(texts[path])]
        for r, symbol, is_definition in found:
            # Locals, parameters and type parameters are nobody's concern.
            if is_definition or symbol.startswith("local ") or symbol.endswith("]") or symbol not in defined:
                continue
            name, at = text(path, r), starts[path][r[0]] + r[1]
            if name in KEYWORDS or not name.isidentifier() or any(a <= at < b for a, b in brought):
                continue
            # Several crates may hold a symbol of one name: the nearest is meant.
            to = max(sorted(defined[symbol]), key=lambda d: (d[0] == path, shared(d[0], path)))
            out.add((path, name, *to, r[0] + 1))
    return out, sorted(documents)

def main(root, index, listed, prefix=""):
    found, documents = read(root, index, prefix)
    rows = sorted({row[:4] for row in found})
    open(listed, "w").write("\n".join(documents))
    print("\n".join("\t".join(row) for row in rows))
    print(f"{len(documents)} files, {len(rows)} uses", file=sys.stderr)

if __name__ == "__main__":
    main(*sys.argv[1:])
