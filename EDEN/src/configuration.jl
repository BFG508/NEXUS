const CONFIG_GAME_KEYS = map(string, fieldnames(PrisonersDilemma))
# These settings have a section of their own.
const CONFIG_SEPARATE = (:initial_doctrine_fractions, :initial_genomes, :game)
const CONFIG_SIMULATION_KEYS =
    ("generations", map(string, filter(!in(CONFIG_SEPARATE), fieldnames(SimulationParameters)))...)
const CONFIG_SECTIONS = ("simulation", "initial_doctrine_fractions", "genome_centers", "game", "provenance")
const CONFIG_MODES = Dict(
    "asynchronous" => AsynchronousUpdate,
    "synchronous" => SynchronousUpdate,
    "cultural" => CulturalEvolution,
    "biological" => BiologicalEvolution,
    "hybrid" => HybridEvolution,
)

function _check_keys(section::String, given, allowed)
    unknown = sort!(setdiff(collect(keys(given)), allowed))
    isempty(unknown) || throw(ArgumentError("$(section): unknown keys $(join(unknown, ", "))."))
    return nothing
end

# Convert one TOML value to the type of a parameter, without rounding or guessing.
_setting(::Type{Bool}, value::Bool) = value
_setting(::Type{Int}, value::Integer) = value isa Bool ? nothing : Int(value)
_setting(::Type{Float64}, value::Real) = value isa Bool || !isfinite(value) ? nothing : Float64(value)
_setting(::Type{NTuple{2,Int}}, value::AbstractVector) =
    length(value) == 2 && all(x -> x isa Integer && !(x isa Bool), value) ? (Int(value[1]), Int(value[2])) : nothing
function _setting(::Type{T}, value::AbstractString) where {T<:Enum}
    mode = get(CONFIG_MODES, value, nothing)
    return mode isa T ? mode : nothing
end
_setting(::Type, value) = nothing

function _read_setting(::Type{T}, section::String, key::String, value) where {T}
    converted = _setting(T, value)
    converted === nothing && throw(ArgumentError("$(section).$(key): invalid value $(repr(value))."))
    return converted
end

"""
    configured_run(config) -> (parameters, generations)

Translate a parsed TOML configuration into simulation parameters. Every key must
be known, so a misspelled or unsupported setting stops the run. `provenance` is
free text and is not read.

`simulation` accepts `generations` and every field of `SimulationParameters` with
the same name and default. `update_mode` is `"asynchronous"` or `"synchronous"`,
and `evolution_mode` is `"cultural"`, `"biological"` or `"hybrid"`. `game` accepts
the four payoffs of `PrisonersDilemma`. `genome_centers` is optional per doctrine; a doctrine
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
        return EthicalGenome(map(gene -> _read_setting(Float64, "genome_centers.$(name)", gene, center[gene]), genes)...)
    end

    payoffs = get(config, "game", Dict{String,Any}())
    _check_keys("game", payoffs, CONFIG_GAME_KEYS)
    standard = PrisonersDilemma()
    game = PrisonersDilemma(map(CONFIG_GAME_KEYS) do key
        haskey(payoffs, key) ? _read_setting(Float64, "game", key, payoffs[key]) : getfield(standard, Symbol(key))
    end...)

    given = Dict{Symbol,Any}()
    for (key, value) in sim
        key == "generations" && continue
        name = Symbol(key)
        given[name] = _read_setting(fieldtype(SimulationParameters, name), "simulation", key, value)
    end
    params = SimulationParameters(;
        initial_doctrine_fractions = map(
            name -> _read_setting(Float64, "initial_doctrine_fractions", name, fractions[name]), names),
        initial_genomes = genomes,
        game = game,
        given...,
    )
    validate_parameters(params)
    generations = _read_setting(Int, "simulation", "generations", get(sim, "generations", 500))
    generations >= 0 || throw(ArgumentError("generations must be non-negative."))
    return (parameters = params, generations = generations)
end
