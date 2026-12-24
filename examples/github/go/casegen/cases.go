// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

package main

import (
	"bytes"
	"encoding/json"
	"sort"
	"strconv"
	"strings"

	"google.golang.org/protobuf/reflect/protoregistry"
)

// The Link header of a full case: a next page, as GitHub sends it.
const nextLink = `<https://api.github.com/x?per_page=30&page=4>; rel="next", <https://api.github.com/x?page=9>; rel="last"`

// operations indexes the document's operations by operationId.
func operations(doc map[string]any) map[string]map[string]any {
	out := map[string]map[string]any{}
	for _, item := range asMap(doc["paths"]) {
		for _, op := range asMap(item) {
			if o, ok := op.(map[string]any); ok {
				if id, ok := o["operationId"].(string); ok {
					out[id] = o
				}
			}
		}
	}
	return out
}

// casesFor makes a method's cases: every request field and every property
// of the answer; only the required ones; when the answer may hold nulls,
// every property with a null where the schema allows one; and an answer
// that is not JSON. It names the request fields it leaves empty, and says
// why when it can make no case.
func casesFor(doc map[string]any, ops map[string]map[string]any, files *protoregistry.Files, m row) ([]kase, []string, string) {
	md := method(files, m.method)
	if md == nil {
		return nil, nil, "not in the descriptors"
	}
	op, ok := ops[m.opID]
	if !ok {
		return nil, nil, "the operation " + m.opID + " is not in the document"
	}
	status, schema, why := reply(doc, op)
	if why != "" {
		return nil, nil, why
	}
	full, empty, why := request(md, true)
	if why != "" {
		return nil, nil, why
	}
	least, _, _ := request(md, false)
	if schema == nil {
		return []kase{
			{m.method + " full", m.method, full, answer{Status: status, Link: nextLink}},
			{m.method + " required", m.method, least, answer{Status: status}},
		}, empty, ""
	}
	g := &gen{doc: doc}
	bodies := []struct {
		mode    mode
		name    string
		request map[string]any
	}{{all, "full", full}, {required, "required", least}, {nulls, "nulls", least}}
	var out []kase
	seen := map[string]bool{}
	for _, b := range bodies {
		g.mode = b.mode
		v, _ := g.value(schema, 0)
		raw, err := marshal(v)
		if err != nil {
			return nil, nil, "the answer cannot be written: " + err.Error()
		}
		key, _ := marshal(b.request)
		if seen[string(key)+string(raw)] {
			continue
		}
		seen[string(key)+string(raw)] = true
		a := answer{Status: status, Raw: string(raw)}
		if b.mode == all {
			a.Link = nextLink
		}
		out = append(out, kase{m.method + " " + b.name, m.method, b.request, a})
	}
	broken := answer{Status: status, Raw: `{"` + m.opID}
	out = append(out, kase{m.method + " unreadable", m.method, least, broken})
	return out, empty, ""
}

// reply finds the first 2xx answer of an operation and its JSON schema;
// the schema is nil when that answer has no body.
func reply(doc map[string]any, op map[string]any) (int, map[string]any, string) {
	answers := asMap(op["responses"])
	var codes []string
	for code := range answers {
		if strings.HasPrefix(code, "2") {
			codes = append(codes, code)
		}
	}
	if len(codes) == 0 {
		return 0, nil, "no 2xx answer"
	}
	sort.Strings(codes)
	status, err := strconv.Atoi(codes[0])
	if err != nil {
		return 0, nil, "the answer " + codes[0] + " is not a status"
	}
	a, _ := resolve(doc, answers[codes[0]])
	content := asMap(a["content"])
	if len(content) == 0 {
		return status, nil, ""
	}
	kinds := make([]string, 0, len(content))
	for kind := range content {
		kinds = append(kinds, kind)
	}
	// application/json first, as the mock says it answers.
	sort.Slice(kinds, func(i, j int) bool {
		return len(kinds[i]) < len(kinds[j]) || len(kinds[i]) == len(kinds[j]) && kinds[i] < kinds[j]
	})
	for _, kind := range kinds {
		if strings.Contains(kind, "json") {
			s, _ := resolve(doc, asMap(content[kind])["schema"])
			return status, s, ""
		}
	}
	return 0, nil, "the answer is not JSON, and the mock answers only JSON"
}

// marshal writes JSON as it is read, with <, > and & as they are.
func marshal(v any) ([]byte, error) {
	var b bytes.Buffer
	enc := json.NewEncoder(&b)
	enc.SetEscapeHTML(false)
	if err := enc.Encode(v); err != nil {
		return nil, err
	}
	return bytes.TrimSuffix(b.Bytes(), []byte("\n")), nil
}
