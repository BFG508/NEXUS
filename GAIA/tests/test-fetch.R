fetch <- function(source, output) {
  result <- withr::with_dir("..", system2(
    file.path(R.home("bin"), "Rscript"),
    c("scripts/fetch_data.R", paste0("--url=file://", source), paste0("--output=", output)),
    stdout = TRUE, stderr = TRUE
  ) |> suppressWarnings())
  status <- attr(result, "status")
  list(status = if (is.null(status)) 0L else status, text = paste(result, collapse = "\n"))
}

test_that("the download replaces the previous file only with a usable catalog", {
  folder <- withr::local_tempdir()
  output <- file.path(folder, "new", "planets.csv")
  sample <- normalizePath("../data/raw/nasa_exoplanets_sample.csv")

  good <- fetch(sample, output)
  expect_equal(good$status, 0L, info = good$text)
  expect_match(good$text, "usable planets")
  expect_identical(readLines(output), readLines(sample))

  # A server can answer with an error page and status 200.
  page <- file.path(folder, "page.html")
  writeLines(c("<html>", "Service unavailable"), page)
  bad <- fetch(page, output)
  expect_gt(bad$status, 0L)
  expect_match(bad$text, "no column pl_name")
  expect_identical(readLines(output), readLines(sample))

  expect_gt(fetch(file.path(folder, "missing.csv"), output)$status, 0L)
  expect_identical(readLines(output), readLines(sample))
})
