# app/global.R
# This script runs once when the application starts

# Load required core libraries
suppressPackageStartupMessages({
  library(shiny)
  library(dplyr)
  library(ggplot2)
  library(DT)
  library(plotly)
})

# The logo of the project, at brand/logo.svg
addResourcePath("brand", "../brand")

# Source core logic and models from src/
source("../src/astrobiology_models.R")
source("../src/biology_models.R")
source("../src/chemistry_models.R")
source("../src/drake_equation.R")

# Load the pre-processed telemetry dataset into global memory
raw_telemetry <- read.csv(
  "../data/processed/clean_exoplanets.csv",
  stringsAsFactors = FALSE
)

# Execute the master pipeline to generate the full simulation dataset
gaia_dataset <- raw_telemetry %>%
  calculate_esi() %>%
  evaluate_extremophile_viability(
    limits_path = "../data/raw/extremophile_limits.csv"
  ) %>%
  evaluate_biosignatures(
    dict_path = "../data/raw/biosignature_pairs.csv"
  )

message("GAIA dashboard: ", nrow(gaia_dataset), " planets loaded")
