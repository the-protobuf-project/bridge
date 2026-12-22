// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

package petstore_test

import (
	"context"
	"encoding/json"
	"io"
	"net"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"
	"time"

	"google.golang.org/grpc"
	"google.golang.org/grpc/credentials/insecure"
	"google.golang.org/grpc/status"
	"google.golang.org/grpc/test/bufconn"
	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"

	petpb "example.com/petstore/gen/pet/v1"
	"example.com/petstore/gen/pet/v1/petpbbridge"
	storepb "example.com/petstore/gen/store/v1"
	"example.com/petstore/gen/store/v1/storepbbridge"
	userpb "example.com/petstore/gen/user/v1"
	"example.com/petstore/gen/user/v1/userpbbridge"
	"example.com/petstore/sdk"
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
		DelayMS int `json:"delay_ms"`
	}
	Reply json.RawMessage
	Code  string
}

// seen is one request that reached the mock.
type seen struct {
	method, path, query string
	body                []byte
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
	var got []seen
	mock := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		body, _ := io.ReadAll(r.Body)
		got = append(got, seen{r.Method, r.URL.Path, r.URL.RawQuery, body})
		time.Sleep(time.Duration(c.Respond.DelayMS) * time.Millisecond)
		w.Header().Set("Content-Type", "application/json")
		w.WriteHeader(c.Respond.Status)
		switch {
		case c.Respond.Raw != "":
			io.WriteString(w, c.Respond.Raw)
		case c.Respond.Body != nil:
			json.NewEncoder(w).Encode(c.Respond.Body)
		}
	}))
	defer mock.Close()
	client, err := sdk.NewClientWithResponses(mock.URL)
	if err != nil {
		t.Fatal(err)
	}
	lis := bufconn.Listen(1 << 20)
	srv := grpc.NewServer()
	petpb.RegisterPetServiceServer(srv, petpbbridge.NewPetServiceBridge(client))
	storepb.RegisterStoreServiceServer(srv, storepbbridge.NewStoreServiceBridge(client))
	userpb.RegisterUserServiceServer(srv, userpbbridge.NewUserServiceBridge(client))
	go srv.Serve(lis)
	defer srv.Stop()
	conn, err := grpc.NewClient("passthrough:///bridge", grpc.WithTransportCredentials(insecure.NewCredentials()),
		grpc.WithContextDialer(func(ctx context.Context, _ string) (net.Conn, error) { return lis.DialContext(ctx) }))
	if err != nil {
		t.Fatal(err)
	}
	defer conn.Close()

	req, reply := message(t, c.Method, true), message(t, c.Method, false)
	if err := protojson.Unmarshal(c.Request, req); err != nil {
		t.Fatalf("request: %v", err)
	}
	ctx := context.Background()
	if c.TimeoutMS > 0 {
		var cancel context.CancelFunc
		ctx, cancel = context.WithTimeout(ctx, time.Duration(c.TimeoutMS)*time.Millisecond)
		defer cancel()
	}
	err = conn.Invoke(ctx, c.Method, req, reply)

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
