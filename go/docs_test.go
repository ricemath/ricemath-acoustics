package acoustics

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"regexp"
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
	// The existing Rust/Go parity test checks this same set of 63 free functions.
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
	data, err := os.ReadFile(name)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func TestDocsReadmeSectionsInOrder(t *testing.T) {
	readme := goFile(t, "README.md")
	pos := 0
	for _, heading := range []string{
		"# acoustics\n",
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
	if !ok {
		t.Fatalf("README.md has no %s block", tag)
	}
	body, _, ok := strings.Cut(rest, "\n```")
	if !ok {
		t.Fatalf("README.md %s block is not closed", tag)
	}
	return body
}

func TestDocsReadmeHoldsTheFirstExample(t *testing.T) {
	parts := strings.Split(goFile(t, "example_test.go"), "// docs:start\n")
	if len(parts) < 2 {
		t.Fatal("no marked example")
	}
	code, tail, ok := strings.Cut(parts[1], "\t// docs:end")
	if !ok {
		t.Fatal("missing docs:end")
	}
	readme := goFile(t, "README.md")
	var got, want []string
	for _, line := range strings.Split(readmeBlock(t, readme, "go"), "\n") {
		trimmed := strings.TrimSpace(line)
		switch {
		case line == "package main", line == "func main() {", line == "}", line == "import (", line == ")",
			trimmed == "", strings.HasPrefix(trimmed, "\"fmt\""), strings.HasPrefix(trimmed, "acoustics \""):
		default:
			got = append(got, line)
		}
	}
	for _, line := range strings.Split(code, "\n") {
		if strings.TrimSpace(line) != "" {
			want = append(want, line)
		}
	}
	if strings.Join(got, "\n") != strings.Join(want, "\n") {
		t.Errorf("README.md go block differs from the example:\n%s\nwant:\n%s", strings.Join(got, "\n"), strings.Join(want, "\n"))
	}
	_, output, _ := strings.Cut(tail, "// Output:\n")
	output, _, _ = strings.Cut(output, "\n}")
	wantLines := strings.Split(output, "\n")
	gotLines := strings.Split(readmeBlock(t, readme, "text"), "\n")
	if len(gotLines) != len(wantLines) {
		t.Fatalf("README.md output has %d lines, want %d", len(gotLines), len(wantLines))
	}
	for i, line := range wantLines {
		if w := strings.TrimPrefix(strings.TrimSpace(line), "// "); gotLines[i] != w {
			t.Errorf("README.md output line %d: got %q, want %q", i+1, gotLines[i], w)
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
		for _, line := range strings.Split(text, "\n") {
			if strings.Contains(line, "replace") && strings.Contains(line, "ricemath.com/acoustics") {
				t.Errorf("%s has a replace line: %q", name, line)
			}
		}
	}
}
