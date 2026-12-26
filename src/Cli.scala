import java.nio.charset.StandardCharsets.UTF_8
import java.nio.file.{Files, Paths}
import scala.annotation.tailrec
import scala.util.control.NonFatal

/**
 * Commands that run once and end, for scripts and other programs.
 * They never use karma or macros, so the result depends only on the arguments.
 */
object Cli {

  val Schema = "scale.rolls.v1"

  /** Must match the VERSION file of the project. */
  val Version = "1.0.0"

  private val Usage =
    """Usage:
      |  scale                     Interactive session
      |  scale version
      |  scale roll [--seed N] [--fusion] [--output FILE] [NAME=]EXPRESSION ...
      |
      |'roll' writes one scale.rolls.v1 JSON document. The same seed and
      |expressions give the same document. A roll without a name is called
      |roll_1, roll_2 and so on, after its position.""".stripMargin

  private val NamedRoll = """([A-Za-z_][A-Za-z0-9_]*)=(.+)""".r

  private case class Options(
    seed: Option[Long] = None,
    fusion: Boolean = false,
    output: Option[String] = None,
    rolls: Vector[(String, String)] = Vector()
  )

  private class UsageError(message: String) extends Exception(message)

  /** Run one command and return its exit code: 0 success, 1 failure, 2 wrong command line. */
  def run(args: Seq[String], out: String => Unit, err: String => Unit): Int =
    try {
      args.toList match {
        case "version" :: Nil                       => out(Version)
        case ("help" | "--help" | "-h") :: _        => out(Usage)
        case "roll" :: rest                         => roll(parse(rest, Options()), out)
        case other                                  => throw new UsageError(s"unknown command '${other.mkString(" ")}'")
      }
      0
    } catch {
      case e: UsageError => err(s"SCALE: ${e.getMessage}\n$Usage"); 2
      case NonFatal(e)   => err(s"SCALE: ${e.getMessage}"); 1
    }

  @tailrec
  private def parse(args: List[String], options: Options): Options = args match {
    case "--seed" :: value :: rest =>
      val seed = value.toLongOption.getOrElse(throw new UsageError(s"--seed needs a 64-bit integer, not '$value'"))
      parse(rest, options.copy(seed = Some(seed)))
    case "--output" :: path :: rest                    => parse(rest, options.copy(output = Some(path)))
    case "--fusion" :: rest                            => parse(rest, options.copy(fusion = true))
    case option :: _ if option.startsWith("-")         => throw new UsageError(s"unknown or incomplete option '$option'")
    case NamedRoll(name, expression) :: rest           => parse(rest, add(options, name, expression))
    case expression :: rest if !expression.contains('=') =>
      parse(rest, add(options, s"roll_${options.rolls.size + 1}", expression))
    case wrong :: _ => throw new UsageError(s"invalid roll '$wrong'")
    case Nil =>
      if (options.rolls.isEmpty) throw new UsageError("roll needs at least one expression")
      options
  }

  private def add(options: Options, name: String, expression: String): Options = {
    if (options.rolls.exists(_._1 == name)) throw new UsageError(s"repeated roll name '$name'")
    options.copy(rolls = options.rolls :+ (name -> expression))
  }

  private def roll(options: Options, out: String => Unit): Unit = {
    DiceEngine.useSeed(options.seed)
    EntropyFusionFilter.reset()
    DiceEngine.fusionEnabled = options.fusion
    val rolls = options.rolls.map { case (name, expression) =>
      val result = DiceEngine.evaluate(expression)
      ujson.Obj(
        "name" -> name,
        "expression" -> expression,
        "individual_rolls" -> result.individualRolls,
        "kept_rolls" -> result.keptRolls,
        "expected_mean" -> result.expectedMean,
        "total" -> result.total
      )
    }
    val document = ujson.Obj(
      "schema" -> Schema,
      "scale_version" -> Version,
      // As text, because JSON readers may round integers above 2^53.
      "seed" -> options.seed.fold[ujson.Value](ujson.Null)(seed => ujson.Str(seed.toString)),
      "fusion" -> options.fusion,
      "rolls" -> ujson.Arr.from(rolls)
    )
    val text = ujson.write(document, indent = 2)
    options.output match {
      case Some(path) => Files.write(Paths.get(path), (text + "\n").getBytes(UTF_8))
      case None       => out(text)
    }
  }
}
