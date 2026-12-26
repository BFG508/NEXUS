import java.io.{ByteArrayOutputStream, File}
import java.nio.file.{Files, Path}
import org.scalatest.BeforeAndAfterEach
import org.scalatest.funsuite.AnyFunSuite

/** The macros, the history and the chart of the interactive session. */
class SessionTest extends AnyFunSuite with BeforeAndAfterEach {
  private var folder: Path = _

  override def beforeEach(): Unit = {
    folder = Files.createTempDirectory("scale-session")
    StateManager.directory = folder.toFile
    StateManager.karmaHistory = List()
  }

  override def afterEach(): Unit = {
    folder.toFile.listFiles().foreach(_.delete())
    Files.delete(folder)
    StateManager.directory = new File(".")
  }

  private def printed(action: => Unit): String = {
    val output = new ByteArrayOutputStream()
    Console.withOut(output)(action)
    output.toString("UTF-8")
  }

  private def roll(karma: Int) = RollResult("1d6", List(3), List(3), karma, 3.5, 3 + karma)

  test("macros expand, and other input stays the same") {
    printed(StateManager.addMacro(" Attack ", "2D20KH1+5"))
    assert(StateManager.expandInput("ATTACK ") == "2d20kh1+5")
    assert(StateManager.expandInput("3d6") == "3d6")
  }

  test("saved macros come back from the file") {
    printed(StateManager.addMacro("señal", "1d8"))
    assert(printed(StateManager.saveMacros()).contains("Saved"))
    printed(StateManager.addMacro("señal", "1d4"))
    StateManager.loadMacros()
    assert(StateManager.expandInput("señal") == "1d8")
  }

  test("a missing macro file is fine and an unreadable one is reported") {
    assert(printed(StateManager.loadMacros()).isEmpty)
    Files.write(folder.resolve("scale_macros.txt"), Array[Byte](0xff.toByte, '='.toByte, '1'.toByte))
    assert(printed(StateManager.loadMacros()).contains("Error reading the macros"))
  }

  test("the history keeps the last fifty rolls and the log keeps all of them") {
    (1 to 60).foreach(karma => StateManager.logRoll(roll(karma)))
    assert(StateManager.karmaHistory == (11 to 60).map(_.toDouble).toList)
    val log = Files.readAllLines(folder.resolve("scale_history.log"))
    assert(log.size == 60)
    assert(log.get(0).endsWith("1d6 -> Total: 4 (Karma: 1)"))
  }

  test("the chart goes from the lowest to the highest block") {
    val chart = printed(TelemetryVisualizer.renderSparkline(List(-7, 0, 7), "Karma"))
    assert(chart.contains("Min: -7.0 | Max: 7.0"))
    assert(chart.contains("Graph: | ▅█|"))
    assert(printed(TelemetryVisualizer.renderSparkline(List(2, 2), "Flat")).contains("Graph: |  |"))
    assert(printed(TelemetryVisualizer.renderSparkline(Nil, "Empty")).contains("No data available yet"))
  }
}
