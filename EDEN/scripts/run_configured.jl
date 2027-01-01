#!/usr/bin/env julia
using Pkg
Pkg.activate(joinpath(@__DIR__, ".."))
using EDEN
using CSV
using TOML

length(ARGS) >= 1 || error("Usage: julia --project=. scripts/run_configured.jl CONFIG.toml [OUTPUT.csv]")
config_path = abspath(ARGS[1])
output_path = length(ARGS) >= 2 ? abspath(ARGS[2]) : joinpath(dirname(config_path), "eden_metrics.csv")
params, generations = configured_run(TOML.parsefile(config_path))
metrics, _ = run_simulation(params; generations = generations)
mkpath(dirname(output_path))
CSV.write(output_path, metrics)
println(output_path)
