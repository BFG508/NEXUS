# Convert a NASA-style catalog to the table that the models and the dashboard use.
#
#   Rscript scripts/process_data.R [--input=FILE] [--output=FILE]
#
# If the catalog is empty or malformed, it fails and keeps the previous output.
source("src/catalog.R")

option <- function(name, default) {
  prefix <- paste0("--", name, "=")
  given <- grep(prefix, commandArgs(trailingOnly = TRUE), value = TRUE, fixed = TRUE)
  if (length(given)) substring(given[[1]], nchar(prefix) + 1) else default
}

downloaded <- "data/raw/nasa_exoplanets.csv"
input <- option("input", if (file.exists(downloaded)) downloaded else "data/raw/nasa_exoplanets_sample.csv")
output <- option("output", "data/processed/clean_exoplanets.csv")

message("GAIA ETL input: ", input)
clean_data <- clean_catalog(read_catalog(input))
dir.create(dirname(output), recursive = TRUE, showWarnings = FALSE)
write_csv(clean_data, output)
message("GAIA ETL complete: ", nrow(clean_data), " rows -> ", output)
