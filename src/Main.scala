import scala.io.StdIn.readLine
import scala.util.matching.Regex

/**
 * The main entry point for the SCALE application.
 */
object Main {

  val definePattern: Regex = """(?i)^define\s+([a-zA-Z0-9_]+)\s*=\s*(.+)$""".r
  val loadEntityPattern: Regex = """(?i)^load\s+entities\s+(.+)$""".r
  val loadEnvPattern: Regex = """(?i)^load\s+environment\s+(.+)$""".r
  val seedPattern: Regex = """(?i)^seed\s+(-?\d+|off)$""".r
  val entityRollPattern: Regex = """(?i)^roll\s+([a-zA-Z0-9_]+)\s+with\s+(.+)$""".r

  def main(args: Array[String]): Unit =
    if (args.isEmpty) interactive()
    else {
      val code = Cli.run(args.toSeq, println(_), Console.err.println(_))
      if (code != 0) sys.exit(code)
    }

  private def interactive(): Unit = {
    println("=======================================================")
    println(" Welcome to S.C.A.L.E. (Kalman + Markov Edition) ")
    println("=======================================================")
    println("Commands:")
    println("  <expression>            : e.g., '2d6', '1d20+2d4'")
    println("  define X = Y            : e.g., 'define strike = 1d20+4'")
    println("  load entities <file>    : Loads entity JSON")
    println("  load environment <file> : Loads Markov chain JSON")
    println("  env tick                : Advances environment state")
    println("  env status              : Shows current environment")
    println("  roll <attr> with <id>   : e.g., 'roll strike with hero'")
    println("  fusion on|off           : Uses the experimental entropy filter (off by default)")
    println("  seed N|off              : Repeatable dice, or unpredictable ones (default)")
    println("  telemetry show          : Displays PI Karma sparkline")
    println("  exit/quit               : Terminates the engine")
    println("-------------------------------------------------------")

    var isRunning = true

    while (isRunning) {
      val input = readLine("\nscale> ")
      // File names keep their case. Only the command words ignore it.
      val line = Option(input).map(_.trim).getOrElse("exit")

      line.toLowerCase match {
        case "exit" | "quit" =>
          println("[System] Shutting down the engine. Goodbye!")
          isRunning = false

        case "save macros" => StateManager.saveMacros()
        case "load macros" => StateManager.loadMacros()
        case "reset karma" =>
          KarmaController.reset()
          println("[System] Karma controller state has been wiped.")

        case "telemetry show" =>
          TelemetryVisualizer.renderSparkline(StateManager.karmaHistory, "PI Karma Corrections")

        case "env tick" =>
          MarkovEngine.tick()

        case "env status" =>
          println(s"[Environment] Current State: ${MarkovEngine.getCurrentStateName}")

        case "fusion on" =>
          EntropyFusionFilter.reset()
          DiceEngine.fusionEnabled = true
          println("[System] Entropy fusion is on. The dice are no longer fair.")

        case "fusion off" =>
          DiceEngine.fusionEnabled = false
          println("[System] Entropy fusion is off. The dice are fair.")

        case "" => // Ignore

        case _ => runCommand(line)
      }
    }
  }

  /** Commands that carry arguments, and dice expressions. */
  private def runCommand(line: String): Unit =
    line match {
      case definePattern(macroName, diceExpression) =>
        StateManager.addMacro(macroName, diceExpression)

      case loadEntityPattern(filePath) =>
        EntityManager.loadEntities(filePath)

      case loadEnvPattern(filePath) =>
        MarkovEngine.loadStates(filePath)

      case seedPattern(value) =>
        val seed = value.toLongOption
        if (seed.isEmpty && !value.equalsIgnoreCase("off")) println("[Error] The seed must be a 64-bit integer.")
        else {
          DiceEngine.useSeed(seed)
          println(seed.fold("[System] The dice are unpredictable.")(n => s"[System] The dice repeat the sequence of seed $n."))
        }

      case entityRollPattern(attribute, entityName) =>
        EntityManager.getContextualRoll(entityName, attribute) match {
          case Some(expression) =>
            println(s"[System] $entityName uses $attribute -> Rolling: $expression")
            executeRoll(expression)
          case None =>
            println(s"[Error] Could not find attribute '$attribute' for entity '$entityName'.")
        }

      case validCommand =>
        executeRoll(StateManager.expandInput(validCommand))
    }

  /**
   * Helper method to encapsulate the roll execution and PI update cycle.
   *
   * @param expression The expanded dice notation string.
   */
  private def executeRoll(expression: String): Unit = {
    try {
      val currentKarma = KarmaController.consumeKarma()
      val result = DiceEngine.evaluate(expression, currentKarma)

      println(result.toString)

      val rawOutcome = result.total - result.karmaApplied
      KarmaController.updateState(result.expectedMean, rawOutcome)
      StateManager.logRoll(result)

    } catch {
      case e: IllegalArgumentException => println(s"[Error] ${e.getMessage}")
      case e: Exception => println(s"[Fatal Error] ${e.getMessage}")
    }
  }
}
