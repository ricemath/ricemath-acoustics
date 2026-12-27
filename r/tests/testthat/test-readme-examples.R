# The R page: its R examples run in order in one new environment.
# Installation commands (sh blocks) and blocks with no assignment (call forms only) are left out.
test_that("the examples of r/README.md run in order in one new environment", {
  page <- test_path("..", "..", "README.md")
  expect_true(file.exists(page), info = "r/README.md is missing")
  skip_if_not(file.exists(page))
  lines <- readLines(page, warn = FALSE)
  open <- which(lines == "```r")
  close <- vapply(open, function(i) {
    j <- which(lines[seq_along(lines) > i] == "```")[1L]
    if (is.na(j)) length(lines) + 1L else i + j
  }, 0L)
  blocks <- Map(function(i, j) lines[seq.int(i + 1L, length.out = j - i - 1L)], open, close)
  is_example <- vapply(blocks, function(b) {
    any(grepl("<-", b, fixed = TRUE)) && !any(grepl("install|remotes::|devtools::", b))
  }, logical(1))
  examples <- blocks[is_example]
  expect_gt(length(examples), 0L)
  env <- new.env(parent = globalenv())
  for (k in seq_along(examples)) {
    code <- paste(examples[[k]], collapse = "\n")
    res <- tryCatch({
      for (expr in parse(text = code, keep.source = FALSE)) eval(expr, env)
      NULL
    }, error = function(e) conditionMessage(e))
    expect_null(res, info = paste("example", k, "of r/README.md stopped:", res))
  }
})
