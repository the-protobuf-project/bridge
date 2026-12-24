// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

// Command casegen writes the generated cases of the GitHub example to
// ../cases-all/cases.json: for each method that reads only and is generated
// in Go and in Rust, gRPC requests and the mock's answers, made from the
// OpenAPI document and the protos. It knows no reply and no HTTP request:
// the Go test records them, and the Rust test must make the same.
package main

import (
	"bytes"
	"encoding/json"
	"flag"
	"fmt"
	"log"
	"os"
	"path/filepath"
	"sort"
	"strings"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protodesc"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/reflect/protoregistry"
	"google.golang.org/protobuf/types/descriptorpb"
)

// kase is one generated case, in the form of ../cases less what the bridge
// does: the HTTP request and the reply or code are left to the recording.
type kase struct {
	Name    string         `json:"name"`
	Method  string         `json:"method"`
	Request map[string]any `json:"request"`
	Respond answer         `json:"respond"`
}

// answer is what the mock sends. Raw keeps the body's bytes, so that both
// mocks send the same ones and a large integer is not read as a float.
type answer struct {
	Status int    `json:"status"`
	Raw    string `json:"raw,omitempty"`
	Link   string `json:"link,omitempty"`
}

func main() {
	dir := flag.String("dir", "..", "the GitHub example's directory")
	flag.Parse()
	doc := readJSON(filepath.Join(*dir, "openapi.json"))
	files := readDescriptors(filepath.Join(*dir, "rust/gen/github.binpb"))
	methods, outside := bothReports(
		filepath.Join(*dir, "go/gen/bridge.report.md"),
		filepath.Join(*dir, "rust/gen/bridge.report.md"))
	ops := operations(doc)
	var cases []kase
	left := outside
	fields := 0
	for _, m := range methods {
		got, empty, why := casesFor(doc, ops, files, m)
		if why != "" {
			left = append(left, m.method+": "+why)
			continue
		}
		for _, f := range empty {
			left = append(left, m.method+": the field "+f+" is left empty, as its type has no sound value")
		}
		fields += len(empty)
		cases = append(cases, got...)
	}
	out := filepath.Join(*dir, "cases-all")
	if err := os.MkdirAll(out, 0o755); err != nil {
		log.Fatal(err)
	}
	writeCases(filepath.Join(out, "cases.json"), cases)
	sort.Strings(left)
	text := strings.Join(left, "\n")
	if text != "" {
		text += "\n"
	}
	if err := os.WriteFile(filepath.Join(out, "left-out.txt"), []byte(text), 0o644); err != nil {
		log.Fatal(err)
	}
	fmt.Printf("casegen: %d methods read only and generated in both languages (%d more in one only): %d cases, %d methods and %d request fields left out (cases-all/left-out.txt)\n",
		len(methods), len(outside), len(cases), len(left)-len(outside)-fields, fields)
}

func readJSON(path string) map[string]any {
	data, err := os.ReadFile(path)
	if err != nil {
		log.Fatal(err)
	}
	dec := json.NewDecoder(bytes.NewReader(data))
	dec.UseNumber()
	var v map[string]any
	if err := dec.Decode(&v); err != nil {
		log.Fatalf("%s: %v", path, err)
	}
	return v
}

func readDescriptors(path string) *protoregistry.Files {
	data, err := os.ReadFile(path)
	if err != nil {
		log.Fatal(err)
	}
	var set descriptorpb.FileDescriptorSet
	if err := proto.Unmarshal(data, &set); err != nil {
		log.Fatalf("%s: %v", path, err)
	}
	files, err := protodesc.NewFiles(&set)
	if err != nil {
		log.Fatalf("%s: %v", path, err)
	}
	return files
}

// method finds a method by its full name, as /package.Service/Method.
func method(files *protoregistry.Files, full string) protoreflect.MethodDescriptor {
	name := strings.Replace(strings.TrimPrefix(full, "/"), "/", ".", 1)
	d, err := files.FindDescriptorByName(protoreflect.FullName(name))
	if err != nil {
		return nil
	}
	md, _ := d.(protoreflect.MethodDescriptor)
	return md
}

// writeCases writes one case on each line, as the files of ../cases do.
func writeCases(path string, cases []kase) {
	var b bytes.Buffer
	b.WriteString("[\n")
	for i, c := range cases {
		line, err := marshal(c)
		if err != nil {
			log.Fatalf("%s: %v", c.Name, err)
		}
		b.Write(line)
		if i < len(cases)-1 {
			b.WriteByte(',')
		}
		b.WriteByte('\n')
	}
	b.WriteString("]\n")
	if err := os.WriteFile(path, b.Bytes(), 0o644); err != nil {
		log.Fatal(err)
	}
}
