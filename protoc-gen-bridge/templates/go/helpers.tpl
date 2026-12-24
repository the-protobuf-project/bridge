
// Deref is what p points to, or the zero value when p is nil.
func Deref[T any](p *T) (v T) {
	if p != nil {
		v = *p
	}
	return v
}

// Either is the SDK's union T holding v, as the branch that from fills.
func Either[T, V any](v V, from func(*T, V) error) (T, error) {
	var t T
	if err := from(&t, v); err != nil {
		return t, status.Error(codes.Internal, "a value could not be written as the source API's union")
	}
	return t, nil
}

// Ptr is a pointer to v, for a field that tells unset from zero.
func Ptr[T any](v T) *T {
	return &v
}

// Word is a word of the source API as the SDK's type for it. The empty word
// is what a value with no word converts to.
func Word[T ~string](s string) (T, error) {
	if s == "" {
		return "", status.Error(codes.InvalidArgument, "an enum value has no word in the source API")
	}
	return T(s), nil
}

// Query writes the query as the Rust SDK does, so that both languages send
// the same request: as a form writes it ("+" for a space), with the
// parameters in the order of keys.
func Query(keys ...string) func(context.Context, *http.Request) error {
	return func(_ context.Context, r *http.Request) error {
		form := strings.NewReplacer("%20", "+", "%2A", "*", "~", "%7E").Replace(r.URL.RawQuery)
		parts := strings.Split(form, "&")
		rank := func(part string) int {
			key, _, _ := strings.Cut(part, "=")
			return slices.Index(keys, key)
		}
		sort.SliceStable(parts, func(i, j int) bool { return rank(parts[i]) < rank(parts[j]) })
		r.URL.RawQuery = strings.Join(parts, "&")
		return nil
	}
}

// Times writes the date-times of the query's keys as the Rust SDK does: a
// part of a second has 3, 6 or 9 digits, where Go's own form drops zeros.
func Times(keys ...string) func(context.Context, *http.Request) error {
	return func(_ context.Context, r *http.Request) error {
		q := r.URL.Query()
		for _, key := range keys {
			for i, v := range q[key] {
				t, err := time.Parse(time.RFC3339Nano, v)
				if err != nil {
					continue
				}
				layout := "2006-01-02T15:04:05.000000000Z07:00"
				switch ns := t.Nanosecond(); {
				case ns == 0:
					layout = time.RFC3339
				case ns%1e6 == 0:
					layout = "2006-01-02T15:04:05.000Z07:00"
				case ns%1e3 == 0:
					layout = "2006-01-02T15:04:05.000000Z07:00"
				}
				q[key][i] = t.Format(layout)
			}
		}
		r.URL.RawQuery = strings.ReplaceAll(q.Encode(), "+", "%20")
		return nil
	}
}

// Day is a date of the protos as the SDK's type for a date. A date with no
// year, month or day, or one that is not in the calendar, is refused.
func Day[T ~struct{ time.Time }](year, month, day int32) (T, error) {
	t := time.Date(int(year), time.Month(month), int(day), 0, 0, 0, 0, time.UTC)
	if year < 1 || year > 9999 || t.Month() != time.Month(month) || t.Day() != int(day) {
		return T{}, status.Errorf(codes.InvalidArgument, "%04d-%02d-%02d is not a date", year, month, day)
	}
	return T{t}, nil
}

// Page is the page's number in a page token, which is the number alone.
func Page[T ~int | ~int32 | ~int64](token string) (T, error) {
	n, err := strconv.ParseInt(token, 10, 64)
	if err != nil {
		return 0, status.Errorf(codes.InvalidArgument, "the page token %q is not one that this method gave", token)
	}
	return T(n), nil
}

// NextPage is the token of the next page: the value of param in the link that
// a Link header marks rel="next", or "" when there is none.
func NextPage(link, param string) string {
	for _, part := range strings.Split(link, ",") {
		target, rel, _ := strings.Cut(part, ";")
		if !strings.Contains(rel, `rel="next"`) {
			continue
		}
		_, query, _ := strings.Cut(strings.Trim(strings.TrimSpace(target), "<>"), "?")
		for _, kv := range strings.Split(query, "&") {
			if k, v, _ := strings.Cut(kv, "="); k == param {
				return v
			}
		}
	}
	return ""
}

// ID is the number at the end of a resource name: 10 of "pets/10".
func ID[T ~int | ~int32 | ~int64](prefix, name string) (T, error) {
	n, err := strconv.ParseInt(strings.TrimPrefix(name, prefix), 10, 64)
	if err != nil || !strings.HasPrefix(name, prefix) {
		return 0, status.Errorf(codes.InvalidArgument, "%q is not a name of the form %s{id}", name, prefix)
	}
	return T(n), nil
}

// CallError is the error of a call with no answer to use: one that did not
// arrive, or one that could not be read.
func CallError(op string, err error) error {
	var sent *url.Error
	switch {
	case errors.Is(err, context.DeadlineExceeded):
		return status.Error(codes.DeadlineExceeded, "the source API did not answer in time")
	case errors.Is(err, context.Canceled):
		return status.Error(codes.Canceled, "the call was cancelled")
	case errors.As(err, &sent):
		return status.Error(codes.Unavailable, "the source API could not be reached")
	}
	return status.Errorf(codes.Internal, "the source API's answer to %s could not be read", op)
}

// Null reports whether the source API answered null.
func Null(body []byte) bool {
	return strings.TrimSpace(string(body)) == "null"
}

// StatusError is the error for an HTTP status that is not the one the
// operation promises. It names the operation and the status and never the
// body, which may hold what should not reach a log. A 401 means the bridge's
// own credential was refused, which is not the caller's fault.
func StatusError(op string, code int, post bool) error {
	c := codes.Unknown
	switch {
	case code == http.StatusBadRequest || code == http.StatusUnprocessableEntity:
		c = codes.InvalidArgument
	case code == http.StatusUnauthorized:
		return status.Errorf(codes.Internal, "the source API refused the bridge's credential (%s answered 401)", op)
	case code == http.StatusForbidden:
		c = codes.PermissionDenied
	case code == http.StatusNotFound:
		c = codes.NotFound
	case code == http.StatusConflict && post:
		c = codes.AlreadyExists
	case code == http.StatusConflict:
		c = codes.Aborted
	case code == http.StatusTooManyRequests:
		c = codes.ResourceExhausted
	case code == http.StatusNotImplemented:
		c = codes.Unimplemented
	case code == http.StatusBadGateway || code == http.StatusServiceUnavailable:
		c = codes.Unavailable
	case code == http.StatusGatewayTimeout:
		c = codes.DeadlineExceeded
	case code >= 500 || code/100 == 2:
		c = codes.Internal
	}
	return status.Errorf(c, "the source API answered %d to %s", code, op)
}
