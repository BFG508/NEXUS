root <- normalizePath("..")
for (name in c("catalog", "astrobiology_models", "biology_models", "chemistry_models")) {
  source(file.path(root, "src", paste0(name, ".R")), local = TRUE)
}

catalog <- function(...) {
  path <- withr::local_tempfile(fileext = ".csv", .local_envir = parent.frame())
  writeLines(c(...), path)
  path
}
header <- "pl_name,hostname,pl_rade,pl_bmasse,pl_eqt,sy_dist"

test_that("missing values stay missing and unusable planets are left out", {
  path <- catalog(
    "# a comment", header,
    "far,S,1.5,,300,20", "near,S,1,1,255,1", "nowhere,S,2,0,400,",
    "no radius,S,,1,255,1", "no temperature,S,1,1,,1", "negative,S,-1,1,255,1"
  )
  clean <- clean_catalog(read_catalog(path))
  expect_equal(clean$planet_name, c("near", "far", "nowhere"))
  expect_equal(clean$planet_mass_earth, c(1, NA, NA))
  expect_equal(clean$distance_light_years, c(3.26, 65.23, NA))
  expect_true(all(is.na(clean$stellar_temp_k)))

  scored <- calculate_esi(clean)
  expect_equal(scored$planet_name[[1]], "near")
  expect_equal(sum(is.na(scored$esi_global)), 2)
})

test_that("malformed catalogs are errors that name the problem", {
  expect_error(read_catalog("missing.csv"), "does not exist")
  expect_error(read_catalog(catalog("")), "no column")
  expect_error(read_catalog(catalog("<html>", "Service unavailable")), "no column pl_name")
  expect_error(read_catalog(catalog("pl_name,pl_rade", "a,1")), "no column pl_eqt")
  expect_error(read_catalog(catalog(header, "a,S,big,1,255,1")), "pl_rade, row 1")
  expect_error(read_catalog(catalog(header, "a,S,1,1,Inf,1")), "pl_eqt, row 1")
  expect_error(read_catalog(catalog(header, "a,S,1,1,255,1", "b,S,1")), "number of columns")
  expect_error(clean_catalog(read_catalog(catalog(header))), "no planet")
  expect_error(clean_catalog(read_catalog(catalog(header, "a,S,,1,255,1"))), "no planet")
  expect_error(
    clean_catalog(read_catalog(catalog(header, "a,S,1,1,255,1", "a,S,2,1,255,1"))), "repeats the planet a"
  )
})

test_that("the models accept a table without planets", {
  empty <- clean_catalog(read_catalog(catalog(header, "a,S,1,1,255,1")))[0, ]
  result <- empty %>%
    calculate_esi() %>%
    evaluate_extremophile_viability(file.path(root, "data", "raw", "extremophile_limits.csv")) %>%
    evaluate_biosignatures(file.path(root, "data", "raw", "biosignature_pairs.csv"))
  expect_equal(nrow(result), 0)
  expect_true(all(c("esi_global", "has_biosignature", "biosignature_type") %in% names(result)))
})

test_that("a failed conversion keeps the previous output", {
  output <- catalog("previous")
  run <- function(input) {
    withr::with_dir(root, system2(
      file.path(R.home("bin"), "Rscript"),
      c("scripts/process_data.R", paste0("--input=", input), paste0("--output=", output)),
      stdout = FALSE, stderr = FALSE
    ))
  }
  expect_gt(run(catalog(header)), 0)
  expect_equal(readLines(output), "previous")
  expect_equal(run(catalog(header, "a,S,1,1,255,1")), 0)
  expect_match(readLines(output)[[2]], "^a,S")
})

test_that("the tracked table comes from the tracked sample", {
  sample <- clean_catalog(read_catalog(file.path(root, "data", "raw", "nasa_exoplanets_sample.csv")))
  tracked <- read_csv(file.path(root, "data", "processed", "clean_exoplanets.csv"), show_col_types = FALSE)
  expect_setequal(tracked$planet_name, sample$planet_name)
})
