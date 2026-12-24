// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

package github_test

import (
	"bytes"
	"encoding/json"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"google.golang.org/grpc/status"
	"google.golang.org/protobuf/encoding/protojson"
)

// recorded is a generated case with what the Go bridge did for it, in the
// form of ../cases: the Rust test runs it and must do the same. path is as
// it was sent, not decoded. The reply has JSON names, as one field's proto
// name can be another's JSON name.
type recorded struct {
	Name    string          `json:"name"`
	Method  string          `json:"method"`
	Request json.RawMessage `json:"request"`
	HTTP    *sent           `json:"http,omitempty"`
	Respond json.RawMessage `json:"respond"`
	Reply   json.RawMessage `json:"reply,omitempty"`
	Code    string          `json:"code,omitempty"`
}

type sent struct {
	Method string          `json:"method"`
	Path   string          `json:"path"`
	Query  string          `json:"query"`
	Body   json.RawMessage `json:"body,omitempty"`
}

// TestRecord runs the cases that casegen wrote to cases.json in the
// directory CASES_ALL names, and writes each with what the bridge did to
// go.json there. It runs only when CASES_ALL is set, as just github does.
func TestRecord(t *testing.T) {
	dir := os.Getenv("CASES_ALL")
	if dir == "" {
		t.Skip("CASES_ALL is not set")
	}
	data, err := os.ReadFile(filepath.Join(dir, "cases.json"))
	if err != nil {
		t.Fatal(err)
	}
	var cases []testCase
	if err := json.Unmarshal(data, &cases); err != nil {
		t.Fatal(err)
	}
	var raw []struct{ Respond json.RawMessage }
	if err := json.Unmarshal(data, &raw); err != nil {
		t.Fatal(err)
	}
	var out bytes.Buffer
	out.WriteString("[\n")
	for i, c := range cases {
		r := record(t, c)
		r.Respond = raw[i].Respond
		line, err := json.Marshal(r)
		if err != nil {
			t.Fatalf("%s: %v", c.Name, err)
		}
		out.Write(line)
		if i < len(cases)-1 {
			out.WriteByte(',')
		}
		out.WriteByte('\n')
	}
	out.WriteString("]\n")
	if err := os.WriteFile(filepath.Join(dir, "go.json"), out.Bytes(), 0o644); err != nil {
		t.Fatal(err)
	}
}

// record makes one case's call and keeps the one request it made, and the
// reply or the code. A case that makes more than one request fails.
func record(t *testing.T, c testCase) recorded {
	got, reply, err := exchange(t, c)
	r := recorded{Name: c.Name, Method: c.Method, Request: c.Request}
	if err != nil {
		r.Code = strings.ToUpper(camelToSnake(status.Code(err).String()))
	} else {
		text, err := protojson.Marshal(reply)
		if err != nil {
			t.Fatalf("%s: %v", c.Name, err)
		}
		r.Reply = text
	}
	switch len(got) {
	case 0:
	case 1:
		g := got[0]
		r.HTTP = &sent{Method: g.method, Path: g.rawPath, Query: g.query}
		if len(g.body) > 0 {
			if !json.Valid(g.body) {
				t.Fatalf("%s: the body is not JSON: %s", c.Name, g.body)
			}
			r.HTTP.Body = g.body
		}
	default:
		t.Fatalf("%s: made %d HTTP requests, want at most 1", c.Name, len(got))
	}
	return r
}
