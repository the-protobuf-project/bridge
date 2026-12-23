
// Deref is what p points to, or the zero value when p is nil.
func Deref[T any](p *T) (v T) {
	if p != nil {
		v = *p
	}
	return v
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

// Query writes the query as a form does ("+" for a space), which is what the
// Rust SDK sends, so that both languages send the same request.
func Query(_ context.Context, r *http.Request) error {
	r.URL.RawQuery = strings.NewReplacer("%20", "+", "%2A", "*", "~", "%7E").Replace(r.URL.RawQuery)
	return nil
}

// ID is the number at the end of a resource name: 10 of "pets/10".
func ID[T ~int | ~int32 | ~int64](prefix, name string) (T, error) {
	n, err := strconv.ParseInt(strings.TrimPrefix(name, prefix), 10, 64)
	if err != nil || !strings.HasPrefix(name, prefix) {
		return 0, status.Errorf(codes.InvalidArgument, "%q is not a name of the form %s{id}", name, prefix)
	}
	return T(n), nil
}

// CallError is the error of a call that got no answer.
func CallError(err error) error {
	switch {
	case errors.Is(err, context.DeadlineExceeded):
		return status.Error(codes.DeadlineExceeded, "the source API did not answer in time")
	case errors.Is(err, context.Canceled):
		return status.Error(codes.Canceled, "the call was cancelled")
	}
	return status.Error(codes.Unavailable, "the source API could not be reached")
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
