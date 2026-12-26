test_that("rejected input raises an error that names the parameter", {
  e <- tryCatch(speed_of_sound_air(-5), ricemath_acoustics_error = identity)
  expect_identical(e$kind, "invalid_input")
  expect_identical(e$parameter, "temperature")
  for (bad in list(quote(speed_of_sound_air("warm")),
                   quote(speed_of_sound_air(c(1, 2))),
                   quote(exact_centre_frequency(1.5, 0)),
                   quote(exact_centre_frequency(1, NA_real_)),
                   quote(frequency_weighting("B", 1000)),
                   quote(sos_response_db(1:6, 1000, 48000)),
                   quote(db_sum(numeric(0))),
                   quote(band_filter(3, 0, 4294967295, 48000)),
                   quote(sos_filter(matrix(0, 1, 6), matrix(0, 2, 2), 1)))) {
    expect_error(eval(bad), class = "ricemath_acoustics_error")
  }
})

test_that("every function survives empty and missing input", {
  exports <- setdiff(getNamespaceExports("ricemathacoustics"), "version")
  for (name in exports) {
    f <- get(name, asNamespace("ricemathacoustics"))
    count <- length(formals(f)) - 1L
    for (value in list(NA_real_, numeric(0), -1)) {
      for (single in c(FALSE, TRUE)) {
        result <- tryCatch(
          do.call(f, c(rep(list(value), count), single = single)),
          ricemath_acoustics_error = identity)
        expect_true(!is.null(result), label = name)
      }
    }
  }
  expect_match(version(), "^[0-9]+[.][0-9]+")
})

test_that("decay_time stays withdrawn and raises a no_value error", {
  e <- tryCatch(decay_time(exp(-(0:999) / 100), 1000, "T20"), ricemath_acoustics_error = identity)
  expect_identical(e$kind, "no_value")
})
