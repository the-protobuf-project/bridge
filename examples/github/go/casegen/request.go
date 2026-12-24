// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

package main

import (
	"regexp"
	"strings"

	"google.golang.org/genproto/googleapis/api/annotations"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
)

// A path value with a space, a plus, a slash, a percent sign and a letter
// outside ASCII; a query value with what a query must escape.
const (
	pathText  = "a b+c/d%\u00e9"
	queryText = "a b&c=d+e/f?g#\u00e9"
	timestamp = "2024-02-29T23:59:58.123456789Z"
)

var variable = regexp.MustCompile(`\{([^}=]+)`)

// request makes a method's gRPC request as protojson. Every path value is
// filled, each from its field's name so that two cannot be swapped unseen,
// and so is every required field. full fills the others too, where their
// type has a value that is sound, and names those it leaves empty. It says
// why when it can make no request.
func request(md protoreflect.MethodDescriptor, full bool) (map[string]any, []string, string) {
	rule, _ := proto.GetExtension(md.Options(), annotations.E_Http).(*annotations.HttpRule)
	if rule.GetGet() == "" {
		return nil, nil, "no GET in the HTTP rule"
	}
	inPath := map[string]bool{}
	for _, m := range variable.FindAllStringSubmatch(rule.GetGet(), -1) {
		inPath[m[1]] = true
	}
	out := map[string]any{}
	var empty []string
	fields := md.Input().Fields()
	for i := 0; i < fields.Len(); i++ {
		f := fields.Get(i)
		name := string(f.Name())
		if inPath[name] {
			v, ok := pathValue(f, full)
			if !ok {
				return nil, nil, "the path field " + name + " is a " + f.Kind().String()
			}
			out[name] = v
			continue
		}
		if !full && !isRequired(f) {
			continue
		}
		v, ok := queryValue(f)
		if !ok {
			if isRequired(f) {
				return nil, nil, "the required field " + name + " has no sound value"
			}
			empty = append(empty, name)
			continue
		}
		out[name] = v
	}
	return out, empty, ""
}

func pathValue(f protoreflect.FieldDescriptor, full bool) (any, bool) {
	switch f.Kind() {
	case protoreflect.StringKind:
		if full {
			return string(f.Name()) + " " + pathText, true
		}
		return strings.ReplaceAll(string(f.Name()), "_", "-"), true
	case protoreflect.Int32Kind, protoreflect.Int64Kind, protoreflect.Uint32Kind, protoreflect.Uint64Kind:
		return 40 + f.Index(), true
	case protoreflect.EnumKind:
		return scalar(f)
	}
	return nil, false
}

// queryValue is a value for a field outside the path: paging as a caller
// pages, else one value of its type, or two for a list.
func queryValue(f protoreflect.FieldDescriptor) (any, bool) {
	switch f.Name() {
	case "page_size":
		return 30, true
	case "page_token":
		return "3", true
	}
	if f.IsMap() {
		return nil, false
	}
	v, ok := scalar(f)
	if !ok || !f.IsList() {
		return v, ok
	}
	return []any{v, v}, true
}

func scalar(f protoreflect.FieldDescriptor) (any, bool) {
	switch f.Kind() {
	case protoreflect.StringKind:
		return queryText, true
	case protoreflect.BoolKind:
		return true, true
	case protoreflect.Int32Kind, protoreflect.Sint32Kind, protoreflect.Uint32Kind:
		return 7, true
	case protoreflect.Int64Kind, protoreflect.Sint64Kind, protoreflect.Uint64Kind:
		return string(large), true
	case protoreflect.FloatKind, protoreflect.DoubleKind:
		return number, true
	case protoreflect.EnumKind:
		values := f.Enum().Values()
		return string(values.Get(values.Len() - 1).Name()), values.Len() > 1
	case protoreflect.MessageKind:
		switch f.Message().FullName() {
		case "google.protobuf.Timestamp":
			return timestamp, true
		case "google.type.Date":
			return map[string]any{"year": 2024, "month": 2, "day": 29}, true
		}
	}
	return nil, false
}

func isRequired(f protoreflect.FieldDescriptor) bool {
	behaviors, _ := proto.GetExtension(f.Options(), annotations.E_FieldBehavior).([]annotations.FieldBehavior)
	for _, b := range behaviors {
		if b == annotations.FieldBehavior_REQUIRED {
			return true
		}
	}
	return false
}
