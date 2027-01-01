library(testthat)

source(file.path("src", "astrobiology_models.R"))
source(file.path("src", "drake_equation.R"))

test_dir("tests", stop_on_warning = TRUE)
