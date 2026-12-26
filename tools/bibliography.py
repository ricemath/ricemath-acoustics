"""Register of sources and methods of the public functions.

`--write` makes the generated files; `--check` fails when a rule is broken or a
generated file differs from what `--write` gives. Standard library only.
Form: docs/bibliography/README.md.
"""

import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
RANK = {"none": 0, "via": 1, "direct": 2}
BEGIN = "/// # References"


def load(root: Path) -> dict:
    """Read the register and the lists of one tree."""
    b = root / "docs" / "bibliography"

    def toml(p: Path) -> dict:
        return tomllib.loads(p.read_text()) if p.exists() else {}

    def lines(p: Path) -> list[str]:
        return p.read_text().splitlines() if p.exists() else []

    gaps = {}
    for ln in lines(root / "docs" / "missing-citations.txt"):
        if ln.strip():
            name, _, why = ln.partition("\t")
            gaps[name] = why
    return {
        "works": toml(b / "works.toml"),
        "funcs": toml(b / "functions.toml"),
        "gaps": gaps,
        "first": {x.strip() for x in lines(b / "first-gaps.txt") if x.strip()},
        "withdrawn": {
            x.split("\t")[0] for x in lines(root / "docs" / "withdrawn.txt") if x.strip()
        },
    }


def public_functions(root: Path) -> dict[str, list[tuple[Path, int]]]:
    """Return name -> places of the public functions of src/."""
    out: dict[str, list[tuple[Path, int]]] = {}
    for p in sorted((root / "src").rglob("*.rs")):
        cur = None
        for i, ln in enumerate(p.read_text().splitlines()):
            if ln.startswith("#[cfg(test)]"):
                break
            m = re.match(r"^impl(?:<[^>]*>)?\s+(\w+)(?:<[^>]*>)?\s*\{", ln)
            if m:
                cur = m.group(1)
            elif ln.startswith("impl"):
                cur = "#trait"
            elif ln[:1] not in ("", " ", "}", "#", "/", "\t"):
                cur = None
            m = re.match(r"^\s*pub (?:const )?fn (\w+)", ln)
            if m and cur != "#trait":
                name = (cur + "::" if cur else "") + m.group(1)
                out.setdefault(name, []).append((p, i))
    return out


def headings(root: Path, ref: str) -> bool:
    """Return True when `docs/methods/<m>.md#<heading>` has its heading."""
    m = re.fullmatch(r"docs/methods/([\w-]+)\.md#([\w:*-]+)", ref)
    if not m:
        return False
    p = root / "docs" / "methods" / f"{m.group(1)}.md"
    if not p.exists():
        return False
    slugs = set()
    for ln in p.read_text().splitlines():
        h = re.match(r"^#{2,4} `?([^`]+?)`?\s*$", ln)
        if h:
            slugs.add(re.sub(r"[^\w:*-]", "", h.group(1).strip().lower().replace(" ", "-")))
    return m.group(2).lower() in slugs


def complete(name: str, d: dict, root: Path, seen: tuple = ()) -> bool:
    """Return True when the function is complete by docs/bibliography/README.md."""
    e = d["funcs"].get(name)
    if e is None or name in seen:
        return False
    kind = e.get("kind")
    if kind == "same-as":
        return complete(e.get("of", ""), d, root, (*seen, name))
    if e.get("note") == "withdrawn":
        return True
    if kind in ("definition", "derived"):
        return headings(root, e.get("method", ""))
    for r in e.get("refs", []):
        has_source = r.get("read") in ("direct", "via")
        if has_source and r.get("locator", "missing") != "missing" and r.get("role") != "see-also":
            return True
    return False


def spec_citations(root: Path) -> list[tuple[str, str, str, str]]:
    """Return (file, work, read, source) for each spec citation with a work key."""
    out = []
    for p in sorted((root / "spec").glob("*.yaml")):
        cur: dict = {}
        for ln in (*p.read_text().splitlines(), "- end"):
            m = re.match(r"^\s+- source:\s*(.*)$", ln)
            if m or ln.startswith("- end") or re.match(r"^\S", ln):
                if cur.get("work"):
                    out.append((p.name, cur["work"], cur.get("read", ""), cur.get("source", "")))
                cur = {"source": m.group(1)} if m else {}
                continue
            m = re.match(r"^\s+(work|read):\s*(\S+)", ln)
            if m:
                cur[m.group(1)] = m.group(2).strip("\"'")
    return out


def _check_entry(root: Path, name: str, e: dict, works: dict, funcs: dict) -> list[str]:
    """Return the problems of one entry."""
    bad = []
    if name not in funcs:
        bad.append(f"{name}: not a public function of src/; remove its entry")
    if e.get("kind") not in KINDS:
        bad.append(f"{name}: kind must be one of {sorted(KINDS)}")
    if e.get("kind") == "same-as" or e.get("note") == "withdrawn":
        return bad
    needs = e.get("kind") in ("definition", "derived") or e.get("method")
    if needs and not headings(root, e.get("method", "")):
        want = e.get("method", "docs/methods/<module>.md#<heading>")
        bad.append(f"{name}: method heading missing; write the section {want}")
    for r in e.get("refs", []):
        bad.extend(_check_ref(name, r, works))
    return bad


def _check_ref(name: str, r: dict, works: dict) -> list[str]:
    """Return the problems of one ref."""
    bad = []
    w = r.get("work")
    if w not in works:
        bad.append(f"{name}: ref names no work `{w}`; add [{w}] to works.toml")
    if r.get("read") not in READS:
        bad.append(f"{name}: read of `{w}` must be direct, via or none")
    if r.get("role") not in ROLES:
        bad.append(f"{name}: role of `{w}` must be one of {sorted(ROLES)}")
    if r.get("read") == "via" and r.get("via") not in works:
        bad.append(f"{name}: read via needs `via` = the key of the work that was read")
    if r.get("read") in ("direct", "via") and r.get("locator", "missing") == "missing":
        bad.append(f"{name}: a direct or via ref to `{w}` needs a locator")
    return bad


def _check_gaps(root: Path, d: dict, funcs: dict) -> list[str]:
    """Return the problems of the gap lists."""
    bad = []
    ents = d["funcs"]
    for name, why in sorted(d["gaps"].items()):
        if name not in funcs:
            bad.append(f"{name}: gap name is not in src/; remove the line")
        if name not in d["first"]:
            bad.append(
                f"{name}: gap name is not in first-gaps.txt; the list only gets shorter, "
                "so complete the function instead",
            )
        if name in ents and complete(name, d, root):
            bad.append(f"{name}: complete function is in the gap list; remove the line")
        if not why.strip():
            bad.append(f"{name}: gap line needs a reason after a tab")
    bad.extend(
        f"{n}: first-gaps.txt names no function of src/; remove it"
        for n in sorted(d["first"])
        if n not in funcs
    )
    return bad


def _check_covered(root: Path, d: dict, funcs: dict) -> list[str]:
    """Return the functions with no entry or with an entry that is not complete."""
    bad = []
    for name in sorted(funcs):
        if name in d["withdrawn"]:
            continue
        if name not in d["funcs"] and name not in d["gaps"]:
            bad.append(
                f"{name}: public function with no entry; add it to "
                "docs/bibliography/functions.toml or to docs/missing-citations.txt "
                "with a reason",
            )
        elif name in d["funcs"] and name not in d["gaps"] and not complete(name, d, root):
            bad.append(
                f"{name}: not complete and not in docs/missing-citations.txt; "
                "add it with a reason",
            )
    return bad


def _check_withdrawn(d: dict) -> list[str]:
    """Return the problems of the closed functions."""
    bad = []
    for name in sorted(d["withdrawn"]):
        e = d["funcs"].get(name)
        if e is None or e.get("kind") != "definition" or e.get("note") != "withdrawn" \
                or e.get("refs"):
            bad.append(
                f'{name}: withdrawn function needs kind "definition", note "withdrawn" '
                "and no refs",
            )
        if name in d["gaps"]:
            bad.append(f"{name}: withdrawn function is not in the gap list")
    return bad


def _check_specs(root: Path, d: dict) -> list[str]:
    """Return the spec citations that name no work or say more than the register."""
    best: dict[str, int] = {}
    for e in d["funcs"].values():
        for r in e.get("refs", []):
            w = r.get("work", "")
            best[w] = max(best.get(w, 0), RANK.get(r.get("read"), 0))
    bad = []
    for f, w, read, _src in spec_citations(root):
        if w not in d["works"]:
            bad.append(f"spec/{f}: citation names no work `{w}`")
        elif RANK.get(read, 0) > best.get(w, 0):
            bad.append(
                f"spec/{f}: read `{read}` of `{w}` says more than the register; "
                "write the register state",
            )
    return bad


def check_data(root: Path, d: dict, funcs: dict) -> list[str]:
    """Return the problems of the register, as `name: what to write`."""
    bad = _check_covered(root, d, funcs)
    for name, e in sorted(d["funcs"].items()):
        if not name.endswith("::*"):
            if e.get("kind") == "same-as" and e.get("of") not in d["funcs"]:
                bad.append(f"{name}: same-as needs `of` = an entry")
            bad.extend(_check_entry(root, name, e, d["works"], funcs))
    return bad + _check_gaps(root, d, funcs) + _check_withdrawn(d) + _check_specs(root, d)


def short(w: dict) -> str:
    """Short name of a work: authors, year."""
    a = w.get("authors", ["?"])
    first = a[0].split(",")[0]
    year = w.get("year", "")
    if len(a) == 1:
        return f"{first} {year}"
    if len(a) > 2:
        return f"{first} and others {year}"
    return f"{first} and {a[1].split(',')[0]} {year}"


def cite(w: dict) -> str:
    """One plain line for a work."""
    parts = [" and ".join(w.get("authors", [])), str(w.get("year", "")), w.get("title", "")]
    cont = w.get("container", "")
    if cont:
        v = w.get("volume", "")
        if w.get("issue"):
            v += f"({w['issue']})"
        parts.append(", ".join(x for x in (cont, v, w.get("pages", "")) if x))
    if w.get("publisher"):
        parts.append(w["publisher"])
    if w.get("doi"):
        parts.append("doi:" + w["doi"])
    elif w.get("url"):
        parts.append(w["url"])
    return ". ".join(p for p in parts if p)


def bib(d: dict) -> str:
    """works.bib text."""
    kinds = {"paper": "article", "book": "book", "report": "techreport", "standard": "misc"}
    out = ["% Made by tools/bibliography.py --write. Do not edit by hand.\n"]
    for key, w in sorted(d["works"].items()):
        out.extend((
            f"@{kinds.get(w.get('kind'), 'misc')}{{{key},",
            "  author = {" + " and ".join(w.get("authors", [])) + "},",
            "  title = {" + w.get("title", "") + "},",
            "  year = {" + str(w.get("year", "")) + "},",
        ))
        for k, b in BIBFIELDS:
            if w.get(k):
                out.append(f"  {b} = {{{w[k]}}},")
        out.append("}\n")
    return "\n".join(out)


BIBFIELDS = (
    ("container", "journal"),
    ("volume", "volume"),
    ("issue", "number"),
    ("pages", "pages"),
    ("publisher", "publisher"),
    ("doi", "doi"),
    ("url", "url"),
)
READ_WORDS = {
    "direct": "read directly by the author of the spec",
    "via": "taken from another work that was read",
    "none": "not read",
}


def users(d: dict) -> dict[str, list[tuple[str, dict]]]:
    """Map work key -> functions that cite it."""
    out: dict[str, list[tuple[str, dict]]] = {}
    for name, e in sorted(d["funcs"].items()):
        for r in e.get("refs", []):
            out.setdefault(r.get("work", ""), []).append((name, r))
    return out


def page(d: dict, funcs: dict, root: Path) -> str:
    """docs/pages/bibliography.md text."""
    use = users(d)
    done = sum(1 for n in funcs if complete(n, d, root))
    out = [
        "# Bibliography",
        "",
        "Made by `tools/bibliography.py --write`. Do not edit by hand.",
        "",
        (
            f"{done} of {len(funcs)} public functions are complete: each has a source that "
            "was read and a locator, or a full derivation in its method section. The others "
            "are listed in `docs/missing-citations.txt`."
        ),
        (
            "A free paper gives us the formula, not the right to copy its text, tables or "
            "figures."
        ),
        "",
    ]
    for key, w in sorted(d["works"].items()):
        out += [f"## {short(w)} (`{key}`)", "", cite(w), ""]
        out.extend((f"Publication data checked: {w.get('checked', 'no')}.", ""))
        for name, r in use.get(key, []):
            via = f" (via `{r['via']}`)" if r.get("via") else ""
            words = READ_WORDS.get(str(r.get("read")), "")
            out.append(f"- `{name}`: {r.get('role')}, {r.get('locator', 'missing')}; {words}{via}.")
        if key not in use:
            out.append("- No function uses it.")
        out.append("")
    return "\n".join(out)


_HOME: dict[str, str] = {}
_HERE: list[str] = [""]


def link_target(of: str) -> str:
    """Return the rustdoc link path of a function: crate path when in another module."""
    mod = _HOME.get(of, "")
    if mod and mod != _HERE[0]:
        return f"crate::{mod}::{of}"
    return of


def refs_lines(name: str, d: dict) -> list[str]:
    """Return the rustdoc lines of the References part of a function."""
    e = d["funcs"].get(name)
    if e is None:
        return []
    out = [BEGIN, "///"]
    if e.get("kind") == "same-as":
        out.append(f"/// Same as [`{link_target(e['of'])}`]: see the references there.")
        return out
    if e.get("note") == "withdrawn":
        out.append("/// Withdrawn: closed by the owner; see `docs/withdrawn.txt`.")
        return out
    for r in e.get("refs", []):
        w = d["works"].get(r["work"], {})
        via = f", via `{r['via']}`" if r.get("via") else ""
        loc = r.get("locator", "missing")
        out.append(f"/// - {short(w)}, {loc} ({r.get('role')}; read: {r.get('read')}{via}).")
    if not e.get("refs"):
        out.append(f"/// - {e.get('kind')}: the equation is in the method section.")
    if e.get("method"):
        out.append(f"/// - Method: `{e['method']}`.")
    if name in d["gaps"]:
        why = re.sub(r"\b([a-z]+(?:_[a-z]+)+)\b", r"`\1`", d["gaps"][name])
        out.append(f"/// - Gap: {why}.")
    return out


def rust_text(path: Path, spots: list[tuple[str, int]], d: dict) -> str:
    """Return the file text with the References part of each function set."""
    lines = path.read_text().split("\n")
    _HERE[0] = path.stem
    for name, idx in sorted(spots, key=lambda s: -s[1]):
        j = idx - 1
        while j >= 0 and lines[j].lstrip().startswith("#["):
            j -= 1
        end = j
        k = end
        while k >= 0 and lines[k].lstrip().startswith("///"):
            k -= 1
        start = k + 1
        pad = lines[idx][: len(lines[idx]) - len(lines[idx].lstrip())]
        block = [x.strip() for x in lines[start:end + 1]]
        if BEGIN in block:
            cut = block.index(BEGIN)
            block = block[:cut]
            while block and block[-1] == "///":
                block.pop()
        new = refs_lines(name, d)
        if new:
            if block:
                block.append("///")
            block += new
        block = [pad + x for x in block]
        lines[start:end + 1] = block
    return "\n".join(lines)


def rustdoc_files(d: dict, funcs: dict) -> dict[Path, str]:
    """Map src path -> new text, for the files that hold an entry."""
    by: dict[Path, list[tuple[str, int]]] = {}
    _HOME.clear()
    for name, places in funcs.items():
        if len(places) == 1 and "::" not in name:
            _HOME[name] = places[0][0].stem
    for name, places in funcs.items():
        if name in d["funcs"]:
            for p, i in places:
                by.setdefault(p, []).append((name, i))
    return {p: rust_text(p, s, d) for p, s in by.items()}


def section(text: str, name: str) -> tuple[int, int]:
    """Line range of the `### name` section of a functions.md text."""
    lines = text.split("\n")
    for i, ln in enumerate(lines):
        if ln.strip() in (f"### {name}", f"### `{name}`"):
            j = i + 1
            while j < len(lines) and not lines[j].startswith(("### ", "## ")):
                j += 1
            return i, j
    return -1, -1


def sources_line(name: str, d: dict) -> str:
    """Return the Sources line of the functions page."""
    e = d["funcs"][name]
    if e.get("kind") == "same-as":
        return f"**Sources:** same as [{e['of']}](#{e['of'].lower()})."
    if e.get("note") == "withdrawn":
        return "**Sources:** withdrawn; see the page of closed functions."
    ws = "; ".join(
        f"{short(d['works'].get(r['work'], {}))}, {r.get('locator')} ({r.get('read')})"
        for r in e.get("refs", [])
    )
    state = "gap: " + d["gaps"][name] if name in d["gaps"] else "complete"
    return f"**Sources:** {ws + '; ' if ws else ''}method in `{e.get('method', 'none')}` ({state})."


def strip_marked(text: str, prefix: str) -> list[str]:
    """Lines of text without the lines that start with prefix and the blank line after each."""
    out: list[str] = []
    skip = False
    for ln in text.split("\n"):
        if skip and ln == "":
            skip = False
            continue
        skip = False
        if ln.startswith(prefix):
            skip = True
            continue
        out.append(ln)
    return out


def pages_text(d: dict, root: Path) -> str | None:
    """docs/pages/functions.md with a Sources line in each section."""
    p = root / "docs" / "pages" / "functions.md"
    if not p.exists():
        return None
    text = "\n".join(strip_marked(p.read_text(), "**Sources:** "))
    for name in sorted(d["funcs"]):
        a, _b = section(text, name)
        if a < 0 or d["funcs"][name].get("kind") is None:
            continue
        lines = text.split("\n")
        lines[a + 2:a + 2] = [sources_line(name, d), ""]
        text = "\n".join(lines)
    return text


def readme_text(root: Path, d: dict, funcs: dict) -> str | None:
    """README.md with the one Sources line."""
    p = root / "README.md"
    if not p.exists():
        return None
    done = sum(1 for n in funcs if complete(n, d, root))
    line = (
        f"Sources: {done} of {len(funcs)} public functions have a read source or a full "
        "derivation; see the [bibliography](docs/pages/bibliography.md)."
    )
    out = strip_marked(p.read_text(), "Sources: ")
    for i, ln in enumerate(out):
        if ln.startswith("## In plain words"):
            out[i + 2:i + 2] = [line, ""]
            break
    else:
        out[2:2] = [line, ""]
    return "\n".join(out)


def outputs(root: Path, d: dict, funcs: dict) -> dict[Path, str]:
    """Every generated file and its text."""
    out = {
        root / "docs" / "bibliography" / "works.bib": bib(d),
        root / "docs" / "pages" / "bibliography.md": page(d, funcs, root),
    }
    out.update(rustdoc_files(d, funcs))
    extra = {
        root / "docs" / "pages" / "functions.md": pages_text(d, root),
        root / "README.md": readme_text(root, d, funcs),
    }
    out.update({p: t for p, t in extra.items() if t is not None})
    return out


def main(argv: list[str], root: Path = ROOT) -> int:
    """Run `--write` or `--check`."""
    if len(argv) != 1 or argv[0] not in ("--write", "--check"):
        print("usage: bibliography.py --write | --check")
        return 2
    d = load(root)
    funcs = public_functions(root)
    if argv[0] == "--write":
        for p, t in outputs(root, d, funcs).items():
            if not p.exists() or p.read_text() != t:
                p.write_text(t)
        return 0
    bad = check_data(root, d, funcs)
    if not bad:
        for p, t in outputs(root, d, funcs).items():
            if not p.exists() or p.read_text() != t:
                bad.append(
                    f"{p.relative_to(root)}: differs from what --write gives; "
                    "run `python3 -I tools/bibliography.py --write`",
                )
    for b in bad:
        print("bibliography: " + b)
    if bad:
        return 1
    print("bibliography: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
