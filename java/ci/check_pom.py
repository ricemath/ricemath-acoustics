"""Check java/pom.xml: well formed, Maven Central fields, version equal to Cargo.toml.

Usage: python3 -I java/ci/check_pom.py java/pom.xml Cargo.toml
Offline: it reads two files and downloads nothing.
"""
import re
import sys
import xml.etree.ElementTree as ET

NS = "{http://maven.apache.org/POM/4.0.0}"


def problems(pom_text, cargo_text):
    bad = []
    try:
        root = ET.fromstring(pom_text)
    except ET.ParseError as error:
        return [f"pom.xml is not well formed: {error}"]

    def text(path):
        node = root.find("/".join(NS + p for p in path.split("/")))
        return (node.text or "").strip() if node is not None else ""

    want = {
        "groupId": "com.ricemath",
        "artifactId": "ricemath-acoustics",
        "url": "https://ricemath.com",
    }
    for key, value in want.items():
        if text(key) != value:
            bad.append(f"{key} must be {value}, found {text(key)!r}")
    for key in ("name", "description", "developers/developer/name", "scm/url",
                "scm/connection", "scm/developerConnection"):
        if not text(key):
            bad.append(f"missing {key}")
    licences = [n.text for n in root.findall(f"{NS}licenses/{NS}license/{NS}name")]
    if not any("MIT" in (n or "") for n in licences):
        bad.append("MIT licence missing")
    if not any("Apache" in (n or "") for n in licences):
        bad.append("Apache-2.0 licence missing")
    if root.find(f"{NS}dependencies") is not None:
        bad.append("pom.xml must have no dependency")
    plugins = {n.text for n in root.iter(NS + "artifactId")}
    for plugin in ("maven-source-plugin", "maven-javadoc-plugin"):
        if plugin not in plugins:
            bad.append(f"missing {plugin}")
    found = re.search(r'^version\s*=\s*"([^"]+)"', cargo_text, re.M)
    if not found:
        bad.append("Cargo.toml has no version")
    elif text("version") != found.group(1):
        bad.append(f"version {text('version')!r} is not the Cargo.toml version {found.group(1)!r}")
    return bad


def main():
    pom, cargo = sys.argv[1], sys.argv[2]
    with open(pom, encoding="utf-8") as a, open(cargo, encoding="utf-8") as b:
        bad = problems(a.read(), b.read())
    for line in bad:
        print("ERROR:", line, file=sys.stderr)
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
