//go:build cgo && ricemath_capi

package acousticscgo

import (
	"os"
	"path/filepath"
	"testing"
)

// repoPath gives the path of rel, a path from the repository root (the parent of the folder with go.mod).
func repoPath(t *testing.T, rel string) string {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			break
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			t.Fatal("go.mod not found above the test folder")
		}
		dir = parent
	}
	path := filepath.Join(filepath.Dir(dir), filepath.FromSlash(rel))
	if _, err := os.Stat(path); err != nil {
		if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
			t.Fatalf("%s: missing in the repository (%v)", rel, err)
		}
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	return path
}
