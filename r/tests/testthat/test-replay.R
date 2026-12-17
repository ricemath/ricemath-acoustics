for (single in c(FALSE, TRUE)) {
  suffix <- if (single) "_f32" else ""
  for (file in c("tests/fixtures/values", "tests/data/humid_air",
                 "tests/data/noise_dose")) {
    path <- paste0(file, suffix, ".tsv")
    test_that(paste("results agree with", path), {
      expect_identical(replay(read_table(path), single), character())
    })
  }
  for (file in c("room_field", "room_inverse", "room_modes")) {
    path <- paste0("tests/data/", file, suffix, ".tsv")
    test_that(paste("results agree with", path), {
      expect_identical(replay(read_cases(path), single), character())
    })
  }
}
