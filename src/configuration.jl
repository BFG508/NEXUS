const CONFIG_SIMULATION_KEYS = (
    "population_size",
    "generations",
    "selection_intensity",
    "mutation_rate",
    "doctrine_mutation_rate",
    "interactions_per_agent",
    "memory_capacity",
    "seed",
)
const CONFIG_SECTIONS = ("simulation", "initial_doctrine_fractions", "genome_centers", "provenance")

function _check_keys(section::String, given, allowed)
    unknown = sort!(setdiff(collect(keys(given)), allowed))
    isempty(unknown) || throw(ArgumentError("$(section): unknown keys $(join(unknown, ", "))."))
    return nothing
end

"""
    configured_run(config) -> (parameters, generations)

Translate a parsed TOML configuration into simulation parameters. Every key must
be known, so a misspelled or unsupported setting stops the run. `provenance` is
free text and is not read. `genome_centers` is optional per doctrine; a doctrine
without an entry starts from `default_genome`.
"""
function configured_run(config::AbstractDict)
    _check_keys("configuration", config, CONFIG_SECTIONS)
    sim = get(config, "simulation", Dict{String,Any}())
    fractions = get(config, "initial_doctrine_fractions", Dict{String,Any}())
    centers = get(config, "genome_centers", Dict{String,Any}())
    names = map(string, instances(Doctrine))
    genes = map(string, fieldnames(EthicalGenome))

    _check_keys("simulation", sim, CONFIG_SIMULATION_KEYS)
    _check_keys("initial_doctrine_fractions", fractions, names)
    _check_keys("genome_centers", centers, names)
    all(name -> haskey(fractions, name), names) ||
        throw(ArgumentError("initial_doctrine_fractions must define all four EDEN doctrines."))

    genomes = map(instances(Doctrine)) do doctrine
        name = string(doctrine)
        haskey(centers, name) || return default_genome(doctrine)
        center = centers[name]
        _check_keys("genome_centers.$(name)", center, genes)
        all(gene -> haskey(center, gene), genes) ||
            throw(ArgumentError("genome_centers.$(name) must define $(join(genes, ", "))."))
        return EthicalGenome(map(gene -> center[gene], genes)...)
    end

    params = SimulationParameters(
        population_size = Int(get(sim, "population_size", 500)),
        initial_doctrine_fractions = map(name -> Float64(fractions[name]), names),
        initial_genomes = genomes,
        selection_intensity = Float64(get(sim, "selection_intensity", 1.0)),
        mutation_rate = Float64(get(sim, "mutation_rate", 0.002)),
        doctrine_mutation_rate = Float64(get(sim, "doctrine_mutation_rate", 0.0005)),
        interactions_per_agent = Int(get(sim, "interactions_per_agent", 8)),
        memory_capacity = Int(get(sim, "memory_capacity", 32)),
        seed = Int(get(sim, "seed", 42)),
    )
    validate_parameters(params)
    generations = Int(get(sim, "generations", 500))
    generations >= 0 || throw(ArgumentError("generations must be non-negative."))
    return (parameters = params, generations = generations)
end
