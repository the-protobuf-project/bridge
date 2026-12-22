// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

package petstore_test

import (
	"context"
	"io"
	"net/http"
	"net/http/httptest"
	"testing"

	"google.golang.org/grpc/codes"
	"google.golang.org/grpc/status"

	petpb "example.com/petstore/gen/pet/v1"
	"example.com/petstore/gen/pet/v1/petpbbridge"
	"example.com/petstore/gen/petstore/pet/v1/petpbsvc"
	"example.com/petstore/sdk"
)

// The bridge fills the handlers of protoc-gen-service's server, so the
// service layer's checks and hooks run around each call to the source API.
func TestServiceHandlers(t *testing.T) {
	mock := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Method != http.MethodGet || r.URL.Path != "/pet/10" {
			w.WriteHeader(http.StatusNotFound)
			return
		}
		w.Header().Set("Content-Type", "application/json")
		io.WriteString(w, `{"id":10,"name":"doggie","photoUrls":[]}`)
	}))
	defer mock.Close()
	client, err := sdk.NewClientWithResponses(mock.URL)
	if err != nil {
		t.Fatal(err)
	}
	bridge := petpbbridge.NewPetServiceBridge(client)
	if missing := bridge.Handlers().Missing(); len(missing) != 0 {
		t.Fatalf("handlers left unset: %v", missing)
	}
	srv, err := petpbsvc.NewPetServiceServer(bridge.Handlers(), petpbsvc.NopPetServiceHooks{})
	if err != nil {
		t.Fatal(err)
	}
	got, err := srv.FindPetId(context.Background(), &petpb.FindPetIdRequest{PetId: 10})
	if err != nil {
		t.Fatal(err)
	}
	if got.GetPet().GetName() != "pets/10" || got.GetPet().GetDisplayName() != "doggie" {
		t.Errorf("got %v", got)
	}
	if _, err := srv.FindPetId(context.Background(), &petpb.FindPetIdRequest{PetId: 11}); status.Code(err) != codes.NotFound {
		t.Errorf("a pet the source does not have: %v, want NOT_FOUND", err)
	}
	if _, err := srv.UploadFile(context.Background(), &petpb.UploadFileRequest{PetId: 10}); status.Code(err) != codes.Unimplemented {
		t.Errorf("a method with no call: %v, want UNIMPLEMENTED", err)
	}
}
