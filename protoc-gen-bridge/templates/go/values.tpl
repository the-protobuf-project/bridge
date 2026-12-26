// Integer is any whole number type.
type Integer interface {
	~int | ~int8 | ~int16 | ~int32 | ~int64 | ~uint | ~uint8 | ~uint16 | ~uint32 | ~uint64
}

// fit is n as the type T, and whether T holds it.
func fit[T, N Integer](n N) (T, bool) {
	t := T(n)
	return t, N(t) == n && (t < 0) == (n < 0)
}

// Fit is a number of the source API's answer as the type of its field of
// the reply. A number the field cannot hold sets *lost, and the method then
// answers that it could not read the answer.
func Fit[T, N Integer](n N, lost *bool) T {
	t, fits := fit[T](n)
	*lost = *lost || !fits
	return t
}

// Narrow is a number of the request as the SDK's type for it. A number the
// SDK cannot hold is refused.
func Narrow[T, N Integer](n N) (T, error) {
	t, fits := fit[T](n)
	if !fits {
		return 0, status.Error(codes.InvalidArgument, "a number is out of the range that the source API takes")
	}
	return t, nil
}

// Either is the SDK's union T holding v, as the branch that from fills.
func Either[T, V any](v V, from func(*T, V) error) (T, error) {
	var t T
	if err := from(&t, v); err != nil {
		return t, status.Error(codes.Internal, "a value could not be written as the source API's union")
	}
	return t, nil
}

// Word is a word of the source API as the SDK's type for it. The empty word
// is what a value with no word converts to.
func Word[T ~string](s string) (T, error) {
	if s == "" {
		return "", status.Error(codes.InvalidArgument, "an enum value has no word in the source API")
	}
	return T(s), nil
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
func Page[T Integer](token string) (T, error) {
	n, err := strconv.ParseInt(token, 10, 64)
	if page, fits := fit[T](n); err == nil && fits {
		return page, nil
	}
	return 0, status.Errorf(codes.InvalidArgument, "the page token %q is not one that this method gave", token)
}

// ID is the number at the end of a resource name: 10 of "pets/10".
func ID[T Integer](prefix, name string) (T, error) {
	n, err := strconv.ParseInt(strings.TrimPrefix(name, prefix), 10, 64)
	if id, fits := fit[T](n); err == nil && fits && strings.HasPrefix(name, prefix) {
		return id, nil
	}
	return 0, status.Errorf(codes.InvalidArgument, "%q is not a name of the form %s{id}", name, prefix)
}

// UUID is text of the request as the SDK's type for a UUID, which reads it.
// Only the form of 36 characters is taken, the one every SDK reads alike.
func UUID[T any, P interface {
	*T
	encoding.TextUnmarshaler
}](s string) (T, error) {
	var t T
	if len(s) != 36 || P(&t).UnmarshalText([]byte(s)) != nil {
		return t, status.Error(codes.InvalidArgument, "a value is not a UUID")
	}
	return t, nil
}

// address reports whether s is an email address in its plain form: a name,
// "@" and a host, each made of parts between single dots. It is the form
// that every SDK reads alike and sends as it is.
func address(s string) bool {
	const signs = "!#$%&'*+-/=?^_`{|}~"
	other := func(r rune) bool {
		letter := r >= 'a' && r <= 'z' || r >= 'A' && r <= 'Z' || r >= '0' && r <= '9'
		return !letter && r < 0x80 && !strings.ContainsRune(signs, r)
	}
	name, host, found := strings.Cut(s, "@")
	for _, part := range strings.Split(name+"."+host, ".") {
		found = found && part != "" && !strings.ContainsFunc(part, other)
	}
	return found && utf8.ValidString(s)
}

// Email is text of the request as the SDK's type for an email address. Text
// that is not an address in its plain form is refused.
func Email[T ~string](s string) (T, error) {
	if !address(s) {
		return "", status.Error(codes.InvalidArgument, "a value is not an email address")
	}
	return T(s), nil
}

// Mail is an email address of the source API's answer. One that is not in
// its plain form sets *lost, as a number that does not fit does.
func Mail[T ~string](s T, lost *bool) string {
	*lost = *lost || !address(string(s))
	return string(s)
}
