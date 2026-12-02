// Package fixture reads the shared, generated acoustics reference tables.
package fixture

import (
	"bufio"
	"bytes"
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"strconv"
	"strings"
)

// Table holds the tab-separated column names and data rows.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read loads a table, ignoring comment lines beginning with #.
func Read(path string) (*Table, error) {
	data, err := fs.ReadFile(os.DirFS(filepath.Dir(path)), filepath.Base(path))
	if err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	table := &Table{}
	scanner := bufio.NewScanner(bytes.NewReader(data))
	scanner.Buffer(make([]byte, 4096), 16*1024*1024)
	for line := 1; scanner.Scan(); line++ {
		text := scanner.Text()
		if strings.HasPrefix(text, "#") {
			continue
		}
		fields := strings.Split(text, "\t")
		if table.Columns == nil {
			table.Columns = fields
			continue
		}
		if len(fields) != len(table.Columns) {
			return nil, fmt.Errorf("fixture line %d: got %d fields, want %d", line, len(fields), len(table.Columns))
		}
		table.Rows = append(table.Rows, fields)
	}
	if err := scanner.Err(); err != nil {
		return nil, fmt.Errorf("scan fixture: %w", err)
	}
	if table.Columns == nil {
		return nil, fmt.Errorf("fixture has no header")
	}
	return table, nil
}

// Col returns the index of name, or -1 when it is absent.
func (t *Table) Col(name string) int {
	for index, column := range t.Columns {
		if column == name {
			return index
		}
	}
	return -1
}

// Float parses a numeric field; a dash represents an absent value.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	return v, err == nil, err
}

// Floats parses a separated list; a dash represents an absent list.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, sep)
	values := make([]float64, len(fields))
	for index, item := range fields {
		value, ok, err := Float(item)
		if err != nil {
			return nil, fmt.Errorf("fixture list item %d: %w", index, err)
		}
		if !ok {
			return nil, fmt.Errorf("fixture list item %d is absent", index)
		}
		values[index] = value
	}
	return values, nil
}
