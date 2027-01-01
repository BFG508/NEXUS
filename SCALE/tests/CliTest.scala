import java.nio.file.Files
import org.scalatest.funsuite.AnyFunSuite

class CliTest extends AnyFunSuite {

  /** Exit code, standard output and standard error of one command. */
  private def scale(args: String*): (Int, String, String) = {
    val out, err = new StringBuilder
    try {
      val code = Cli.run(args, text => out.append(text).append('\n'), text => err.append(text).append('\n'))
      (code, out.toString, err.toString)
    } finally {
      DiceEngine.useSeed(None)
      DiceEngine.fusionEnabled = false
    }
  }

  test("a seed repeats the dice on every JVM") {
    // java.util.Random(42) is specified by the Java platform: nextInt(6) + 1.
    val reference = { val r = new java.util.Random(42); List.fill(5)(r.nextInt(6) + 1) }
    val (code, out, _) = scale("roll", "--seed", "42", "5d6")
    assert(code == 0)
    assert(ujson.read(out)("rolls")(0)("individual_rolls").arr.map(_.num.toInt).toList == reference)
    assert(scale("roll", "--seed", "42", "5d6")._2 == out)
    assert(scale("roll", "--seed", "43", "5d6")._2 != out)
  }

  test("entropy fusion also repeats with a seed") {
    val first = scale("roll", "--seed", "-7", "--fusion", "40d20")._2
    assert(ujson.read(first)("fusion").bool)
    assert(first == scale("roll", "--seed", "-7", "--fusion", "40d20")._2)
  }

  test("dice without a seed do not repeat") {
    assert(scale("roll", "50d1000")._2 != scale("roll", "50d1000")._2)
  }

  test("the document has the documented fields") {
    val (_, out, _) = scale("roll", "--seed", "9007199254740993", "damage=4d6kh3+2", "1d4")
    val document = ujson.read(out)
    assert(document.obj.keySet == Set("schema", "scale_version", "seed", "fusion", "rolls"))
    assert(document("schema").str == "scale.rolls.v1")
    assert(document("seed").str == "9007199254740993")
    val rolls = document("rolls").arr
    assert(rolls.map(_("name").str) == Seq("damage", "roll_2"))
    for (roll <- rolls)
      assert(roll.obj.keySet == Set("name", "expression", "individual_rolls", "kept_rolls", "expected_mean", "total"))
    assert(rolls(0)("total").num == rolls(0)("kept_rolls").arr.map(_.num).sum + 2)
    assert(math.abs(rolls(1)("expected_mean").num - 2.5) < 1e-12)
  }

  test("the output option writes the same document") {
    val path = Files.createTempFile("scale", ".json")
    try {
      assert(scale("roll", "--seed", "1", "--output", path.toString, "2d6") == ((0, "", "")))
      assert(new String(Files.readAllBytes(path), "UTF-8") == scale("roll", "--seed", "1", "2d6")._2)
    } finally Files.delete(path)
  }

  test("exit codes separate usage from failed rolls") {
    for (args <- Seq(
      Seq("launch"), Seq("roll"), Seq("roll", "--seed"), Seq("roll", "--seed", "x", "1d6"),
      Seq("roll", "--loud", "1d6"), Seq("roll", "a=1d6", "a=1d4"), Seq("roll", "1a=1d6")
    )) assert(scale(args: _*)._1 == 2, args)
    for (expression <- Seq("1d0", "d", "2000000000d6")) {
      val (code, out, err) = scale("roll", "good=1d6", expression)
      assert((code, out) == ((1, "")))
      assert(err.startsWith("SCALE: "))
    }
    assert(scale("version") == ((0, "1.0.0\n", "")))
  }
}
