package acoustics

import (
	"io/fs"
	"os"
	"path/filepath"
	"testing"

	"ricemath.com/acoustics/internal/fixture"
)

// repoRoot returns the parent folder of the folder that holds go.mod, above the test folder.
func repoRoot(t *testing.T) string {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			return filepath.Dir(dir)
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			t.Fatal("go.mod not found above the test folder")
		}
		dir = parent
	}
}

// repoPath gives the path of rel in the repository. A missing path is a fault when
// RICEMATH_REPO_TESTS is 1, and a skip otherwise.
func repoPath(t *testing.T, rel string) string {
	t.Helper()
	path := filepath.Join(repoRoot(t), filepath.FromSlash(rel))
	if _, err := os.Stat(path); err != nil {
		if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
			t.Fatalf("%s: missing in the repository (%v)", rel, err)
		}
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	return path
}

// repoFile reads the file rel, a path from the repository root.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(repoPath(t, rel))
	if err != nil {
		t.Fatal(err)
	}
	return data
}

// repoDir opens the folder rel, a path from the repository root.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	return os.DirFS(repoPath(t, rel))
}

// repoTable reads the fixture table rel, a path from the repository root.
func repoTable(t *testing.T, rel string) *fixture.Table {
	t.Helper()
	return must(fixture.Read(repoPath(t, rel)))
}
