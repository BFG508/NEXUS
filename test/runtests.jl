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

@testset "Stellar relations against measured stars" begin
    # Mass, luminosity and radius in solar units. The relations are smooth power
    # laws, so the accepted error is 60% in luminosity and 25% in radius.
    for (name, mass, luminosity, radius) in (
        ("Proxima Centauri", 0.122, 0.00157, 0.154),
        ("61 Cygni A", 0.70, 0.153, 0.665),
        ("Sun", 1.0, 1.0, 1.0),
        ("Sirius A", 2.06, 25.4, 1.71),
    )
        @test 1 / 1.6 < astra.mass_to_luminosity(mass) / luminosity < 1.6
        @test 1 / 1.25 < astra.mass_to_radius(mass) / radius < 1.25
    end
    # The pieces of the luminosity law must nearly meet, and both laws must grow.
    for limit in (0.43, 2.0, 55.0)
        @test astra.mass_to_luminosity(prevfloat(limit)) ≈ astra.mass_to_luminosity(limit) rtol = 0.05
    end
    masses = 10 .^ range(log10(0.08), log10(150), length = 2000)
    @test issorted(astra.mass_to_radius.(masses))
    @test issorted(astra.mass_to_luminosity.(masses[masses .< 0.43]))

    # L = 4 pi R^2 sigma T^4 for the Sun and for generated stars.
    for mass in (0.1, 1.0, 10.0, 100.0)
        star = generate_star(mass_solar = mass)
        emitted = 4pi * star.radius^2 * astra.SIGMA * star.temperature^4
        @test Float64(emitted / star.luminosity) ≈ 1 rtol = 2e-3
    end
end

@testset "Planet temperatures against the Solar System" begin
    sol = generate_star(mass_solar = 1.0, name = "Sol-test")
    # Blackbody temperatures of the NASA planetary fact sheets, with their albedo.
    for (distance, albedo, expected) in ((0.723, 0.77, 226.6), (1.0, 0.294, 255.0), (1.524, 0.250, 209.8))
        computed = equilibrium_temperature(sol, distance * astra.AU, albedo)
        @test computed / oneunit(computed) ≈ expected atol = 1.5
    end
    inner, center, outer = habitable_zone_boundaries(sol)
    @test (inner, center, outer) == (0.95, 1.0, 1.37)   # Kasting et al. (1993)
    dwarf = generate_star(mass_solar = 0.122)
    # Equal flux at the same edge: L / d^2 does not depend on the star.
    @test dwarf.luminosity_solar / habitable_zone_boundaries(dwarf)[1]^2 ≈ 1 / inner^2
end

@testset "Generated planets stay in their documented ranges" begin
    rng = Xoshiro(5)
    for _ in 1:300
        star = generate_star(; rng)
        planet = generate_planet(star, 1; in_hz = true, rng)
        mass = Float64(planet.mass / astra.M_EARTH)
        inner, _, outer = habitable_zone_boundaries(star)
        @test 0.1 <= mass <= 5.0
        @test Float64(planet.radius / astra.R_EARTH) ≈ mass^0.27
        @test inner <= Float64(planet.semimajor_axis / astra.AU) <= outer
        @test 0.0 <= planet.eccentricity <= 0.4
        @test planet.surface_temperature ≈
              equilibrium_temperature(star, planet.semimajor_axis, planet.albedo) + planet.greenhouse_heating
    end
end

# One planet with chosen properties, for the rules that read them.
function test_planet(; mass=1.0, temperature=288.0, eccentricity=0.0, locked=false, resources="Standard")
    kelvin = oneunit(astra.T_SUN)
    drawn = astra.generate_geology(mass * astra.M_EARTH, astra.R_EARTH, temperature * kelvin; rng=Xoshiro(1))
    geology = astra.Geology(drawn.surface_gravity, drawn.gravity_g, drawn.has_tectonics,
                            drawn.atmosphere_type, resources)
    astra.Planet("α CYG-1 b", mass * astra.M_EARTH, astra.R_EARTH, 1.0 * astra.AU, eccentricity,
                 0.3, 33.0 * kelvin, temperature * kelvin, locked, geology)
end

@testset "Geology" begin
    kelvin = oneunit(astra.T_SUN)
    # Mass and radius in Earth units, and the published surface gravity in g.
    for (mass, radius, gravity) in ((1.0, 1.0, 1.0), (0.107, 0.532, 0.379), (317.8, 11.21, 2.53))
        geology = astra.generate_geology(mass * astra.M_EARTH, radius * astra.R_EARTH, 288.0 * kelvin; rng=Xoshiro(1))
        @test geology.gravity_g ≈ gravity rtol=0.01
    end
    atmosphere(mass, t) = test_planet(; mass, temperature=t).geology.atmosphere_type
    @test atmosphere(0.05, 288.0) == "None"
    @test atmosphere(1.0, 1200.0) == "None"
    @test atmosphere(0.3, 288.0) == "Thin (Mars-like)"
    @test atmosphere(3.0, 700.0) == "Thick (Venusian)"
    @test atmosphere(1.0, 288.0) == "Earth-like (N2/O2)"
    @test atmosphere(1.0, 200.0) == "Dense (CO2/N2/CH4)"
    @test !test_planet(mass=0.25).geology.has_tectonics
    @test test_planet(mass=0.26).geology.has_tectonics
    @test occursin("Tectonics: Active", astra.geology_summary(test_planet().geology))

    # 15% of the planets are poor in metals and 15% are rich.
    rng = Xoshiro(7)
    drawn = [astra.generate_geology(astra.M_EARTH, astra.R_EARTH, 288.0 * kelvin; rng).resource_richness for _ in 1:20_000]
    @test count(==("Metal-Poor"), drawn) / length(drawn) ≈ 0.15 atol=0.01
    @test count(==("Metal-Rich"), drawn) / length(drawn) ≈ 0.15 atol=0.01
end

@testset "Tidal locking" begin
    sol = generate_star(mass_solar=1.0, name="Sol-test")
    dwarf = generate_star(mass_solar=0.125, name="Dwarf-test")
    @test !astra.check_tidal_locking(sol, 1.0 * astra.AU)
    @test astra.check_tidal_locking(sol, 0.39 * astra.AU)
    @test !astra.check_tidal_locking(sol, 0.41 * astra.AU)
    # The limit grows with the cube root of the mass: 0.2 AU here.
    @test astra.check_tidal_locking(dwarf, 0.19 * astra.AU)
    @test !astra.check_tidal_locking(dwarf, 0.21 * astra.AU)
end

@testset "Civilizations" begin
    sol = generate_star(mass_solar=1.0, name="Sol-test")
    hot = generate_star(mass_solar=3.0, name="Hot-test")
    civilization(star=sol; options...) = astra.infer_civilization(star, test_planet(; options...); rng=Xoshiro(3))
    @test startswith(civilization().societal_archetype, "Temperate")
    @test startswith(civilization(locked=true).societal_archetype, "Terminator")
    @test startswith(civilization(locked=true, eccentricity=0.2).societal_archetype, "Nomadic")
    @test startswith(civilization(hot; eccentricity=0.2).societal_archetype, "Subterranean")
    @test startswith(civilization(hot; temperature=260.0).societal_archetype, "Ice-Desert")
    @test startswith(civilization(temperature=340.0).societal_archetype, "Oasis")
    @test startswith(civilization(resources="Metal-Poor").economic_system, "Bio-Engineered")
    @test startswith(civilization(resources="Metal-Rich").economic_system, "Hyper-Industrial")
    summary = astra.civilization_summary(civilization())
    @test occursin("The Cyg", summary) && count(==('\n'), summary) == 5

    # An uninhabitable planet has one chance in a hundred.
    rng = Xoshiro(5)
    frozen = test_planet(temperature=100.0)
    found = filter(!isnothing, [astra.infer_civilization(sol, frozen; rng) for _ in 1:20_000])
    @test length(found) / 20_000 ≈ 0.01 atol=0.003
    @test all(civ -> startswith(civ.tech_level, "Post-Biological"), found)
end

@testset "Map" begin
    rng = Xoshiro(11)
    sys = generate_system(generate_star(; mass_solar=1.0, rng); num_planets=4, rng)
    mktempdir() do folder
        for system in (sys, System(sys.star, astra.Planet[]))
            path = joinpath(folder, "map.svg")
            before = copy(Random.default_rng())
            map = redirect_stdout(devnull) do
                plot_system(system; filename=path)
            end
            # The first series is the habitable zone: a ring, with both edges whole.
            zone = map.series_list[1]
            radii = filter(isfinite, hypot.(zone[:x], zone[:y]))
            inner, _, outer = habitable_zone_boundaries(system.star)
            @test isapprox(minimum(radii), inner; rtol=1e-9)
            @test isapprox(maximum(radii), outer; rtol=1e-9)
            @test length(map[1][:annotations]) == length(system.planets)
            @test occursin("<svg", read(path, String))
            @test copy(Random.default_rng()) == before
        end
    end
end

@testset "Project version" begin
    root = joinpath(@__DIR__, "..")
    @test string(pkgversion(astra)) == strip(read(joinpath(root, "VERSION"), String))
end
