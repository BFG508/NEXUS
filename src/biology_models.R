# src/biology_models.R

suppressPackageStartupMessages(library(dplyr))
library(readr)

#' Calculate extremophile survival potential based on thermal limits
#'
#' @param planet_data Processed exoplanet dataset
#' @param limits_path Path to the extremophile limits database
#' @param greenhouse_offset_k Kelvin added to the equilibrium temperature to
#'   estimate the surface temperature. The organism limits are surface
#'   temperatures. The default is the value for Earth (288 K - 255 K). It is an
#'   assumption for every other planet, because the catalog has no atmospheres.
#' @return Dataframe appended with biological viability classifications
evaluate_extremophile_viability <- function(planet_data, limits_path = "data/raw/extremophile_limits.csv",
                                            greenhouse_offset_k = 33) {

  stopifnot(
    is.numeric(greenhouse_offset_k), length(greenhouse_offset_k) == 1,
    is.finite(greenhouse_offset_k), greenhouse_offset_k >= 0
  )

  # Load the biological limits database
  bio_limits <- read_csv(limits_path, show_col_types = FALSE)
  names(bio_limits) <- trimws(names(bio_limits))

  # Determine absolute temperature boundaries for known terrestrial biology
  abs_min_temp <- min(bio_limits$min_temp_k)
  abs_max_temp <- max(bio_limits$max_temp_k)

  evaluated_planets <- planet_data %>%
    mutate(
      surface_temp_proxy_k = equilibrium_temp_k + greenhouse_offset_k,

      # Boolean flag indicating if the planet falls within ANY known biological limit
      is_thermally_viable = surface_temp_proxy_k >= abs_min_temp &
        surface_temp_proxy_k <= abs_max_temp,

      # Categorize the theoretical dominant biosphere based on temperature ranges
      dominant_biosphere_class = case_when(
        is.na(surface_temp_proxy_k) ~ "Unknown",
        surface_temp_proxy_k >= 353 & surface_temp_proxy_k <= 395 ~ "Hyperthermophile",
        surface_temp_proxy_k >= 318 & surface_temp_proxy_k < 353 ~ "Thermophile",
        surface_temp_proxy_k >= 277 & surface_temp_proxy_k < 318 ~ "Mesophile (Earth-like)",
        surface_temp_proxy_k >= 258 & surface_temp_proxy_k < 277 ~ "Psychrophile",
        # Tardigrades act as the ultimate fallback for extreme cold or heat via cryptobiosis
        (surface_temp_proxy_k >= 1 & surface_temp_proxy_k < 258) |
          (surface_temp_proxy_k > 395 & surface_temp_proxy_k <= 423) ~ "Tardigrade (Cryptobiosis)",
        TRUE ~ "Sterile/Inhospitable"
      )
    )

  return(evaluated_planets)
}
