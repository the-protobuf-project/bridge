// Date is a date of the source API's answer as a date of the protos. A year
// the protos cannot hold sets *lost, as a number that does not fit does.
func Date[T ~struct{ time.Time }](d T, lost *bool) *{{ date }} {
	t := struct{ time.Time }(d).Time
	*lost = *lost || t.Year() < 1 || t.Year() > 9999
	return &{{ date }}{Year: int32(t.Year()), Month: int32(t.Month()), Day: int32(t.Day())}
}
