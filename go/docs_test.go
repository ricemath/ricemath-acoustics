package acoustics

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"runtime"
	"strconv"
	"strings"
	"testing"
)

func docsRead(t *testing.T, path string) string {
	t.Helper()
	return string(repoFile(t, path))
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := docsRead(t, "docs/go.md")
	source := docsRead(t, "go/example_test.go")
	parts := strings.Split(source, "// docs:start\n")
	if len(parts) != 3 {
		t.Fatalf("want two marked examples, got %d", len(parts)-1)
	}
	var outputs []string
	for _, part := range parts[1:] {
		code, tail, ok := strings.Cut(part, "\t// docs:end")
		if !ok {
			t.Fatal("missing docs:end")
		}
		code = strings.ReplaceAll(strings.TrimSuffix(code, "\n"), "\n\t", "\n")
		code = strings.TrimPrefix(code, "\t")
		if !strings.Contains(doc, "```go\n"+code+"\n```") {
			t.Errorf("document missing Go block:\n%s", code)
		}
		_, output, ok := strings.Cut(tail, "// Output:\n")
		if !ok {
			t.Fatal("marked example missing Output")
		}
		output, _, _ = strings.Cut(output, "\n}")
		for _, line := range strings.Split(output, "\n") {
			outputs = append(outputs, strings.TrimPrefix(strings.TrimSpace(line), "// "))
		}
	}
	_, block, ok := strings.Cut(doc, "<!-- expected output of go/example_test.go -->\n\n```text\n")
	if !ok {
		t.Fatal("missing expected output block")
	}
	block, _, closed := strings.Cut(block, "\n```")
	if !closed {
		t.Fatal("unterminated expected output block")
	}
	lines := strings.Split(block, "\n")
	if len(lines) != len(outputs) {
		t.Fatalf("output line count: got %d, want %d", len(lines), len(outputs))
	}
	for i, want := range outputs {
		if lines[i] != want {
			t.Errorf("document output line %d: got %q, want %q", i+1, lines[i], want)
		}
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := docsRead(t, "docs/go.md")
	files, err := os.ReadDir(".")
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, entry := range files {
		if !strings.HasSuffix(entry.Name(), ".go") || strings.HasSuffix(entry.Name(), "_test.go") {
			continue
		}
		file, err := parser.ParseFile(token.NewFileSet(), entry.Name(), docsRead(t, "go/"+entry.Name()), 0)
		if err != nil {
			t.Fatal(err)
		}
		for _, decl := range file.Decls {
			fn, ok := decl.(*ast.FuncDecl)
			if ok && fn.Recv == nil && fn.Name.IsExported() {
				count++
				if !strings.Contains(doc, "`"+fn.Name.Name+"`") {
					t.Errorf("document missing function %s", fn.Name.Name)
				}
			}
		}
	}
	if count != 63 {
		t.Errorf("want 63 public functions, found %d", count)
	}
}

func goFile(t *testing.T, name string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(name))
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func TestDocsReadmeSectionsInOrder(t *testing.T) {
	readme := goFile(t, "README.md")
	pos := 0
	for _, heading := range []string{
		"# acoustics, for Go\n",
		"[![Go Reference](https://pkg.go.dev/badge/ricemath.com/acoustics.svg)](https://pkg.go.dev/ricemath.com/acoustics)",
		"\n## Install\n", "\n## Example\n", "\n## Functions\n", "\n## Errors\n", "\n## Accuracy\n",
		"\n## Versions\n", "\n## Documentation\n", "\n## Licence\n",
	} {
		i := strings.Index(readme[pos:], heading)
		if i < 0 {
			t.Fatalf("README.md section %q missing or out of order", strings.TrimSpace(heading))
		}
		pos += i + len(heading)
	}
}

// readmeBlock returns the body of the first fenced block with the given tag.
func readmeBlock(t *testing.T, readme, tag string) string {
	t.Helper()
	_, rest, ok := strings.Cut(readme, "```"+tag+"\n")
	body, _, closed := strings.Cut(rest, "\n```")
	if !ok || !closed {
		t.Fatalf("README.md has no closed %s block", tag)
	}
	return body
}

// readmeExample is a Go block of the README and the text block after it.
type readmeExample struct{ code, output string }

func readmeExamples(t *testing.T) []readmeExample {
	t.Helper()
	body, _, _ := strings.Cut(goFile(t, "README.md"), "\n## Technical notes")
	pattern := regexp.MustCompile("(?ms)^( *)```go\n(.*?)\n *```\n\n *```text\n(.*?)\n *```$")
	var found []readmeExample
	for _, m := range pattern.FindAllStringSubmatch(body, -1) {
		strip := func(text string) string {
			lines := strings.Split(text, "\n")
			for i, line := range lines {
				lines[i] = strings.TrimPrefix(line, m[1])
			}
			return strings.Join(lines, "\n")
		}
		found = append(found, readmeExample{strip(m[2]), strip(m[3])})
	}
	return found
}

// goRun runs one main package in a temporary workspace that uses this module.
func goRun(t *testing.T, source string) string {
	t.Helper()
	module, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	dir := t.TempDir()
	files := map[string]string{
		"go.mod":  "module example\n\ngo 1.24\n\nrequire ricemath.com/acoustics v0.0.0\n",
		"go.work": "go 1.24\n\nuse .\nuse " + module + "\n",
		"main.go": source,
	}
	for name, text := range files {
		if err := os.WriteFile(filepath.Join(dir, name), []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
	}
	cmd := exec.Command(filepath.Join(runtime.GOROOT(), "bin", "go"), "run", ".")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOPROXY=off", "GOFLAGS=", "GOWORK="+filepath.Join(dir, "go.work"))
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s", err, out)
	}
	return string(out)
}

func TestDocsReadmeExamplesRun(t *testing.T) {
	examples := readmeExamples(t)
	if len(examples) < 60 {
		t.Fatalf("README.md has %d examples, want at least 60", len(examples))
	}
	var source strings.Builder
	source.WriteString("package main\n\nimport \"fmt\"\nimport acoustics \"ricemath.com/acoustics\"\n\n")
	var main strings.Builder
	var fragments []readmeExample
	for _, example := range examples {
		if strings.HasPrefix(example.code, "package main") {
			if got := strings.TrimRight(goRun(t, example.code), "\n"); got != example.output {
				t.Errorf("program output %q, want %q\n%s", got, example.output, example.code)
			}
			continue
		}
		n := len(fragments)
		fragments = append(fragments, example)
		source.WriteString("func ex" + strconv.Itoa(n) + "() {\n")
		for _, line := range strings.Split(example.code, "\n") {
			source.WriteString("\t" + line + "\n")
		}
		source.WriteString("}\n\n")
		main.WriteString("\tfmt.Println(\"=== " + strconv.Itoa(n) + "\")\n\tex" + strconv.Itoa(n) + "()\n")
	}
	source.WriteString("func main() {\n" + main.String() + "}\n")
	chunks := strings.Split(goRun(t, source.String()), "=== ")[1:]
	if len(chunks) != len(fragments) {
		t.Fatalf("got %d outputs for %d examples", len(chunks), len(fragments))
	}
	for i, chunk := range chunks {
		_, got, _ := strings.Cut(chunk, "\n")
		if got = strings.TrimRight(got, "\n"); got != fragments[i].output {
			t.Errorf("example %d output %q, want %q\n%s", i, got, fragments[i].output, fragments[i].code)
		}
	}
}

func TestDocsMarkdownLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)]*)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(goFile(t, name), -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") {
				continue
			}
			if strings.Contains(target, "://") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "../") {
				t.Errorf("%s: link %q is not relative to go/ or https", name, target)
				continue
			}
			if _, err := os.Stat(strings.SplitN(target, "#", 2)[0]); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

func TestDocsChangelogTopVersion(t *testing.T) {
	changelog := goFile(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(changelog)
	if m == nil {
		t.Fatal("CHANGELOG.md has no version heading")
	}
	if m[1] != Version {
		t.Errorf("top version %q, want %q", m[1], Version)
	}
	if !strings.Contains(changelog, "go/v<version>") {
		t.Error("CHANGELOG.md does not name the tag form go/v<version>")
	}
}

func TestDocsNoReplaceLine(t *testing.T) {
	entries, err := os.ReadDir(".")
	if err != nil {
		t.Fatal(err)
	}
	for _, entry := range entries {
		name := entry.Name()
		if entry.IsDir() || name == "docs_test.go" {
			continue
		}
		text := goFile(t, name)
		if strings.Contains(text, "github.com/ricemath/ricemath-acoustics-rust/go") {
			t.Errorf("%s names the old module path", name)
		}
		if regexp.MustCompile(`replace[^\n]*ricemath\.com/acoustics`).MatchString(text) {
			t.Errorf("%s has a replace line", name)
		}
	}
}
