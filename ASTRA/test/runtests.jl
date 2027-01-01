using Test
using Random
using astra

@testset "ASTRA smoke and physics invariants" begin
    Random.seed!(42)
    sol = generate_star(mass_solar=1.0, name="Sol-test")
    @test sol.mass_solar == 1.0
    @test sol.luminosity_solar ≈ 1.0 atol=1e-12
    @test sol.radius_solar ≈ 1.0 atol=1e-12
    @test sol.spectral_class == astra.G_CLASS

    @test_throws ArgumentError generate_star(mass_solar=0.01)
    @test_throws ArgumentError generate_star(mass_solar=151.0)

    sys = generate_system(sol; num_planets=3)
    @test length(sys.planets) == 3
    @test all(p -> p.semimajor_axis > zero(p.semimajor_axis), sys.planets)
end

@testset "A seed fixes the whole system" begin
    generate(seed) = (rng = Xoshiro(seed); generate_system(generate_star(; rng); num_planets=8, rng))
    Random.seed!(1)
    first_run = system_summary(generate(42))
    Random.seed!(2)
    @test system_summary(generate(42)) == first_run
    @test system_summary(generate(43)) != first_run

    # Reading a system must not draw from any generator.
    sys = generate(42)
    before = copy(Random.default_rng())
    summaries = [system_summary(sys) for _ in 1:50]
    @test all(==(summaries[1]), summaries)
    @test copy(Random.default_rng()) == before
    @test length(sys.civilizations) == length(sys.planets)
end

@testset "Habitability and names" begin
    sol = generate_star(mass_solar=1.0, name="Sol-test")
    function generate_planet_at(t)
        p = astra.generate_planet(sol, 1; rng=Xoshiro(1))
        astra.Planet(p.name, p.mass, p.radius, p.semimajor_axis, p.eccentricity, p.albedo,
                     p.greenhouse_heating, t * oneunit(p.surface_temperature), p.is_tidally_locked, p.geology)
    end
    @test !astra.is_habitable(generate_planet_at(249.9))
    @test astra.is_habitable(generate_planet_at(250.0))
    @test astra.is_habitable(generate_planet_at(360.0))
    @test !astra.is_habitable(generate_planet_at(360.1))

    @test startswith(astra._generate_civ_name(Xoshiro(1), "α CYG-4921 b"), "The Cyg")
    @test startswith(astra._generate_civ_name(Xoshiro(1), "Proxima b"), "The Proxima")

    @test isempty(System(sol, astra.Planet[]).civilizations)
    @test_throws ArgumentError generate_system(sol; num_planets=-1)
    @test_throws ArgumentError generate_system(sol; num_planets=26)
end

@testset "Project version" begin
    root = joinpath(@__DIR__, "..")
    @test string(pkgversion(astra)) == strip(read(joinpath(root, "VERSION"), String))
end
