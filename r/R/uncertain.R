# Uncertain scalar inputs (S3 objects of class "uncertain").
#
# The plain path runs first: this code is entered only when an argument has a class. The
# nominal values and standard deviations go to the C `_propagate` function. The result is
# built with the caller's own operators: value + sum(gradient[i] * (x[i] - nominal(x[i]))).
# The package imports no uncertainty package.

.rm_is_number <- function(x) is.numeric(x) && length(x) == 1L && !is.object(x)

.rm_is_uncertain <- function(x) inherits(x, "uncertain")

# The accessor of the caller: a function of that name visible from the caller, else a field.
.rm_accessor <- function(x, name, env) {
  f <- get0(name, envir = env, mode = "function", inherits = TRUE)
  if (is.function(f)) f(x) else if (is.list(x)) x[[name]] else NULL
}

# Apply an operator so that S3 methods visible from the caller are found.
.rm_op <- function(op, a, b, env) do.call(op, list(a, b), envir = env)

.rm_type_error <- function(message, parameter) {
  stop(structure(class = c("ricemath_type_error", "ricemath_acoustics_error", "error",
                           "condition"),
                 list(message = message, call = NULL, kind = "type_error",
                      parameter = parameter, reason = message)))
}

.rm_parts <- function(fn, names, xs, env) {
  values <- numeric(length(xs))
  sds <- numeric(length(xs))
  for (i in seq_along(xs)) {
    x <- xs[[i]]
    if (.rm_is_uncertain(x)) {
      nominal <- .rm_accessor(x, "nominal", env)
      sd <- .rm_accessor(x, "std_dev", env)
      if (!.rm_is_number(nominal)) {
        .rm_stop("invalid_input", names[[i]], "the nominal value must be one number")
      }
      if (!.rm_is_number(sd)) {
        .rm_stop("bad_std_dev", names[[i]], "std_dev must be one number")
      }
      values[[i]] <- as.double(nominal)
      sds[[i]] <- as.double(sd)
    } else if (is.numeric(x) && length(x) == 1L) {
      values[[i]] <- as.double(unclass(x))
    } else if (is.numeric(x)) {
      .rm_type_error(paste0(fn, ": argument '", names[[i]], "' must be one number"),
                     names[[i]])
    } else {
      .rm_type_error(paste0(fn, ": argument '", names[[i]],
                            "' must be a number or an uncertain object"), names[[i]])
    }
  }
  list(values = values, sds = sds)
}

# Row-major correlation from the covariance function of the caller, or empty (identity).
.rm_correlation <- function(xs, sds, env) {
  n <- length(xs)
  cov_fn <- get0("covariance", envir = env, mode = "function", inherits = TRUE)
  m <- diag(1, n)
  linked <- FALSE
  for (i in seq_len(n - 1L)) {
    for (j in (i + 1L):n) {
      if (!(.rm_is_uncertain(xs[[i]]) && .rm_is_uncertain(xs[[j]]))) next
      if (sds[[i]] <= 0 || sds[[j]] <= 0) next
      r <- 0
      if (identical(xs[[i]], xs[[j]])) {
        r <- 1
      } else if (is.function(cov_fn)) {
        v <- cov_fn(xs[[i]], xs[[j]])
        if (.rm_is_number(v)) r <- as.double(v) / (sds[[i]] * sds[[j]])
      }
      if (r != 0) {
        linked <- TRUE
        m[i, j] <- r
        m[j, i] <- r
      }
    }
  }
  if (linked) as.double(t(m)) else numeric(0)
}

.rm_near_limit <- function(fn, input) {
  warning(structure(
    class = c("ricemath_near_limit", "ricemath_acoustics_warning", "warning", "condition"),
    list(message = paste0(fn, ": input ", input, " is near a limit of its range"),
         call = NULL, input = input)))
}

.rm_uncertain <- function(fn, pre, names, xs, single, f64, f32, env) {
  p <- .rm_parts(fn, names, xs, env)
  corr <- if (length(xs) > 1L) .rm_correlation(xs, p$sds, env) else numeric(0)
  f <- if (isTRUE(single)) f32 else f64
  out <- .rm_check(do.call(.Call, c(list(f), unname(pre), list(p$values, p$sds, corr))))
  note <- as.integer(out[[3L]])
  kind <- bitwAnd(note, 255L)
  if (kind == 2L) {
    .rm_stop("all_unavailable", "", paste0(fn, ": the output is unavailable"))
  }
  if (kind == 1L) {
    position <- bitwShiftR(note, 8L) # one-based C position
    all_names <- c(names(pre), names)
    at <- if (position >= 1L && position <= length(all_names)) all_names[[position]]
          else "an input"
    .rm_near_limit(fn, at)
  }
  grad <- out[-(1:3)]
  total <- NULL
  for (i in seq_along(xs)) {
    if (!.rm_is_uncertain(xs[[i]])) next
    delta <- .rm_op("-", xs[[i]], .rm_accessor(xs[[i]], "nominal", env), env)
    term <- .rm_op("*", grad[[i]], delta, env)
    total <- if (is.null(total)) term else .rm_op("+", total, term, env)
  }
  .rm_op("+", out[[1L]], total, env)
}
