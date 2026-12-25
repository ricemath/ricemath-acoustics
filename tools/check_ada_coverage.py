"""Gate check (standard library only): python3 -I tools/check_ada_coverage.py [--self-test].

Reads the C headers in capi/include/ and finds each function with a `_u` or `_propagate` form
(a `_f32` form counts with its f64 form). Each one must have a function of the same name in
ada/src/ (the Measured overload). A function that cannot have one is in NO_ADA_FORM with its reason;
the reasons are the ones in docs/uncertainty-scope.md. "Not written yet" is not a reason.

--self-test copies ada/src/ to a temporary folder, removes one function there, and checks that the
check fails and names the function. The repository is not changed.
"""

import pathlib
import re
import shutil
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADERS = ["ricemath_acoustics.h", "ricemath_acoustics_uncertain.h"]

# function -> reason it has no same-name Ada overload (kept equal to docs/uncertainty-scope.md)
NO_ADA_FORM = {
    "calibration_level": (
        "`ada/` has no plain `calibration_factor` and no recording package. "
        "An overload needs a plain function of the same name, "
        "and the plain Ada library does not have this module."
    ),
    "loudness_from_power": (
        "`ada/` has no loudness package, so there is no plain function to overload."
    ),
}
BAD_REASONS = ("not written yet", "todo", "later", "missing")

DECL = re.compile(r"\brm_acoustics_([a-z0-9_]+)\(")


def header_functions(include: pathlib.Path) -> set[str]:
    """Return the base names of the functions that have a _u or _propagate form."""
    found: set[str] = set()
    for name in HEADERS:
        text = (include / name).read_text(encoding="utf-8")
        for symbol in DECL.findall(text):
            base = symbol.removesuffix("_f32")
            for suffix in ("_u", "_propagate"):
                if base.endswith(suffix):
                    found.add(base.removesuffix(suffix).removesuffix("_f32"))
    return found


def ada_functions(src: pathlib.Path) -> set[str]:
    """Return the lower-case names declared at least twice (the plain form and an overload)."""
    seen: set[str] = set()
    names: set[str] = set()
    for path in src.glob("*.ads"):
        for match in re.finditer(
            r"^\s*function\s+([A-Za-z0-9_]+)",
            path.read_text(encoding="utf-8"),
            re.MULTILINE,
        ):
            name = match.group(1).lower()
            if name in seen:
                names.add(name)
            seen.add(name)
    return names


def check(
    include: pathlib.Path, src: pathlib.Path, reasons: dict[str, str]
) -> list[str]:
    """Return the errors; each one names the function."""
    errors = []
    declared = header_functions(include)
    have = ada_functions(src)
    for name, reason in reasons.items():
        if name not in declared:
            errors.append(
                f"{name}: in the reasoned list but not a function with a _u or _propagate form"
            )
        if not reason.strip() or any(bad in reason.lower() for bad in BAD_REASONS):
            errors.append(f"{name}: the reason is not a reason")
        if name in have:
            errors.append(
                f"{name}: has an Ada form, so it must leave the reasoned list"
            )
    errors.extend(
        f"{name}: no same-name overload in ada/src/ and not in the reasoned list"
        for name in sorted(declared)
        if name not in have and name not in reasons
    )
    return errors


def scope_errors(reasons: dict[str, str]) -> list[str]:
    """Each listed function is named in docs/uncertainty-scope.md with the text of its reason."""
    text = (ROOT / "docs" / "uncertainty-scope.md").read_text(encoding="utf-8")
    return [
        f"{name}: reason differs from docs/uncertainty-scope.md"
        for name, reason in reasons.items()
        if f"- `{name}`: {reason}" not in text
    ]


def self_test() -> int:
    """Remove one form in a temporary copy of ada/src and expect a named failure."""
    include = ROOT / "capi" / "include"
    have = ada_functions(ROOT / "ada" / "src")
    target = min(header_functions(include) - set(NO_ADA_FORM))
    with tempfile.TemporaryDirectory() as tmp:
        copy = pathlib.Path(tmp) / "src"
        shutil.copytree(ROOT / "ada" / "src", copy)
        removed = 0
        for path in sorted(copy.glob("*.ads")):
            if removed:
                break
            text = path.read_text(encoding="utf-8")
            text, removed = re.subn(
                rf"\bfunction\s+{target}\b",
                f"function Renamed_{target}",
                text,
                count=1,
                flags=re.IGNORECASE,
            )
            path.write_text(text, encoding="utf-8")
        errors = check(include, copy, NO_ADA_FORM)
        if not any(e.startswith(f"{target}:") for e in errors):
            print(f"self-test failed: removing {target} was not found: {errors}")
            return 1
        bad = check(include, copy, {**NO_ADA_FORM, target: "not written yet"})
        if not any("not a reason" in e for e in bad):
            print("self-test failed: a bad reason was accepted")
            return 1
    if target not in have:
        print(f"self-test failed: {target} has no Ada form in the repository")
        return 1
    print(f"self-test ok: removing {target} fails and names it")
    return 0


def main() -> int:
    """Run the check, or the self-test with --self-test."""
    if "--self-test" in sys.argv:
        return self_test()
    errors = check(ROOT / "capi" / "include", ROOT / "ada" / "src", NO_ADA_FORM)
    errors += scope_errors(NO_ADA_FORM)
    for error in errors:
        print(f"ada coverage: {error}")
    if errors:
        return 1
    print(
        f"ada coverage ok: {len(header_functions(ROOT / 'capi' / 'include'))} functions"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
