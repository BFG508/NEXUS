"""
    Astra

Astrophysical Stochastic Terrain Rendering Architect.

A physics-informed procedural generation engine for stellar systems,
habitable-environment proxies, and speculative civilizations. Combines
astrophysics (spectral classification, habitable zone thermodynamics,
atmospheric models) with sociological inference to build richly detailed
galactic sectors.

# Submodules
- `stars.jl`       — Spectral classification, luminosity, and main-sequence physics.
- `planets.jl`     — Orbital mechanics, atmospheric thermodynamics, habitability.
- `culture_generator.jl` — Belief-system inference from planetary boundary conditions.

# Quick Start
```julia
using astra

# Generate a random main-sequence star
star = generate_star()

# Generate an orbital system around it
system = generate_system(star)

# Every generator takes an `rng`, so a seed fixes the whole system
using Random
same = generate_system(generate_star(rng=Xoshiro(42)); rng=Xoshiro(7))

# Inspect habitability
for planet in system.planets
    println(planet.name, " → T_surface = ", planet.surface_temperature)
end
```
"""
module astra

# ──────────────────────────────────────────────────────────
#  Dependencies
# ──────────────────────────────────────────────────────────
using Unitful
using Unitful: @u_str
using Distributions
using DataFrames
using Random: AbstractRNG, default_rng

# ──────────────────────────────────────────────────────────
#  Physical Constants (SI / CGS where convenient)
# ──────────────────────────────────────────────────────────

"""Solar mass in kilograms."""
const M_SUN  = 1.989e30u"kg"

"""Solar luminosity in watts."""
const L_SUN  = 3.828e26u"W"

"""Solar radius in meters."""
const R_SUN  = 6.957e8u"m"

"""Nominal solar effective temperature in Kelvin (IAU 2015 B3). It agrees with `L_SUN` and `R_SUN`."""
const T_SUN  = 5772.0u"K"

"""Stefan-Boltzmann constant in SI."""
const SIGMA  = 5.670374419e-8u"W*m^-2*K^-4"

"""Astronomical Unit in meters (IAU 2012, exact)."""
const AU     = 1.495978707e11u"m"

"""Earth mass in kilograms."""
const M_EARTH = 5.972e24u"kg"

"""Earth radius in meters."""
const R_EARTH = 6.371e6u"m"

# ──────────────────────────────────────────────────────────
#  Submodule Includes
# ──────────────────────────────────────────────────────────
include("stars.jl")
include("geology.jl")
include("planets.jl")
include("culture_generator.jl")
include("ui_render.jl")

# ──────────────────────────────────────────────────────────
#  Public API Exports
# ──────────────────────────────────────────────────────────
export Star, SpectralClass, Planet, System, Civilization, Geology
export generate_star, spectral_class, star_summary, generate_system, planet_summary, system_summary, infer_civilization, civilization_summary, generate_geology, geology_summary, plot_system
export generate_planet, habitable_zone_boundaries, equilibrium_temperature, is_habitable

end # module astra
