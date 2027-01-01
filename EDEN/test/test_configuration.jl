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

@testset "Project version" begin
    @test string(pkgversion(EDEN)) == strip(read(joinpath(@__DIR__, "..", "VERSION"), String))
end
