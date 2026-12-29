# Opens the dashboard in a real browser, checks it and saves screenshots.
#
#   Rscript tests/browser.R BROWSER [OUTPUT_DIRECTORY]
#
# BROWSER is chrome, edge, firefox, safari or iphone. Run it from the GAIA
# directory. It needs the WebDriver program of the browser. "iphone" is Safari in
# the iOS simulator of Xcode. run_tests.R does not run this file.

arguments <- commandArgs(trailingOnly = TRUE)
browser <- if (length(arguments) >= 1) arguments[[1]] else ""
output <- if (length(arguments) >= 2) arguments[[2]] else file.path(tempdir(), "gaia")

headless <- function(...) list(args = list(...))
browsers <- list(
  chrome = list(
    driver = "chromedriver", folder = "CHROMEWEBDRIVER",
    capabilities = list(
      browserName = "chrome",
      "goog:chromeOptions" = headless("--headless=new", "--hide-scrollbars")
    )
  ),
  edge = list(
    driver = "msedgedriver", folder = "EDGEWEBDRIVER",
    capabilities = list(
      browserName = "MicrosoftEdge",
      "ms:edgeOptions" = headless("--headless=new", "--hide-scrollbars")
    )
  ),
  firefox = list(
    driver = "geckodriver", folder = "GECKOWEBDRIVER",
    capabilities = list(
      browserName = "firefox",
      "moz:firefoxOptions" = headless("-headless")
    )
  ),
  safari = list(
    driver = "safaridriver", folder = "",
    capabilities = list(browserName = "safari")
  ),
  iphone = list(
    driver = "safaridriver", folder = "",
    capabilities = list(
      browserName = "safari", platformName = "iOS",
      "safari:useSimulator" = TRUE, "safari:deviceType" = "iPhone"
    )
  )
)
if (!browser %in% names(browsers)) {
  stop("Choose a browser: ", paste(names(browsers), collapse = ", "))
}
settings <- browsers[[browser]]
dir.create(output, recursive = TRUE, showWarnings = FALSE)

# GitHub runners give the folder of each driver in an environment variable.
driver <- Sys.which(settings$driver)
folder <- Sys.getenv(settings$folder)
if (nzchar(folder)) {
  suffix <- if (.Platform$OS.type == "windows") ".exe" else ""
  driver <- file.path(folder, paste0(settings$driver, suffix))
}
if (!nzchar(driver)) stop(settings$driver, " is not installed")

wait_for <- function(what, condition, seconds = 90) {
  limit <- Sys.time() + seconds
  repeat {
    if (isTRUE(tryCatch(condition(), error = function(e) FALSE))) return(invisible())
    if (Sys.time() > limit) stop("Timed out: ", what, call. = FALSE)
    Sys.sleep(0.25)
  }
}

app_port <- httpuv::randomPort()
driver_port <- httpuv::randomPort()
app_url <- paste0("http://127.0.0.1:", app_port)
driver_url <- paste0("http://127.0.0.1:", driver_port)

call_driver <- function(method, path, body = NULL) {
  json <- if (length(body)) jsonlite::toJSON(body, auto_unbox = TRUE, null = "null") else "{}"
  response <- httr::VERB(
    method, paste0(driver_url, path), httr::content_type_json(),
    body = if (method == "POST") as.character(json), httr::timeout(300)
  )
  value <- httr::content(response, as = "parsed", type = "application/json")$value
  if (httr::status_code(response) >= 400) {
    stop(value$error, ": ", value$message, call. = FALSE)
  }
  value
}

check_dashboard <- function() {
  session <- call_driver("POST", "/session", list(
    capabilities = list(alwaysMatch = settings$capabilities)
  ))
  path <- paste0("/session/", session$sessionId)
  on.exit(try(call_driver("DELETE", path), silent = TRUE), add = TRUE)
  message(browser, " ", session$capabilities$browserVersion)

  run <- function(script) {
    call_driver("POST", paste0(path, "/execute/sync"), list(script = script, args = list()))
  }
  open <- function(url) call_driver("POST", paste0(path, "/url"), list(url = url))
  screenshot <- function(name) {
    image <- call_driver("GET", paste0(path, "/screenshot"))
    writeBin(jsonlite::base64_dec(image), file.path(output, paste0(name, ".png")))
  }
  table_text <- "return document.querySelector('.dataTables_info').textContent"

  check_page <- function(name) {
    wait_for("the table", function() grepl("of [1-9]", run(table_text)))
    ready <- list(
      table = "return document.querySelectorAll('#planet_table tbody tr').length > 1",
      plot = "return document.querySelectorAll('#habitability_plot .points path').length > 1",
      drake = "return Number(document.querySelector('#drake_result').textContent) > 0"
    )
    for (i in seq_along(ready)) {
      run(sprintf("document.querySelectorAll('.nav-tabs a')[%d].click()", i - 1))
      view <- names(ready)[[i]]
      wait_for(paste(name, view), function() run(ready[[i]]))
      Sys.sleep(1)
      screenshot(paste(browser, name, view, sep = "-"))
      size <- run("return [document.documentElement.scrollWidth, window.innerWidth]")
      if (size[[1]] > size[[2]]) {
        stop(name, ", ", view, ": the page is ", size[[1]], " pixels wide in ", size[[2]])
      }
      if (run("return document.querySelectorAll('.shiny-output-error, #shiny-disconnected-overlay').length") > 0) {
        stop(name, ", ", view, ": the dashboard shows an error")
      }
    }

    # A touch screen gets controls of at least 44 pixels.
    touch <- run("return matchMedia('(pointer: coarse)').matches")
    height <- run("return document.querySelector('.nav-tabs a').getBoundingClientRect().height")
    if (touch && height < 44) stop(name, ": a tab is only ", height, " pixels high")
    if (browser == "iphone" && !touch) stop("The phone does not report a touch screen")

    before <- run(table_text)
    run("document.querySelectorAll('.nav-tabs a')[0].click(); document.querySelector('#require_biosignature').click()")
    wait_for("the filter", function() run(table_text) != before)
    message("[OK] ", name)
  }

  if (browser == "iphone") {
    open(app_url)
    check_page("screen")
    return(invisible())
  }

  # Browsers do not make a window as narrow as a phone, so each size is a frame.
  call_driver("POST", paste0(path, "/window/rect"), list(width = 1960, height = 1200))
  for (width in c(320, 375, 768, 1440, 1920)) {
    open(paste0(app_url, "/styles.css"))
    run(sprintf(
      "document.body.innerHTML = '<iframe src=\"/\" style=\"position:absolute;left:0;top:0;border:0;width:%dpx;height:1000px\"></iframe>'",
      width
    ))
    call_driver("POST", paste0(path, "/frame"), list(id = 0))
    check_page(as.character(width))
  }
}

app <- callr::r_bg(
  function(port) shiny::runApp("app", port = port, launch.browser = FALSE),
  args = list(port = app_port), stdout = file.path(output, "app.log"), stderr = "2>&1"
)
port_option <- if (settings$driver == "safaridriver") {
  c("-p", driver_port)
} else {
  paste0("--port=", driver_port)
}
process <- processx::process$new(
  driver, as.character(port_option),
  stdout = file.path(output, "driver.log"), stderr = "2>&1", cleanup_tree = TRUE
)
result <- tryCatch(
  {
    wait_for("the dashboard", function() httr::status_code(httr::GET(app_url)) == 200)
    wait_for("the driver", function() httr::status_code(httr::GET(paste0(driver_url, "/status"))) == 200)
    check_dashboard()
    0
  },
  error = function(e) {
    message("[FAIL] ", conditionMessage(e))
    1
  }
)
invisible(process$kill_tree())
invisible(app$kill_tree())
quit(status = result)
