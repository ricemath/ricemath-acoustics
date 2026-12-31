test_that("recording and loudness functions are exported", {
  required <- c("highest_band_index", "calibration_factor", "band_bank_design",
                "band_bank_accumulate", "band_bank_levels", "recording_band_levels",
                "weighted_energy_accumulate", "recording_total_level", "recording_level_series",
                "channel_weights", "k_weighting_design", "segment_length", "segment_powers",
                "loudness_from_power", "loudness_from_power_u", "windowed_loudness",
                "momentary_loudness_series", "short_term_loudness_series", "integrated_loudness",
                "programme_loudness", "level_sum_and_distance")
  expect_true(all(required %in% getNamespaceExports("ricemathacoustics")))
})

recording_row <- function(name, a, single) {
  switch(name,
    highest_band_index = highest_band_index(a[1], a[2], single),
    calibration_factor = calibration_factor(a[-1], a[1], single),
    band_bank_design = band_bank_design(a[1], a[2], a[3], a[4], 1, single)[a[5] + 1, a[6] + 1],
    band_bank_accumulate = {
      sos <- band_bank_design(a[1], a[2], a[3], a[4], 1, single)
      band_bank_accumulate(a[3], sos, matrix(0, nrow(sos), 2), a[-(1:6)],
                           a[5], 0, single)$energy[1]
    },
    recording_band_levels = recording_band_levels(a[1], a[2], a[3], a[-(1:6)],
                                                   a[4], a[5], a[6], 1, single)[1],
    band_bank_levels = band_bank_levels(a[1], a[2], a[3], single)[1],
    weighted_energy_accumulate = weighted_energy_accumulate(matrix(0, 0, 6), matrix(0, 0, 2),
                                                             a[-1], a[1], 0, single)$energy,
    recording_total_level = recording_total_level("Z", a[-(1:3)], a[1], a[2], a[3], single),
    recording_level_series = tail(recording_level_series("Z", a[-(1:4)], a[1], a[2], a[4],
                                                         a[3], single), 1))
}

# Recreate the oracle's planar synthetic signal, without reference output values.
loudness_signal <- function(fields) {
  numbers <- function(s) as.numeric(strsplit(s, ":", fixed = TRUE)[[1]])
  fs <- as.numeric(fields[1])
  amps <- numbers(fields[4])
  gains <- numbers(fields[5])
  seg <- floor(fs / 10 + 0.5)
  i <- seq_len(seg * length(gains)) - 1
  x <- unlist(lapply(seq_along(amps) - 1, function(c) {
    amps[c + 1] * gains[i %/% seg + 1] *
      sin(2 * pi * (as.numeric(fields[3]) + 137 * c) * i / fs)
  }), use.names = FALSE)
  list(samples = x, frames = length(i), channels = length(amps), sample_rate = fs)
}

loudness_row <- function(name, fields, single) {
  if (name %in% c("segment_powers", "programme_loudness")) {
    x <- loudness_signal(fields)
    layout <- as.numeric(fields[2])
    if (name == "programme_loudness") {
      return(programme_loudness(layout, x$samples, x$frames, x$sample_rate, single))
    }
    return(segment_powers(x$samples, x$frames, x$channels, channel_weights(layout, single),
                          x$sample_rate, matrix(0, x$channels, 4), single)$out[
                            as.numeric(fields[6]) + 1])
  }
  a <- as.numeric(fields)
  switch(name,
    channel_weights = channel_weights(a[1], single)[a[2] + 1],
    k_weighting_design = k_weighting_design(a[1], single)[a[2] + 1, a[3] + 1],
    segment_length = segment_length(a[1], single),
    loudness_from_power = loudness_from_power(a[1], single),
    loudness_from_power_u = loudness_from_power_u(a[1], a[2], single),
    windowed_loudness = windowed_loudness(a[-(1:2)], a[1], single)[a[2] + 1],
    momentary_loudness_series = momentary_loudness_series(a[-1], single)[a[1] + 1],
    short_term_loudness_series = short_term_loudness_series(a[-1], single)[a[1] + 1],
    integrated_loudness = integrated_loudness(a, single))
}

for (single in c(FALSE, TRUE)) {
  test_that(paste("recording and loudness replay the oracle; single =", single), {
    seen <- character()
    for (module in c("recording", "loudness")) {
      rows <- read_table(paste0("tests/data/", module, ".tsv"))
      for (i in seq_len(nrow(rows))) {
        row <- rows[i, ]
        name <- row[["function"]]
        if (name == "calibration_level_u") next # Not part of these bindings.
        fields <- strsplit(row$args, ";", fixed = TRUE)[[1]]
        y <- if (module == "recording") recording_row(name, as.numeric(fields), single)
             else loudness_row(name, fields, single)
        o <- as.numeric(row$o)
        # The f64 data bounds are in the files. f32 is checked to its filter precision.
        bound <- if (single) 3e-3 else 1e-9
        expect_true(isTRUE(abs(y - o) <= bound * max(1, abs(o))),
                    info = paste(name, row$args, "got", y, "want", o))
        if (!single && row$x != "-") {
          expect_true(abs(y - as.numeric(row$x)) <= 1e-6 * max(1, abs(o)))
        }
        seen <- union(seen, name)
      }
    }
    expect_length(seen, 20L)
    rows <- read_table("tests/data/whole_task.tsv")
    for (i in seq_len(nrow(rows))) {
      row <- rows[i, ]
      levels <- as.numeric(strsplit(row$levels, ";", fixed = TRUE)[[1]])
      y <- level_sum_and_distance(levels, as.numeric(row$reference_distance),
                                  as.numeric(row$distance), single)
      o <- as.numeric(row[names(y)])
      bound <- if (single) 1e-5 else 1e-9
      expect_true(all(abs(y - o) <= bound * pmax(1, abs(o))))
    }
  })
}

for (single in c(FALSE, TRUE)) {
  test_that(paste("streamed state and energy survive block boundaries; single =", single), {
    fs <- 8000
    samples <- sin(2 * pi * 300 * (0:1599) / fs)
    sos <- band_bank_design(1, -1, 2, fs, 2, single)
    state <- matrix(0, nrow(sos), 2)
    energy <- c(0, 0)
    whole <- band_bank_accumulate(2, sos, state, samples, 1, energy, single)
    first <- band_bank_accumulate(2, sos, state, samples[1:731], 1, energy, single)
    parts <- band_bank_accumulate(2, sos, first$state, samples[-(1:731)], 1,
                                  first$energy, single)
    expect_identical(parts, whole)
    expect_identical(state, matrix(0, nrow(sos), 2))
    expect_identical(energy, c(0, 0))
    expect_identical(band_bank_levels(whole$energy, length(samples), 1, single),
                     recording_band_levels(1, -1, 2, samples, fs, 1, 1, 2, single))
    weights <- weighting_filter("A", fs, single)
    st <- matrix(0, nrow(weights), 2)
    whole <- weighted_energy_accumulate(weights, st, samples, 1, 0, single)
    first <- weighted_energy_accumulate(weights, st, samples[1:731], 1, 0, single)
    parts <- weighted_energy_accumulate(weights, first$state, samples[-(1:731)], 1,
                                        first$energy, single)
    expect_identical(parts, whole)
    st <- matrix(0, 1, 4)
    whole <- segment_powers(samples, 1600, 1, 1, fs, st, single)
    first <- segment_powers(samples[1:800], 800, 1, 1, fs, st, single)
    second <- segment_powers(samples[801:1600], 800, 1, 1, fs, first$state, single)
    expect_identical(c(first$out, second$out), whole$out)
    expect_identical(second$state, whole$state)
    expect_identical(st, matrix(0, 1, 4))
    expect_length(windowed_loudness(rep(1, 7), 4, single), 4L)
    expect_length(momentary_loudness_series(rep(1, 7), single), 4L)
    expect_length(short_term_loudness_series(rep(1, 32), single), 3L)
  })

  test_that(paste("recording and loudness reject invalid inputs; single =", single), {
    bad <- list(
      quote(highest_band_index(0, 48000, single)),
      quote(calibration_factor(numeric(), 1, single)),
      quote(calibration_factor(c(0, 0), 1, single)),
      quote(band_bank_design(1, 0, 0, 48000, 1, single)),
      quote(band_bank_design(1, 0, 2, 48000, NA_real_, single)),
      quote(band_bank_design(1, 0, 2, 48000, 0, single)),
      quote(band_bank_accumulate(2, matrix(0, 2, 6), matrix(0, 1, 2), 1, 1, 0, single)),
      quote(band_bank_levels(1, -1, 1, single)),
      quote(band_bank_levels(1, 0.5, 1, single)),
      quote(band_bank_levels(1, Inf, 1, single)),
      quote(recording_band_levels(1, 0, 2, numeric(), 48000, 1, 1, 1, single)),
      quote(weighted_energy_accumulate(matrix(0, 0, 6), matrix(0, 0, 2), 1, 1,
                                       numeric(), single)),
      quote(recording_total_level("Q", 1, 48000, 1, 1, single)),
      quote(recording_level_series("Z", 1, 48000, 1, 1, 0, single)),
      quote(channel_weights(3, single)),
      quote(k_weighting_design(0, single)),
      quote(segment_length(4, single)),
      quote(segment_powers(1, 1, 1, 1, 48000, matrix(0, 1, 4), single)),
      quote(segment_powers(1:10, 10, 2, c(1, 1), 10, matrix(0, 2, 4), single)),
      quote(segment_powers(1, 1, 1, 1, 48000, matrix(0, 1, 2), single)),
      quote(loudness_from_power(0, single)),
      quote(loudness_from_power_u(1, -1, single)),
      quote(windowed_loudness(c(1, 1), 0, single)),
      quote(momentary_loudness_series(c(1, NA_real_, 1, 1), single)),
      quote(short_term_loudness_series(rep(-1, 30), single)),
      quote(integrated_loudness(rep(0, 10), single)),
      quote(programme_loudness(1, 1:10, 10, 48000, single)),
      quote(level_sum_and_distance(numeric(), 1, 2, single)))
    for (call in bad) expect_error(eval(call), class = "ricemath_acoustics_error")
  })
}
