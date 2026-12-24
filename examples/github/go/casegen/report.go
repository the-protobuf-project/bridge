// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

package main

import (
	"log"
	"os"
	"sort"
	"strings"
)

// row is a method of a bridge report that reads only and is generated.
type row struct {
	method string // /package.Service/Method
	opID   string
}

// bothReports reads the Go and the Rust report and returns the methods that
// read only and are generated in both, and those generated in one only.
func bothReports(goPath, rustPath string) ([]row, []string) {
	inGo, inRust := readReport(goPath), readReport(rustPath)
	var both []row
	var outside []string
	for m, op := range inGo {
		if _, ok := inRust[m]; ok {
			both = append(both, row{m, op})
		} else {
			outside = append(outside, m+": generated in Go only")
		}
	}
	for m := range inRust {
		if _, ok := inGo[m]; !ok {
			outside = append(outside, m+": generated in Rust only")
		}
	}
	sort.Slice(both, func(i, j int) bool { return both[i].method < both[j].method })
	return both, outside
}

// readReport reads the tables of a bridge.report.md: under each service's
// heading, one row for each method, with the columns Method, Calls, Reads
// only, Generated and Switched on. It keeps the rows that read only, are
// generated and are switched on, with the operationId of Calls.
func readReport(path string) map[string]string {
	data, err := os.ReadFile(path)
	if err != nil {
		log.Fatal(err)
	}
	out := map[string]string{}
	service := ""
	for _, line := range strings.Split(string(data), "\n") {
		if name, ok := strings.CutPrefix(line, "## "); ok {
			service = strings.TrimSpace(name)
			continue
		}
		cells := strings.Split(line, " | ")
		if service == "" || len(cells) < 5 || !strings.HasPrefix(line, "| ") {
			continue
		}
		name := strings.TrimPrefix(cells[0], "| ")
		opID, _, _ := strings.Cut(cells[1], ": ")
		on := strings.TrimSuffix(cells[4], " |")
		if cells[2] == "yes" && cells[3] == "yes" && on == "yes" {
			out["/"+service+"/"+name] = opID
		}
	}
	return out
}
