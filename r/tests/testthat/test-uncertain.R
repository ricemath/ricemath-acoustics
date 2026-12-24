# Offline S3 test double: an uncertain number is a nominal value and a named vector of
# contributions (in standard deviation units) of independent base variables.
nominal <- function(x) x$nominal
std_dev <- function(x) if (is.null(x$sd)) sqrt(sum(x$terms^2)) else x$sd
covariance <- function(x, y) {
  ids <- intersect(names(x$terms), names(y$terms))
  sum(x$terms[ids] * y$terms[ids])
}
make <- function(nominal, terms) {
  structure(list(nominal = nominal, terms = terms), class = "uncertain")
}
unc <- function(nominal, sd, id = paste0("v", sample.int(1e9, 1L))) {
  make(nominal, structure(sd, names = id))
}
.combine <- function(a, b, f) {
  ids <- union(names(a), names(b))
  r <- vapply(ids, function(i) {
    f(if (i %in% names(a)) a[[i]] else 0, if (i %in% names(b)) b[[i]] else 0)
  }, 0)
  structure(r, names = ids)
}
Ops.uncertain <- function(e1, e2) {
  u1 <- inherits(e1, "uncertain")
  u2 <- inherits(e2, "uncertain")
  a <- if (u1) e1$nominal else e1
  b <- if (u2) e2$nominal else e2
  t1 <- if (u1) e1$terms else structure(numeric(0), names = character(0))
  t2 <- if (u2) e2$terms else structure(numeric(0), names = character(0))
  switch(.Generic,
    "+" = make(a + b, .combine(t1, t2, `+`)),
    "-" = make(a - b, .combine(t1, t2, `-`)),
    "*" = if (u1 && !u2) make(a * b, t1 * b)
          else if (u2 && !u1) make(a * b, t2 * a)
          else stop("product of two uncertain numbers is not needed here"),
    stop("operator not supported"))
}

# The package calls the operators from its own namespace, so register the test double globally.
registerS3method("Ops", "uncertain", Ops.uncertain, envir = baseenv())

reference <- function() {
  lines <- readLines(file.path(root, "tests/data/uncertain_reference.tsv"))
  lines <- lines[!startsWith(lines, "#")]
  lapply(strsplit(lines, "\t", fixed = TRUE), function(f) {
    list(name = f[1L], x = as.numeric(strsplit(f[2L], ",")[[1L]]),
         g = as.numeric(strsplit(f[3L], ",")[[1L]]))
  })
}

# near_limit warnings are allowed where the reference points lie near a seam
quiet <- function(expr) {
  withCallingHandlers(expr, ricemath_near_limit = function(w) invokeRestart("muffleWarning"))
}

test_that("plain calls keep their type and value", {
  expect_type(speed_of_sound_air(293.15), "double")
  expect_identical(speed_of_sound_air(293.15), speed_of_sound_air(293.15, single = FALSE))
})

test_that("mixed inputs agree with the reference derivatives", {
  for (case in reference()) {
    f <- get(case$name)
    sds <- 1e-6 * pmax(abs(case$x), 1)
    plain <- do.call(f, as.list(case$x))
    for (mix in c("all", "first")) {
      args <- lapply(seq_along(case$x), function(i) {
        if (mix == "all" || i == 1L) unc(case$x[[i]], sds[[i]]) else case$x[[i]]
      })
      use <- if (mix == "all") seq_along(case$x) else 1L
      r <- quiet(do.call(f, args))
      expect_s3_class(r, "uncertain")
      expect_identical(nominal(r), plain, info = case$name)
      expect_equal(std_dev(r), sqrt(sum((case$g[use] * sds[use])^2)), tolerance = 1e-6,
                   info = case$name)
    }
  }
})

test_that("an exact input gives a zero standard deviation", {
  r <- speed_of_sound_air(unc(293.15, 0))
  expect_identical(std_dev(r), 0)
  expect_identical(nominal(r), speed_of_sound_air(293.15))
})

test_that("correlations reach C", {
  x <- unc(343, 1, "a")
  y <- make(1000, c(a = 2))
  g <- c(0.001, -0.000343)
  r <- wavelength(x, y)
  expect_equal(std_dev(r), abs(g[1] * 1 + g[2] * 2), tolerance = 1e-9)
  t <- unc(293.15, 0.5, "t")
  expect_identical(std_dev(speed_of_sound_air(t) - speed_of_sound_air(t)), 0)
})

test_that("invalid input is rejected with a clear message", {
  for (bad in c(Inf, NaN)) { # the test double squares terms, so a negative is not possible
    e <- tryCatch(speed_of_sound_air(unc(293.15, bad)), error = identity)
    expect_s3_class(e, "ricemath_acoustics_error")
    expect_match(conditionMessage(e), "std_dev")
  }
  expect_error(speed_of_sound_air(unc(-5, 0.1)), class = "ricemath_acoustics_error")
  for (batch in list(unc(80, 1), list(unc(80, 1), 70))) {
    e <- tryCatch(db_sum(batch), error = identity)
    expect_s3_class(e, "ricemath_type_error")
  }
})

test_that("a two-standard-deviation interval outside the range warns", {
  w <- tryCatch(speed_of_sound_humid_air(293.15, unc(0.01, 0.01)),
                ricemath_near_limit = identity)
  expect_s3_class(w, "ricemath_near_limit")
  expect_identical(w$input, "vapour_fraction")
  r <- suppressWarnings(speed_of_sound_humid_air(293.15, unc(0.01, 0.01)))
  expect_gt(std_dev(r), 0)
})

test_that("an unavailable output is a binding error", {
  e <- tryCatch(eyring_reverberation_time(200, 190, unc(1, 0.01), 343, 0.001),
                error = identity)
  expect_s3_class(e, "ricemath_acoustics_error")
  expect_identical(e$kind, "all_unavailable")
})
