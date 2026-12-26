test_that("filters and time weighting agree with C", {
  program <- tempfile()
  status <- system2("cc", shQuote(c(
    "-std=c99", paste0("-I", file.path(root, "capi/include")),
    test_path("reference.c"),
    file.path(root, "target/release/libricemath_acoustics_capi.a"),
    "-lpthread", "-ldl", "-lm", "-o", program)))
  expect_identical(status, 0L)
  lines <- strsplit(system2(program, stdout = TRUE), " ")
  want <- setNames(lapply(lines, function(l) as.numeric(l[-1L])),
                   vapply(lines, `[`, "", 1L))
  p <- c(0, 1, 0.5, -1, -0.5, 0.25, 0.75, -0.25)
  by_row <- function(m) as.double(t(m))
  for (single in c(FALSE, TRUE)) {
    s <- if (single) "_f32" else ""
    check <- function(name, got) expect_identical(got, want[[paste0(name, s)]])
    sos <- matrix(c(0.5, 0.5, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0), 2, byrow = TRUE)
    check("sos_response_db", sos_response_db(sos, 1000, 48000, single = single))
    res <- sos_filter(sos, matrix(0, nrow(sos), 2), p, single = single)
    check("sos_filter_out", res$out)
    check("sos_filter_state", by_row(res$state))
    check("exponential_mean_squares",
          exponential_mean_squares(p, 8000, 0.125, single = single))
    check("max_time_weighted_level",
          max_time_weighted_level(p, 8000, 0.125, 2e-5, single = single))
    check("peak_level", peak_level(p, 2e-5, single = single))
  }
})
