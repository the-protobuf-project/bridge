// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

package github_test

import (
	"context"
	"encoding/json"
	"io"
	"net"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
	"time"

	"google.golang.org/grpc"
	"google.golang.org/grpc/credentials/insecure"
	"google.golang.org/grpc/test/bufconn"
	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"

	"example.com/github/sdk"
)

// seen is one request that reached the mock. path is decoded; rawPath is
// as it was sent.
type seen struct {
	method, path, rawPath, query string
	body                         []byte
}

// exchange makes a case's gRPC call through the bridge, against a mock that
// answers as the case says. It returns the requests that reached the mock,
// the reply and the call's error.
func exchange(t *testing.T, c testCase) ([]seen, proto.Message, error) {
	t.Helper()
	var got []seen
	mock := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		body, _ := io.ReadAll(r.Body)
		rawPath, _, _ := strings.Cut(r.RequestURI, "?")
		got = append(got, seen{r.Method, r.URL.Path, rawPath, r.URL.RawQuery, body})
		time.Sleep(time.Duration(c.Respond.DelayMS) * time.Millisecond)
		w.Header().Set("Content-Type", "application/json")
		if c.Respond.Link != "" {
			w.Header().Set("Link", c.Respond.Link)
		}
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
	register(srv, client)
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
	return got, reply, err
}
