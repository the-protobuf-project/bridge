// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

package main

import "encoding/json"

// Values that show a difference between two readers: a part of a second
// and an offset, a number that is not exact in binary, an integer past 53
// bits, and a string that needs escaping in JSON and outside ASCII.
const (
	dateTime = "2024-02-29T23:59:58.123456789+05:30"
	text     = "q\"uote \\ back\nline\t<b>& \u00e9 \U0001F600 \u2028"
	mapKey   = "k e\"y"
)

var (
	number   = json.Number("0.008")
	large    = json.Number("9007199254740993")
	int32Max = json.Number("2147483647")
	small    = json.Number("42")
)

// formatted is a string of a format.
func formatted(format any) string {
	switch format {
	case "date-time":
		return dateTime
	case "date":
		return "2024-02-29"
	case "uri":
		return "https://example.com/a%20b?c=d&e=f"
	case "email":
		return "octo+cat@example.com"
	case "uuid":
		return "123e4567-e89b-12d3-a456-426614174000"
	}
	return text
}

func asMap(v any) map[string]any {
	m, _ := v.(map[string]any)
	return m
}

func asList(v any) []any {
	l, _ := v.([]any)
	return l
}
