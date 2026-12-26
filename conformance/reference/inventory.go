// Command inventory extracts the pinned framework declarations and test entry points.
package main

import (
	"bytes"
	"encoding/csv"
	"fmt"
	"go/ast"
	"go/format"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
	"regexp"
	"sort"
	"strings"
)

// references indexes lexical mentions. These are navigation links to source tests,
// not evidence that a Rust implementation passed the corresponding assertion.
func references(files []string, fset *token.FileSet) map[string][]string {
	found := map[string][]string{}
	for _, path := range files {
		if !strings.HasSuffix(path, "_test.go") {
			continue
		}
		tree, err := parser.ParseFile(fset, path, nil, 0)
		if err != nil {
			panic(err)
		}
		for _, decl := range tree.Decls {
			fn, ok := decl.(*ast.FuncDecl)
			if !ok || !(strings.HasPrefix(fn.Name.Name, "Test") || strings.HasPrefix(fn.Name.Name, "Example")) {
				continue
			}
			seen := map[string]bool{}
			ast.Inspect(fn.Body, func(n ast.Node) bool {
				id, ok := n.(*ast.Ident)
				if ok && id.IsExported() && !seen[id.Name] {
					found[id.Name] = append(found[id.Name], fn.Name.Name)
					seen[id.Name] = true
				}
				return true
			})
		}
	}
	return found
}

var demoDir = regexp.MustCompile(`example/demo-([0-9]+)-`)

func target(pkg, path, name string) string {
	switch pkg {
	case "flexbox":
		return "layout"
	case "examples/example-demo":
		return "example-demo"
	case "example":
		if m := demoDir.FindStringSubmatch(path); len(m) > 0 {
			if m[1] == "4" || m[1] == "5" {
				return "excluded: table-only demo"
			}
			return "demo-" + m[1]
		}
		return "demo gallery and embedded table"
	case "internal/keyname":
		return "page and tabapp key normalization"
	}
	receiver, _, ok := strings.Cut(name, ".")
	if ok && ast.IsExported(receiver) {
		return pkg + "::" + receiver
	}
	return pkg
}

func main() {
	root := os.Args[1]
	fset := token.NewFileSet()
	writer := csv.NewWriter(os.Stdout)
	writer.Comma = '\t'
	defer writer.Flush()
	writer.Write([]string{"package", "kind", "symbol", "source", "contract", "case_group", "rust_surface", "source_test_mentions"})
	for _, pkg := range []string{"page", "styles", "overlays", "tabapp", "internal/keyname", "examples/example-demo", "flexbox", "example"} {
		base := filepath.Join(root, pkg)
		if _, err := os.Stat(base); err != nil {
			continue
		}
		var files []string
		filepath.WalkDir(base, func(path string, entry os.DirEntry, err error) error {
			if err != nil {
				return err
			}
			if !entry.IsDir() && strings.HasSuffix(path, ".go") {
				files = append(files, path)
			}
			return nil
		})
		sort.Strings(files)
		index := references(files, fset)
		for _, file := range files {
			tree, err := parser.ParseFile(fset, file, nil, parser.ParseComments)
			if err != nil {
				panic(err)
			}
			path, _ := filepath.Rel(root, file)
			group := strings.TrimSuffix(strings.TrimSuffix(path, ".go"), "_test")
			write := func(kind, name string, pos token.Pos, contract string) {
				leaf := name[strings.LastIndex(name, ".")+1:]
				links := index[leaf]
				if len(links) > 4 {
					links = links[:4]
				}
				writer.Write([]string{pkg, kind, name, fmt.Sprintf("%s:%d", path, fset.Position(pos).Line), strings.Join(strings.Fields(contract), " "), group, target(pkg, path, name), strings.Join(links, ",")})
			}
			signature := func(n ast.Node) string {
				var b bytes.Buffer
				if err := format.Node(&b, fset, n); err != nil {
					panic(err)
				}
				return b.String()
			}
			for _, decl := range tree.Decls {
				switch d := decl.(type) {
				case *ast.FuncDecl:
					name := d.Name.Name
					if strings.HasSuffix(file, "_test.go") {
						for _, prefix := range []string{"Test", "Example", "Benchmark", "Fuzz"} {
							if strings.HasPrefix(name, prefix) {
								write(strings.ToLower(prefix), name, d.Pos(), d.Doc.Text())
								break
							}
						}
					} else if name == "main" && tree.Name.Name == "main" {
						write("entrypoint", "main", d.Pos(), d.Doc.Text())
					} else if d.Name.IsExported() {
						if d.Recv != nil {
							receiver := strings.TrimPrefix(signature(d.Recv.List[0].Type), "*")
							if !ast.IsExported(receiver) {
								continue
							}
							name = receiver + "." + name
						}
						write("func", name, d.Pos(), signature(d.Type)+" "+d.Doc.Text())
					}
				case *ast.GenDecl:
					if strings.HasSuffix(file, "_test.go") {
						continue
					}
					for _, spec := range d.Specs {
						switch s := spec.(type) {
						case *ast.TypeSpec:
							if !s.Name.IsExported() {
								continue
							}
							doc := s.Doc.Text()
							if doc == "" {
								doc = d.Doc.Text()
							}
							write("type", s.Name.Name, s.Pos(), doc)
							if st, ok := s.Type.(*ast.StructType); ok {
								for _, f := range st.Fields.List {
									if len(f.Names) == 0 {
										embedded := strings.TrimPrefix(signature(f.Type), "*")
										if ast.IsExported(embedded) {
											write("embedded", s.Name.Name+"."+embedded, f.Pos(), signature(f.Type))
										}
									}
									for _, n := range f.Names {
										if n.IsExported() {
											write("field", s.Name.Name+"."+n.Name, n.Pos(), signature(f.Type)+" "+f.Comment.Text())
										}
									}
								}
							}
						case *ast.ValueSpec:
							for _, n := range s.Names {
								if n.IsExported() {
									doc := s.Doc.Text()
									if doc == "" {
										doc = d.Doc.Text()
									}
									write(d.Tok.String(), n.Name, n.Pos(), doc)
								}
							}
						}
					}
				}
			}
		}
	}
	writer.Flush()
	if err := writer.Error(); err != nil {
		panic(err)
	}
}
