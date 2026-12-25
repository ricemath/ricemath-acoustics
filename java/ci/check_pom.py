"""Check java/pom.xml: well formed, Maven Central fields, version equal to Cargo.toml.

Usage: python3 -I java/ci/check_pom.py java/pom.xml Cargo.toml
Offline: it reads two files and downloads nothing.
"""
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

NS = "{http://maven.apache.org/POM/4.0.0}"
WANT = {
    "groupId": "com.ricemath",
    "artifactId": "ricemath-acoustics",
    "url": "https://ricemath.com",
}
REQUIRED = ("name", "description", "developers/developer/name", "scm/url",
            "scm/connection", "scm/developerConnection")


def _text(root: ET.Element, path: str) -> str:
    node = root.find("/".join(NS + p for p in path.split("/")))
    return (node.text or "").strip() if node is not None else ""


def _field_problems(root: ET.Element) -> list[str]:
    bad = [f"{k} must be {v}, found {_text(root, k)!r}"
           for k, v in WANT.items() if _text(root, k) != v]
    bad += [f"missing {k}" for k in REQUIRED if not _text(root, k)]
    if root.find(f"{NS}dependencies") is not None:
        bad.append("pom.xml must have no dependency")
    return bad


def _licence_plugin_problems(root: ET.Element) -> list[str]:
    names = [n.text or "" for n in root.findall(f"{NS}licenses/{NS}license/{NS}name")]
    bad = [f"{label} licence missing" for key, label in (("MIT", "MIT"), ("Apache", "Apache-2.0"))
           if not any(key in n for n in names)]
    plugins = {n.text for n in root.iter(NS + "artifactId")}
    bad += [f"missing {p}" for p in ("maven-source-plugin", "maven-javadoc-plugin")
            if p not in plugins]
    return bad


def _version_problems(root: ET.Element, cargo_text: str) -> list[str]:
    found = re.search(r'^version\s*=\s*"([^"]+)"', cargo_text, re.MULTILINE)
    if not found:
        return ["Cargo.toml has no version"]
    have = _text(root, "version")
    if have != found.group(1):
        return [f"version {have!r} is not the Cargo.toml version {found.group(1)!r}"]
    return []


def problems(pom_text: str, cargo_text: str) -> list[str]:
    """Return the list of problems of the pom text, empty when it is correct."""
    try:
        root = ET.fromstring(pom_text)  # noqa: S314 - the input is the pom.xml of this repository
    except ET.ParseError as error:
        return [f"pom.xml is not well formed: {error}"]
    return (_field_problems(root) + _licence_plugin_problems(root)
            + _version_problems(root, cargo_text))


def main() -> None:
    """Check the pom and the Cargo.toml named on the command line."""
    pom, cargo = Path(sys.argv[1]), Path(sys.argv[2])
    bad = problems(pom.read_text(encoding="utf-8"), cargo.read_text(encoding="utf-8"))
    for line in bad:
        print("ERROR:", line, file=sys.stderr)
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
