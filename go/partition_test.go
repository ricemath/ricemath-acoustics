package acoustics

func partitionFixture[T Float](name string) (func(string, []T) (T, error), bool) {
	call, ok := map[string]func(string, []T) (T, error){
		"mass_law_normal":    ternary(MassLawNormal[T]),
		"mass_law_diffuse":   quaternary(MassLawDiffuse[T]),
		"critical_frequency": quinary(CriticalFrequency[T]),
	}[name]
	return call, ok
}
