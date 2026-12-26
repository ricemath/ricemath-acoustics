root <- Sys.getenv("RICEMATH_ACOUSTICS_ROOT")

read_table <- function(path) {
  utils::read.delim(file.path(root, path), comment.char = "#", quote = "",
                    colClasses = "character", check.names = FALSE)
}

# The files with one case per cell: function, then cells variant|args|...|x.
read_cases <- function(path) {
  lines <- readLines(file.path(root, path))
  lines <- lines[!startsWith(lines, "#")][-1L]
  do.call(rbind, lapply(strsplit(lines, "\t", fixed = TRUE), function(f) {
    cells <- lapply(strsplit(f[-1L], "|", fixed = TRUE), `[`, 1:8)
    m <- do.call(rbind, cells)
    colnames(m) <- c("variant", "args", "error", "o", "o_dec", "scale", "k", "x")
    data.frame(`function` = f[1L], m, check.names = FALSE)
  }))
}

# The test signal of the decay and clarity rows: ma, mb, w, n.
decay_signal <- function(p, single) {
  i <- seq_len(p[4L]) - 1
  h <- sqrt(10^(-6 * i / p[1L]) + p[3L] * 10^(-6 * i / p[2L]))
  if (single) to_single(h) else h
}

to_single <- function(x) {
  readBin(writeBin(x, raw(), size = 4L), "double", n = length(x), size = 4L)
}

call_row <- function(name, variant, a, single) {
  f <- get(name, asNamespace("ricemathacoustics"))
  n <- length(a)
  run <- function(...) f(..., single = single)
  halves <- function(v) split(v, rep(1:2, each = length(v) / 2))
  h <- function() decay_signal(a[1:4], single)
  switch(name,
    db_sum = , db_mean = run(a),
    equivalent_level = , exceedance_level = run(a[-n], a[n]),
    exposure_level = run(head(a, n - 2), a[n - 1], a[n]),
    absorption_area = , mean_absorption_coefficient = {
      p <- halves(a)
      run(p[[1]], p[[2]])
    },
    millington_reverberation_time = {
      p <- halves(a[2:(n - 2)])
      run(a[1], p[[1]], p[[2]], a[n - 1], a[n])
    },
    rectangular_mode_frequency = run(a[1:3], a[4:6], a[7]),
    fitzroy_reverberation_time = run(a[1], a[2:4], a[5:7], a[8]),
    band_edges = run(a[1], a[2])[[variant]],
    frequency_weighting = run(variant, a[1]),
    schroeder_decay = run(h())[a[5] + 1],
    decay_time_between = run(h(), a[5], a[6], a[7]),
    clarity = , definition = run(h(), a[5], a[6]),
    centre_time = run(h(), a[5]),
    do.call(run, as.list(a)))
}

# Arguments that the humid-air error rows leave out.
defaults <- c(molar_mass_humid_air = "-0.01",
              heat_capacity_ratio_humid_air = "-0.01",
              speed_of_sound_humid_air = "200;-0.01",
              humid_air_density = "200;50000;-0.01")

# Names that docs/withdrawn.txt closes: their rows are not replayed.
withdrawn <- local({
  rows <- readLines(file.path(root, "docs/withdrawn.txt"))
  sub("\t.*$", "", rows[nzchar(rows)])
})

replay <- function(table, single) {
  eps <- if (single) 2^-23 else 2^-52
  bad <- character()
  for (i in seq_len(nrow(table))) {
    row <- table[i, ]
    name <- row[["function"]]
    if (name %in% withdrawn) next
    text <- row$args
    if (text == "-" && name %in% names(defaults)) text <- defaults[[name]]
    if (text == "-") text <- ""  # an empty list
    # The noise-dose tables have ";" between arguments and "," in a slice.
    groups <- lapply(strsplit(text, ";", fixed = TRUE)[[1L]], function(g) {
      x <- strsplit(g, ",", fixed = TRUE)[[1L]]
      v <- as.numeric(x[x != "_"])
      if (single) to_single(v) else v
    })
    y <- tryCatch(
      if (name %in% c("daily_exposure_level", "noise_dose")) {
        do.call(name, c(groups, single = single))
      } else {
        call_row(name, row$variant, as.double(unlist(groups)), single)
      },
      ricemath_acoustics_error = function(e) e)
    ok <- if (row$error == "-") {
      !inherits(y, "condition") &&
        (y == as.numeric(row$o) ||
           abs(y - as.numeric(row$o)) <=
             as.numeric(row$k) * eps * as.numeric(row$scale))
    } else {
      want <- strsplit(row$error, ":", fixed = TRUE)[[1L]]
      inherits(y, "condition") &&
        y$kind == if (want[1L] == "NoValue") "no_value" else "invalid_input"
    }
    if (!isTRUE(ok)) bad <- c(bad, paste(name, row$variant, row$args))
  }
  bad
}
