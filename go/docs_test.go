package acoustics

import (
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"strings"
	"testing"
)

func docsRead(t *testing.T, path string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS(".."), path)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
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
