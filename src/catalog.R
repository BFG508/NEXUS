# src/catalog.R

suppressPackageStartupMessages(library(dplyr))
library(readr)

CATALOG_TEXT <- c("pl_name", "hostname", "discoverymethod")
CATALOG_NUMBERS <- c("disc_year", "pl_orbper", "pl_rade", "pl_bmasse", "pl_eqt", "st_teff", "sy_dist")
# Without these columns no planet can be scored, so the file is not a catalog.
CATALOG_REQUIRED <- c("pl_name", "pl_rade", "pl_eqt")

#' Read a table with the column names of the NASA Exoplanet Archive
#'
#' @param path CSV file. Lines that start with # are comments.
#' @return A dataframe with every catalog column. Absent optional columns are NA.
read_catalog <- function(path) {
  if (!file.exists(path)) stop("the catalog does not exist: ", path, call. = FALSE)
  # Everything is read as text first, so a bad number is an error and not NA.
  raw <- suppressWarnings(
    read_csv(path, comment = "#", col_types = cols(.default = col_character()), show_col_types = FALSE)
  )
  damaged <- problems(raw)
  if (nrow(damaged)) {
    stop("row ", damaged$row[[1]], " of ", path, " has a wrong number of columns", call. = FALSE)
  }
  missing <- setdiff(CATALOG_REQUIRED, names(raw))
  if (length(missing)) {
    stop("the catalog has no column ", paste(missing, collapse = ", "), ": ", path, call. = FALSE)
  }
  for (column in setdiff(c(CATALOG_TEXT, CATALOG_NUMBERS), names(raw))) {
    raw[[column]] <- rep(NA_character_, nrow(raw))
  }
  for (column in CATALOG_NUMBERS) {
    numbers <- suppressWarnings(as.numeric(raw[[column]]))
    wrong <- which(!is.na(raw[[column]]) & !is.finite(numbers))
    if (length(wrong)) {
      stop("column ", column, ", row ", wrong[[1]], ": \"", raw[[column]][[wrong[[1]]]],
           "\" is not a number", call. = FALSE)
    }
    raw[[column]] <- numbers
  }
  raw
}

#' Convert a catalog to the fields that the models use
#'
#' Planets without a radius or an equilibrium temperature are left out, because
#' they cannot be scored. Other missing values stay missing.
#'
#' @param raw Dataframe from read_catalog()
#' @return One row per planet, ordered by distance and name
clean_catalog <- function(raw) {
  repeated <- unique(raw$pl_name[duplicated(raw$pl_name)])
  if (length(repeated)) stop("the catalog repeats the planet ", repeated[[1]], call. = FALSE)

  clean <- raw %>%
    transmute(
      planet_name = pl_name,
      star_name = hostname,
      discovery_method = discoverymethod,
      discovery_year = disc_year,
      orbital_period_days = pl_orbper,
      planet_radius_earth = pl_rade,
      # A mass of zero or less is a placeholder, not a measurement.
      planet_mass_earth = if_else(pl_bmasse > 0, pl_bmasse, NA_real_),
      equilibrium_temp_k = pl_eqt,
      stellar_temp_k = st_teff,
      distance_parsecs = sy_dist
    ) %>%
    filter(!is.na(planet_name), planet_radius_earth > 0, equilibrium_temp_k > 0) %>%
    mutate(distance_light_years = round(distance_parsecs * 3.26156, 2)) %>%
    arrange(distance_light_years, planet_name)
  if (!nrow(clean)) {
    stop("no planet of the catalog has a name, a radius and an equilibrium temperature", call. = FALSE)
  }
  clean
}
