// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

package main

import (
	"sort"
	"strings"
)

// mode says which properties an answer holds.
type mode int

const (
	all      mode = iota // every property, with a value
	required             // only the required ones
	nulls                // every property, null where the schema allows
	least                // only the required ones, null where allowed
)

// Past maxDepth, and inside a schema that holds itself, an answer has only
// what is required, so that it stays small and still fits its schema. Past
// lastDepth it stops.
const (
	maxDepth  = 6
	lastDepth = 40
)

// gen makes a value for a schema of the document. Only a full answer has
// large integers, so that the other cases show what one would hide.
type gen struct {
	doc   map[string]any
	mode  mode
	stack []string
}

// resolve follows a $ref of the document.
func resolve(doc map[string]any, v any) (map[string]any, string) {
	s, _ := v.(map[string]any)
	ref, _ := s["$ref"].(string)
	if ref == "" {
		return s, ""
	}
	var at any = doc
	for _, part := range strings.Split(strings.TrimPrefix(ref, "#/"), "/") {
		m, _ := at.(map[string]any)
		at = m[part]
	}
	got, _ := at.(map[string]any)
	return got, ref
}

// value makes a value for s; false when it leaves it out, past lastDepth.
func (g *gen) value(v any, depth int) (any, bool) {
	s, ref := resolve(g.doc, v)
	if s == nil || depth > lastDepth {
		return nil, false
	}
	if g.mode != least && (depth > maxDepth || g.inside(ref)) {
		was := g.mode
		g.mode = least
		defer func() { g.mode = was }()
	}
	if ref != "" {
		g.stack = append(g.stack, ref)
		defer func() { g.stack = g.stack[:len(g.stack)-1] }()
	}
	if parts := asList(s["allOf"]); len(parts) == 1 && s["properties"] == nil {
		if g.null(s) {
			return nil, true
		}
		return g.value(parts[0], depth)
	}
	if _, ok := s["allOf"]; ok {
		s = g.merge(s)
	}
	for _, key := range []string{"oneOf", "anyOf"} {
		if parts, ok := s[key].([]any); ok && len(parts) > 0 {
			return g.value(parts[0], depth)
		}
	}
	if g.null(s) {
		return nil, true
	}
	if e, ok := s["enum"].([]any); ok {
		for i := len(e) - 1; i >= 0; i-- {
			if e[i] != nil {
				return e[i], true
			}
		}
	}
	switch s["type"] {
	case "object":
		return g.object(s, depth), true
	case "array":
		item, ok := g.value(s["items"], depth+1)
		if !ok {
			return []any{}, true
		}
		return []any{item}, true
	case "integer":
		switch {
		case g.mode != all:
			return small, true
		case s["format"] == "int32":
			return int32Max, true
		}
		return large, true
	case "number":
		return number, true
	case "boolean":
		return true, true
	case "string":
		return formatted(s["format"]), true
	}
	if _, ok := s["properties"]; ok {
		return g.object(s, depth), true
	}
	return text, true
}

// inside says whether the value being made is already inside ref.
func (g *gen) inside(ref string) bool {
	for _, r := range g.stack {
		if ref != "" && r == ref {
			return true
		}
	}
	return false
}

func (g *gen) object(s map[string]any, depth int) map[string]any {
	out := map[string]any{}
	props := asMap(s["properties"])
	need := map[string]bool{}
	for _, r := range asList(s["required"]) {
		if name, ok := r.(string); ok {
			need[name] = true
		}
	}
	names := make([]string, 0, len(props))
	for name := range props {
		names = append(names, name)
	}
	sort.Strings(names)
	for _, name := range names {
		if (g.mode == required || g.mode == least) && !need[name] {
			continue
		}
		if v, ok := g.value(props[name], depth+1); ok {
			out[name] = v
		}
	}
	// A property that is required and not described can hold anything.
	for name := range need {
		if _, ok := props[name]; !ok {
			out[name] = text
		}
	}
	if extra, ok := s["additionalProperties"].(map[string]any); ok && len(props) == 0 {
		if v, ok := g.value(extra, depth+1); ok {
			out[mapKey] = v
		}
	}
	return out
}

// merge joins an allOf, and what the schema beside it says, into one
// object schema.
func (g *gen) merge(s map[string]any) map[string]any {
	props := map[string]any{}
	var need []any
	out := map[string]any{"type": "object", "properties": props}
	add := func(part map[string]any) {
		for k, v := range asMap(part["properties"]) {
			props[k] = v
		}
		need = append(need, asList(part["required"])...)
		if part["nullable"] == true {
			out["nullable"] = true
		}
	}
	add(s)
	for _, p := range asList(s["allOf"]) {
		part, _ := resolve(g.doc, p)
		if _, ok := part["allOf"]; ok {
			part = g.merge(part)
		}
		add(part)
	}
	out["required"] = need
	return out
}

// null says whether the value of s is a null in this mode.
func (g *gen) null(s map[string]any) bool {
	return (g.mode == nulls || g.mode == least) && s["nullable"] == true
}
