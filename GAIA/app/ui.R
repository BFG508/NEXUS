# app/ui.R
# Frontend layout definition for the G.A.I.A. Simulator

library(shiny)
library(DT)
library(plotly)

ui <- fluidPage(
  # Dark space theme
  theme = "styles.css",
  tags$head(tags$link(rel = "icon", type = "image/svg+xml", href = "brand/logo.svg")),

  titlePanel(
    windowTitle = "G.A.I.A. Simulator",
    title = div(
      img(
        src = "brand/logo.svg",
        alt = "GAIA logo",
        height = "50px",
        style = "margin-right: 15px;"
      ),
      "G.A.I.A. Exoplanet Simulator"
    )
  ),

  sidebarLayout(
    sidebarPanel(
      h3("Filters"),

      sliderInput(
        inputId = "esi_threshold",
        label = "Minimum Earth Similarity Index (ESI)",
        min = 0, max = 1, value = 0.5, step = 0.05
      ),

      selectInput(
        inputId = "biosphere_filter",
        label = "Thermal class",
        choices = c(
          "All",
          "Mesophile (Earth-like)",
          "Thermophile",
          "Hyperthermophile",
          "Psychrophile",
          "Tardigrade (Cryptobiosis)",
          "Sterile/Inhospitable"
        ),
        selected = "All"
      ),

      checkboxInput(
        inputId = "require_biosignature",
        label = "Only planets with a simulated biosignature",
        value = FALSE
      ),

      hr(),

      helpText(
        "Planet data comes from the NASA Exoplanet Archive. ",
        "The thermal class adds 33 K to the equilibrium temperature, ",
        "the value for Earth, because the catalog has no surface temperatures."
      ),
      helpText(
        "Atmospheres and biosignatures are simulated from the ESI and the ",
        "thermal class. They are not observations."
      )
    ),

    mainPanel(
      h3("Planets"),

      tabsetPanel(
        type = "tabs",
        tabPanel(
          title = "Table",
          br(),
          DTOutput("planet_table")
        ),
        tabPanel(
          title = "ESI and distance",
          br(),
          # Increased height to fit all layout elements correctly
          plotlyOutput("habitability_plot", height = "640px")
        ),
        tabPanel(
          title = "Drake equation",
          br(),
          h4("Civilizations that we could detect"),
          p(
            "The other factors of the equation are fixed. The README of GAIA ",
            "lists their values. The result is an exercise, not a measurement."
          ),
          br(),
          sliderInput(
            inputId = "drake_fl",
            label = "Planets where life appears (fl)",
            min = 0, max = 1, value = 0.1, step = 0.01
          ),
          sliderInput(
            inputId = "drake_fi",
            label = "Living planets that evolve intelligence (fi)",
            min = 0, max = 1, value = 0.01, step = 0.01
          ),
          hr(),
          h3("Estimated civilizations in the Milky Way (N)"),
          h2(textOutput("drake_result"))
        )
      )
    )
  )
)
