test_that("Earth-equilibrium proxy gives ESI 1 for Earth-normalized inputs", {
  d <- data.frame(
    planet_radius_earth = 1,
    planet_mass_earth = 1,
    equilibrium_temp_k = 255
  )
  expect_equal(calculate_esi(d)$esi_global, 1)
})

test_that("ESI reproduces the published value for Mars", {
  # Schulze-Makuch et al. (2011) give 0.70 with a surface of 227 K against 288 K.
  # The ratio is the only thing that matters, so scale it to the 255 K reference.
  mars <- data.frame(
    planet_radius_earth = 0.532,
    planet_mass_earth = 0.107,
    equilibrium_temp_k = 227 * 255 / 288
  )
  expect_equal(calculate_esi(mars)$esi_global, 0.70, tolerance = 0.01)
})

test_that("thermal classes use a surface estimate and keep unknowns", {
  source(file.path("..", "src", "biology_models.R"), local = TRUE)
  limits <- file.path("..", "data", "raw", "extremophile_limits.csv")
  planets <- data.frame(equilibrium_temp_k = c(255, 227, NA, 500))
  result <- evaluate_extremophile_viability(planets, limits)
  expect_equal(result$surface_temp_proxy_k, c(288, 260, NA, 533))
  expect_equal(
    result$dominant_biosphere_class,
    c("Mesophile (Earth-like)", "Psychrophile", "Unknown", "Sterile/Inhospitable")
  )
  expect_equal(result$is_thermally_viable, c(TRUE, TRUE, NA, FALSE))
  bare <- evaluate_extremophile_viability(planets, limits, greenhouse_offset_k = 0)
  expect_equal(bare$dominant_biosphere_class[1], "Tardigrade (Cryptobiosis)")
  expect_error(evaluate_extremophile_viability(planets, limits, greenhouse_offset_k = NA))
})

test_that("Drake equation multiplies factors", {
  expect_equal(calculate_drake_equation(100, 1, 1, 1, 1, 1, 1), 100)
  # 1e11 stars * 0.2 * 0.1 * 0.01 * 0.01 * 1e-8. It was rounded to zero.
  expect_equal(calculate_drake_equation(), 0.002)
})

test_that("missing ESI does not invent a strong biosignature or crash", {
  source(file.path("..", "src", "chemistry_models.R"), local = TRUE)
  gases <- simulate_atmosphere("Mesophile (Earth-like)", NA_real_)
  expect_false("O2" %in% gases)
  expect_true("Ar" %in% gases)
})

test_that("repository biological dictionaries work with their padded headers", {
  source(file.path("..", "src", "biology_models.R"), local = TRUE)
  source(file.path("..", "src", "chemistry_models.R"), local = TRUE)
  planet <- data.frame(equilibrium_temp_k = 255, esi_global = 1)
  viable <- evaluate_extremophile_viability(
    planet, file.path("..", "data", "raw", "extremophile_limits.csv")
  )
  expect_true(viable$is_thermally_viable)
  analyzed <- evaluate_biosignatures(
    viable, file.path("..", "data", "raw", "biosignature_pairs.csv")
  )
  expect_true(analyzed$has_biosignature)
  expect_equal(analyzed$biosignature_confidence, 0.95)
})
