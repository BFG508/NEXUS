@testset "External configuration" begin
    config() = Dict{String,Any}(
        "simulation" => Dict{String,Any}("population_size" => 8, "generations" => 3, "seed" => 5),
        "initial_doctrine_fractions" => Dict{String,Any}(
            "Egoist" => 0.0, "Altruist" => 1.0, "Utilitarian" => 0.0, "StrictReciprocal" => 0.0,
        ),
        "genome_centers" => Dict{String,Any}(
            "Altruist" => Dict{String,Any}(
                "base_cooperation" => 0.8, "reciprocity" => 0.3, "other_regard" => 0.6, "forgiveness" => 0.4,
            ),
        ),
        "provenance" => Dict{String,Any}("mapping_policy" => "test"),
    )

    run = configured_run(config())
    @test run.generations == 3
    @test run.parameters.seed == 5
    @test all(a -> a.genome == EthicalGenome(0.8, 0.3, 0.6, 0.4), allagents(build_model(run.parameters)))
    @test EDEN.replace_parameters(run.parameters; seed = 9).initial_genomes == run.parameters.initial_genomes

    plain = delete!(config(), "genome_centers")
    @test configured_run(plain).parameters.initial_genomes == map(EDEN.default_genome, instances(EDEN.Doctrine))

    # A center outside the doctrine region used to have no effect at all.
    outside = config()
    outside["genome_centers"]["Altruist"]["base_cooperation"] = 0.2
    @test_throws ArgumentError configured_run(outside)
    incomplete = config()
    delete!(incomplete["genome_centers"]["Altruist"], "forgiveness")
    @test_throws ArgumentError configured_run(incomplete)
    misspelled = config()
    misspelled["simulation"]["sead"] = 1
    @test_throws ArgumentError configured_run(misspelled)
end

@testset "Every parameter can be configured" begin
    fractions = Dict{String,Any}(string(d) => 1.0 for d in instances(EDEN.Doctrine))
    config(simulation; extra...) = Dict{String,Any}(
        "simulation" => Dict{String,Any}(simulation), "initial_doctrine_fractions" => fractions,
        (string(k) => v for (k, v) in extra)...,
    )
    # An empty section gives the documented defaults, whatever they are.
    defaults = configured_run(config(Dict())).parameters
    for name in fieldnames(SimulationParameters)
        name == :initial_doctrine_fractions && continue
        @test getfield(defaults, name) == getfield(SimulationParameters(), name)
    end

    changed = Dict{String,Any}(
        "population_size" => 60, "initial_energy" => 90, "selection_intensity" => 0.5, "mutation_rate" => 0.01,
        "doctrine_mutation_rate" => 0.02, "mutation_sigma" => 0.05, "interactions_per_agent" => 4,
        "payoff_to_energy" => 0.2, "metabolic_cost" => 0.3, "spatial" => true, "grid_size" => [12, 9],
        "neighborhood_radius" => 2, "move_agents" => false, "memory_capacity" => 8,
        "update_mode" => "synchronous", "evolution_mode" => "hybrid", "death_energy" => 1.0,
        "reproduction_energy" => 120.0, "reproduction_cost" => 40.0, "reproduction_probability" => 0.2,
        "carrying_capacity" => 80, "seed" => 7,
    )
    @test issetequal(keys(changed), setdiff(EDEN.CONFIG_SIMULATION_KEYS, ["generations"]))
    payoffs = Dict{String,Any}("temptation" => 6, "reward" => 4.0, "punishment" => 2.0, "sucker" => 1.0)
    run = configured_run(config(merge(changed, Dict("generations" => 5)); game = payoffs))
    for name in fieldnames(SimulationParameters)
        name in EDEN.CONFIG_SEPARATE && continue
        @test getfield(run.parameters, name) != getfield(SimulationParameters(), name)
    end
    @test run.parameters.grid_size == (12, 9)
    @test run.parameters.update_mode == SynchronousUpdate
    @test run.parameters.evolution_mode == HybridEvolution
    @test run.parameters.game == PrisonersDilemma(6, 4, 2, 1)

    metrics, _ = run_simulation(run.parameters; generations = run.generations)
    direct, _ = run_simulation(EDEN.replace_parameters(run.parameters); generations = 5)
    @test metrics == direct

    for (key, value) in (
        "seed" => 1.5, "seed" => true, "spatial" => 1, "grid_size" => [3], "grid_size" => "3x3",
        "update_mode" => "cultural", "evolution_mode" => "random", "mutation_rate" => "low",
        "mutation_rate" => NaN, "generations" => -1, "generations" => 2.5, "carrying_capacity" => 10,
    )
        @test_throws ArgumentError configured_run(config(Dict(key => value)))
    end
    @test_throws ArgumentError configured_run(config(Dict(); game = Dict("reward" => 9.0)))
    @test_throws ArgumentError configured_run(config(Dict(); game = Dict("prize" => 1.0)))
end

@testset "Project version" begin
    @test string(pkgversion(EDEN)) == strip(read(joinpath(@__DIR__, "..", "VERSION"), String))
end
