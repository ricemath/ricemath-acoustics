import re, glob
names = set()
for f in glob.glob("src/*.rs"):
    t = open(f).read()
    names |= set(re.findall(r"(?m)^pub fn ([a-z0-9_]+_(?:u|propagate))\b", t))
    for m in re.finditer(r'(?m)^u_forms!\(\n\s+"[a-z]+",\n\s+[a-z_0-9]+,\n\s+([a-z_0-9]+),\n\s+([a-z_0-9]+),', t):
        names |= {m.group(1), m.group(2)}
names = sorted(names)
items, cur = [], "\t"
for n in names:
    it = '"%s", ' % n
    if len(cur) + len(it) > 110:
        items.append(cur.rstrip()); cur = "\t"
    cur += it
items.append(cur.rstrip())
lst = "\n".join(items)
p = "go/weighting_test.go"
s = open(p).read()
old = s[s.index("\t\t\t// The uncertain forms of Rust are not in this language yet."):s.index("\t\t\tfound[match[1]] = true")]
new = """\t\t\tif strings.HasSuffix(match[1], "_u") || strings.HasSuffix(match[1], "_propagate") {
\t\t\t\trustUncertain[match[1]] = true
\t\t\t\tcontinue
\t\t\t}
"""
s = s.replace(old, new)
s = s.replace("\tfound := map[string]bool{}\n", "\tfound := map[string]bool{}\n\trustUncertain := map[string]bool{}\n", 1)
s = s.replace("\t\tsource, _, _ = strings.Cut(source, \"#[cfg(test)]\")\n", """\t\tsource, _, _ = strings.Cut(source, "#[cfg(test)]")
\t\t// A macro `u_forms!` writes the `_u` and `_propagate` forms of a function: its call names them.
\t\tfor _, match := range macroForms.FindAllStringSubmatch(source, -1) {
\t\t\trustUncertain[match[1]] = true
\t\t\trustUncertain[match[2]] = true
\t\t}
""", 1)
s = s.replace("\tpattern := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)\n", "\tpattern := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)\n\tmacroForms := regexp.MustCompile(`(?m)^u_forms!\\(\\n\\s+\"[a-z]+\",\\n\\s+[a-z0-9_]+,\\n\\s+([a-z0-9_]+),\\n\\s+([a-z0-9_]+),`)\n", 1)
tail = """	// Every Rust function with uncertainty must have a Go function or be named in pendingGo.
	for name := range rustUncertain {
		_, inGo := ports[name]
		require(t, inGo || pendingGo[name], "missing Go function %s", name)
	}
	for name := range pendingGo {
		_, inGo := ports[name]
		require(t, rustUncertain[name] && !inGo, "pendingGo has %s, which Go has or Rust has not", name)
	}
}
"""
idx = s.rindex("\t}\n}\n", 0, s.index("func ", s.index("TestEveryRustFunctionHasAGoFunction")+10)) if "func " in s[s.index("TestEveryRustFunctionHasAGoFunction")+10:] else None
open("/dev/stdout","w").write("")
open(p, "w").write(s)
open("docs/worker-notes/go_tail.txt","w").write(tail)
open("docs/worker-notes/go_list.txt","w").write(lst+"\n")
