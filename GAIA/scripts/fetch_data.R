# Download a compact, reproducible column subset from the NASA Exoplanet Archive.
#
#   Rscript scripts/fetch_data.R [--url=URL] [--output=FILE]
source("src/catalog.R")

option <- function(name, default) {
  prefix <- paste0("--", name, "=")
  given <- grep(prefix, commandArgs(trailingOnly = TRUE), value = TRUE, fixed = TRUE)
  if (length(given)) substring(given[[1]], nchar(prefix) + 1) else default
}

query <- paste0(
  "select+pl_name,hostname,discoverymethod,disc_year,pl_orbper,pl_rade,pl_bmasse,",
  "pl_eqt,st_teff,sy_dist+from+pscomppars"
)
url <- option(
  "url",
  paste0("https://exoplanetarchive.ipac.caltech.edu/TAP/sync?query=", query, "&format=csv")
)
dest <- option("output", "data/raw/nasa_exoplanets.csv")
dir.create(dirname(dest), recursive = TRUE, showWarnings = FALSE)
# Check the answer before it replaces the previous file: a server error is also a
# successful download.
partial <- tempfile(fileext = ".csv")
download.file(url, partial, mode = "wb", quiet = TRUE)
planets <- clean_catalog(read_catalog(partial))
if (!file.copy(partial, dest, overwrite = TRUE)) stop("cannot write ", dest)
message("Downloaded ", nrow(planets), " usable planets to ", dest)
