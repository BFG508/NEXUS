#!/usr/bin/env Rscript
# Export GAIA calculate_esi() output as nexus.habitability.v1.
#
# Pass the nexus.stellar_system.v1 file that produced the planets to keep its
# system_id. Without it the identifier is the star, or "catalog" for several stars.

args <- commandArgs(trailingOnly = TRUE)
if (length(args) < 2) stop("Usage: gaia_export_habitability.R <clean_exoplanets.csv> <output.json> [stellar_system.json]")

script_args <- commandArgs(trailingOnly = FALSE)
file_arg <- grep("^--file=", script_args, value = TRUE)
script_path <- normalizePath(sub("^--file=", "", file_arg[[1]]), mustWork = TRUE)
nexus_root <- normalizePath(file.path(dirname(script_path), "..", ".."), mustWork = TRUE)

suppressPackageStartupMessages({
  library(readr)
  library(jsonlite)
})
source(file.path(nexus_root, "GAIA", "src", "astrobiology_models.R"))

input <- read_csv(args[[1]], show_col_types = FALSE)
scored <- calculate_esi(input)
targets <- lapply(seq_len(nrow(scored)), function(i) {
  list(
    planet_id = as.character(scored$planet_name[[i]]),
    esi_proxy = as.numeric(scored$esi_global[[i]]),
    equilibrium_temp_k = as.numeric(scored$equilibrium_temp_k[[i]]),
    radius_earth = as.numeric(scored$planet_radius_earth[[i]])
  )
})
stars <- unique(scored$star_name)
system_id <- if (length(args) > 2) {
  read_json(args[[3]])$payload$system_id
} else if (length(stars) == 1 && !is.na(stars)) {
  as.character(stars)
} else {
  "catalog"
}
value <- list(
  schema = "nexus.habitability.v1",
  producer = list(project = "GAIA", version = trimws(readLines(file.path(nexus_root, "GAIA", "VERSION"), n = 1, warn = FALSE))),
  payload = list(
    system_id = system_id,
    targets = targets,
    interpretation = "GAIA Earth-similarity proxy using equilibrium-temperature-consistent reference values."
  )
)
write_json(value, args[[2]], pretty = TRUE, auto_unbox = TRUE, na = "null")
cat(normalizePath(args[[2]], mustWork = FALSE), "\n")
