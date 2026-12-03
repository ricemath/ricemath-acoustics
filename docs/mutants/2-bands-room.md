34 mutants not caught before this row, 27 targeted by new tests (not re-run with the tool, which was not available), 7 listed as equivalent.

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| src/bands.rs band_index, `fraction % 2 == 1` | `%` to `+` | The estimate then misses the real index by at most one, and the single correction against the adjacent lower edges returns the same index. |
| src/bands.rs band_index, `fraction % 2 == 1` | `%` to `/` | Same: a wrong half-step in the estimate is corrected by the adjacent lower edge check. |
| src/bands.rs band_index, `fraction % 2 == 1` | `==` to `!=` | Same: the estimate is off by less than one band and the correction fixes it. |
| src/levels.rs log_sum, `t > T::ZERO` | `>` to `>=` | A zero duration adds a term of exp10(-infinity), which is 0; an all-zero input gives NoValue in both forms. |
| src/room.rs rectangular_mode_frequency, `order > 0` | `>` to `>=` | For order 0 the product is 0, and the logarithm path gives exp(-infinity), which is also 0. |
| src/room.rs fitzroy_reverberation_time, `a + b` in the area total | `+` to `-` | The fold from zero gives exactly minus the total, and the two minus signs in the result cancel with the same bits. |
| src/room.rs fitzroy_reverberation_time, `alpha < T::ONE` | `<` to `<=` | For coefficient 1 the term is area/total divided by infinity, which is 0, so adding it changes nothing. |
