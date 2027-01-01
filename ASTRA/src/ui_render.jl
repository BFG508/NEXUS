# ══════════════════════════════════════════════════════════════════════
#  ui_render.jl — 2D Orbital Map Visualization
# ══════════════════════════════════════════════════════════════════════

using Plots
using Unitful

# Angles of the points of a circle [rad]
const TURN = range(0, 2π; length=181)

"""
    plot_system(sys::System; filename::String="orbital_map.svg")

Draw the system from above, in astronomical units: the star, the habitable zone
(green ring, dashed line at its optimum), the mean distance of each planet and
its name. ASTRA does not model where a planet is along its orbit, so the angles
only spread the markers. Return the plot.
"""
function plot_system(sys::System; filename::String="orbital_map.svg")
    circle(radius) = (radius .* cos.(TURN), radius .* sin.(TURN))
    distance(p) = ustrip(p.semimajor_axis) / ustrip(AU)
    inner, optimal, outer = habitable_zone_boundaries(sys.star)
    reach = 1.15 * max(outer, maximum(distance, sys.planets; init=0.0))

    class = replace(string(sys.star.spectral_class), "_CLASS" => "")
    plt = plot(; legend=false, size=(800, 800), aspect_ratio=:equal, grid=false,
               xlims=(-reach, reach), ylims=(-reach, reach),
               title="$(sys.star.name), class $class", xlabel="Distance (AU)",
               background_color=:black, foreground_color=:gray70, titlefontsize=14)

    # The ring is one polygon: the outer edge, and the inner edge backwards
    (ox, oy), (ix, iy) = circle(outer), circle(inner)
    plot!(plt, Shape([ox; reverse(ix)], [oy; reverse(iy)]); color=:green, alpha=0.3, linewidth=0)
    plot!(plt, circle(optimal)...; color=:lime, linestyle=:dash, alpha=0.6)
    scatter!(plt, [0.0], [0.0]; color=:gold, markersize=12)

    colors = [:lightblue, :orange, :tan, :red, :cyan, :magenta, :yellow, :white]
    for (i, p) in enumerate(sys.planets)
        radius = distance(p)
        # Golden-angle steps spread the planets and keep the map repeatable
        angle = mod(i * π * (3 - sqrt(5)), 2π)
        x, y = radius * cos(angle), radius * sin(angle)
        color = colors[mod1(i, length(colors))]
        plot!(plt, circle(radius)...; color, alpha=0.5, linestyle=:dot)
        scatter!(plt, [x], [y]; color, markersize=clamp(4 * ustrip(p.radius) / ustrip(R_EARTH), 3, 10))
        # The letter of the planet: the title already has the name of the star
        annotate!(plt, x, y + 0.045 * reach, text(last(split(p.name)), 11, :center, :white))
    end

    savefig(plt, filename)
    println("Orbital map saved to $filename")
    return plt
end
