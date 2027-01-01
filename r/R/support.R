# Input checks and error conditions shared by all functions.

.rm_stop <- function(kind, parameter, reason) {
  text <- paste0(kind, if (nzchar(parameter)) paste0(" (", parameter, ")"),
                 if (nzchar(reason)) paste0(": ", reason))
  stop(structure(
    class = c("ricemath_acoustics_error", "error", "condition"),
    list(message = text, call = NULL, kind = kind, parameter = parameter,
         reason = reason)))
}

.rm_check <- function(result) {
  if (length(result) == 1L) return(result[[1L]])
  .rm_stop(result[[2L]], result[[3L]], result[[4L]])
}

.rm_vector <- function(x, name) {
  if (inherits(x, "uncertain") ||
      (is.list(x) && any(vapply(x, inherits, NA, what = "uncertain")))) {
    .rm_type_error(paste0("batch array '", name,
                          "' holds an uncertain element; pass plain numbers"), name)
  }
  if (!is.numeric(x)) .rm_stop("invalid_input", name, "must be numeric")
  as.double(x)
}

.rm_number <- function(x, name) {
  if (length(x) != 1L) .rm_stop("invalid_input", name, "must be one number")
  .rm_vector(x, name)
}

.rm_whole <- function(x, name, low, high) {
  x <- .rm_vector(x, name)
  if (anyNA(x) || any(x != trunc(x) | x < low | x > high)) {
    .rm_stop("invalid_input", name, "must be a whole number in range")
  }
  x
}

.rm_uints <- function(x, name) .rm_whole(x, name, 0, 4294967295)
.rm_uint <- function(x, name) .rm_uints(.rm_number(x, name), name)
.rm_int <- function(x, name) {
  .rm_whole(.rm_number(x, name), name, -2147483648, 2147483647)
}

# A matrix with `width` columns (one row per section), given to C row by row.
.rm_rows <- function(x, width, name) {
  if (!is.numeric(x) || !is.matrix(x) || ncol(x) != width) {
    .rm_stop("invalid_input", name,
             paste("must be a numeric matrix with", width, "columns"))
  }
  as.double(t(x))
}

.rm_code <- function(x, choices, name) {
  i <- if (is.character(x) && length(x) == 1L) match(x, choices) else NA
  if (is.na(i)) {
    .rm_stop("invalid_input", name,
             paste("must be one of", paste(choices, collapse = ", ")))
  }
  as.double(i - 1L)
}

version <- function() .Call(C_version)

# Keep size arguments exactly representable and safe for R's matrix dimensions.
.rm_size <- function(x, name) .rm_whole(.rm_number(x, name), name, 0, 2147483647)

.rm_count <- function(band_count, order) {
  order <- .rm_uint(order, "order")
  if (order < 1 || order > 4) .rm_stop("invalid_input", "order", "must be 1 to 4")
  .rm_whole(.rm_number(band_count, "band_count"), "band_count", 1,
            floor(2147483647 / (6 * order)))
}
