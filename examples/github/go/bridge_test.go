// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

package github_test

import (
	"encoding/json"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"google.golang.org/grpc/status"
	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
)

// A case of ../cases: one gRPC call, the HTTP request the bridge must
// make for it (none when HTTP is nil), what the mock answers, and the reply
// or the status code the caller must get. Every language runs the same files.
type testCase struct {
	Name      string
	Method    string
	Request   json.RawMessage
	TimeoutMS int `json:"timeout_ms"`
	HTTP      *struct {
		Method, Path, Query string
		Body                any
	}
	Respond struct {
		Status  int
		Body    any
		Raw     string
		Link    string
		DelayMS int `json:"delay_ms"`
	}
	Reply json.RawMessage
	Code  string
}

func TestCases(t *testing.T) {
	files, err := filepath.Glob("../cases/*.json")
	if err != nil || len(files) == 0 {
		t.Fatalf("no cases: %v", err)
	}
	for _, file := range files {
		data, err := os.ReadFile(file)
		if err != nil {
			t.Fatal(err)
		}
		var cases []testCase
		if err := json.Unmarshal(data, &cases); err != nil {
			t.Fatalf("%s: %v", file, err)
		}
		for _, c := range cases {
			t.Run(c.Name, func(t *testing.T) { run(t, c) })
		}
	}
}

func run(t *testing.T, c testCase) {
	got, reply, err := exchange(t, c)

	if c.Code != "" {
		if code := strings.ToUpper(camelToSnake(status.Code(err).String())); code != c.Code {
			t.Errorf("code %s (%v), want %s", code, err, c.Code)
		}
		if strings.Contains(status.Convert(err).Message(), "do not repeat this") {
			t.Errorf("the error repeats the source's body: %v", err)
		}
	} else if err != nil {
		t.Fatalf("call: %v", err)
	} else {
		want := message(t, c.Method, false)
		if err := protojson.Unmarshal(c.Reply, want); err != nil {
			t.Fatalf("want reply: %v", err)
		}
		if !proto.Equal(reply, want) {
			t.Errorf("reply\n got %s\nwant %s", protojson.Format(reply), protojson.Format(want))
		}
	}
	if c.HTTP == nil {
		if len(got) != 0 {
			t.Errorf("made %d HTTP requests, want none", len(got))
		}
		return
	}
	if len(got) != 1 {
		t.Fatalf("made %d HTTP requests, want exactly 1", len(got))
	}
	g := got[0]
	if g.method != c.HTTP.Method || g.path != c.HTTP.Path || g.query != c.HTTP.Query {
		t.Errorf("request %s %s ?%s, want %s %s ?%s", g.method, g.path, g.query, c.HTTP.Method, c.HTTP.Path, c.HTTP.Query)
	}
	if c.HTTP.Body == nil {
		if len(g.body) != 0 {
			t.Errorf("sent the body %s, want none", g.body)
		}
		return
	}
	wantBody, _ := json.Marshal(c.HTTP.Body)
	if !reflect.DeepEqual(decode(t, g.body), decode(t, wantBody)) {
		t.Errorf("body\n got %s\nwant %s", g.body, wantBody)
	}
}
