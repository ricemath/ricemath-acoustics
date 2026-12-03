Mutants not caught before this row: 8; killed by this row: 8; listed as equivalent: 0.

No mutant of this row is equivalent. The tests that kill them:

| Location | Mutation | Test |
|---|---|---|
| src/clarity.rs `energies` scaling | `/` to `*` | `clarity_scaling_survives_extreme_amplitudes` |
| src/clarity.rs `energies` early test | `<` to `<=` | `clarity_split_exactly_at_limit_is_late` |
| src/clarity.rs `clarity` zero-energy check | `\|\|` to `&&` | `clarity_zero_energy_side_gives_the_split_error` |
| src/db.rs `db_difference` order check | `\|\|` to `&&` | `db_difference_equal_or_lower_total_gives_the_order_error` |
| src/decay.rs `schroeder_decay` scaling | `/` to `*` | `schroeder_decay_survives_extreme_amplitudes` |
| src/decay.rs `stops_above_end` | `>` to `>=` | `decay::tests::centred_slope_is_exact_and_end_level_is_reached` |
| src/decay.rs `reverberation_time` cross sum | `-` to `+` | `decay::tests::centred_slope_is_exact_and_end_level_is_reached` |
| src/partition.rs `mass_law_diffuse` limit | `<` to `<=` | `mass_law_diffuse_at_the_smallest_normal_square_is_computed` |

cargo-mutants was not available for this row, so the kills of the `/`, `<`, `-` and
`<` rows were checked by making each change by hand and running the tests. The two `||` rows and the `>=` row
were checked by reading the code only.
