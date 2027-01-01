import org.scalatest.funsuite.AnyFunSuite

class DiceEngineTest extends AnyFunSuite {

  test("parser supports keep-high notation") {
    DiceParser.parse("4d6kh3+2") match {
      case BinaryOpNode(DiceNode(4, 6, false, Some(("kh", 3))), "+", NumberNode(2)) => succeed
      case other => fail(s"Unexpected AST: $other")
    }
  }

  test("keep-high actually keeps three dice") {
    EntropyFusionFilter.reset()
    val result = DiceEngine.evaluate("4d6kh3+2")
    assert(result.individualRolls.size == 4)
    assert(result.keptRolls.size == 3)
    assert(result.total >= 5 && result.total <= 20)
  }

  test("invalid dice are rejected") {
    assertThrows[IllegalArgumentException] {
      DiceEngine.evaluate("1d0")
    }
  }

  test("entropy fusion stays inside die bounds") {
    EntropyFusionFilter.reset()
    val rolls = (1 to 500).map(_ => EntropyFusionFilter.fuseRoll(20))
    assert(rolls.forall(r => r >= 1 && r <= 20))
  }

  test("ASTRA entity fixture is loadable by SCALE") {
    EntityManager.loadEntities("data/astra_entities.json")
    assert(EntityManager.getContextualRoll("The arians", "conflict_modifier").contains("1d1-6"))
    assert(EntityManager.getContextualRoll("The arans", "tech_rank").contains("2"))
  }

  test("PI karma controller produces and consumes compensation") {
    KarmaController.reset()
    KarmaController.updateState(expectedMean = 10.0, actualResult = 0)
    assert(KarmaController.consumeKarma() > 0)
    assert(KarmaController.consumeKarma() == 0)
  }

  private def mean(expression: String): Double = DiceEngine.evaluate(expression).expectedMean

  /** Mean of every combination of n fair dice, as an independent reference. */
  private def enumerated(n: Int, sides: Int)(score: Seq[Int] => Int): Double = {
    val rolls = (1 to n).foldLeft(Seq(Seq.empty[Int]))((all, _) => all.flatMap(r => (1 to sides).map(r :+ _)))
    rolls.map(r => score(r).toDouble).sum / rolls.size
  }

  test("expected value accounts for kept dice") {
    assert(math.abs(mean("4d6kh3") - enumerated(4, 6)(_.sorted.takeRight(3).sum)) < 1e-9)
    assert(math.abs(mean("3d8kl2") - enumerated(3, 8)(_.sorted.take(2).sum)) < 1e-9)
    assert(math.abs(mean("2d20kh1+5") - 18.825) < 1e-9)
    assert(math.abs(mean("2d6-1d4") - 4.5) < 1e-12)
  }

  test("expected value accounts for explosions") {
    assert(math.abs(mean("1d6!") - 4.2) < 1e-12)
    assert(math.abs(mean("5d6!kh5") - enumeratedExploding(5, 6, _.sorted.takeRight(5).sum)) < 0.05)
    assert(math.abs(mean("3d4!kh2") - enumeratedExploding(3, 4, _.sorted.takeRight(2).sum)) < 0.05)
    assert(math.abs(mean("3d4!kl2") - enumeratedExploding(3, 4, _.sorted.take(2).sum)) < 0.05)
  }

  /** Seeded simulation of the documented rule. The standard error is below 0.01. */
  private def enumeratedExploding(n: Int, sides: Int, score: Seq[Int] => Int): Double = {
    val rng = new scala.util.Random(7)
    def die(): List[Int] = { val r = rng.nextInt(sides) + 1; if (r == sides) r :: die() else List(r) }
    val runs = 400000
    (1 to runs).map(_ => score(Seq.fill(n)(die()).flatten).toDouble).sum / runs
  }

  test("large dice pools stay finite and fast") {
    val value = mean("1000d10000kh500")
    assert(value > 500 * 7000 && value < 500 * 8000)
  }

  test("default dice are fair and reach every face") {
    assert(!DiceEngine.fusionEnabled)
    val n = 40000
    val counts = Seq.fill(n)(DiceEngine.evaluate("1d20").total).groupBy(identity).map { case (f, r) => f -> r.size }
    assert(counts.keySet == (1 to 20).toSet)
    val expected = n / 20.0
    val chi2 = counts.values.map(c => math.pow(c - expected, 2) / expected).sum
    assert(chi2 < 60, "chi-square with 19 degrees of freedom; p is about 4e-6")
  }

  test("entropy fusion is optional") {
    DiceEngine.fusionEnabled = true
    try assert(DiceEngine.evaluate("3d6").keptRolls.forall(r => r >= 1 && r <= 6))
    finally DiceEngine.fusionEnabled = false
  }

  test("unbounded requests are rejected") {
    for (bad <- Seq("2000000000d6", "0d6", "1d20000", "4d6kh5", "4d6kl0", "2147483647+1", "99999999999"))
      assertThrows[IllegalArgumentException](DiceEngine.evaluate(bad))
  }

  private def withFile(text: String)(use: String => Unit): Unit = {
    val path = java.nio.file.Files.createTempFile("scale", ".json")
    try { java.nio.file.Files.write(path, text.getBytes("UTF-8")); use(path.toString) }
    finally java.nio.file.Files.delete(path)
  }

  test("environments start in their first state and reject undefined targets") {
    MarkovEngine.loadStates("data/environment.json")
    assert(MarkovEngine.getCurrentStateName == "Nominal")
    withFile("""[{"name": "Calm", "transitions": {"Calm": 1}}]""")(MarkovEngine.loadStates)
    assert(MarkovEngine.getCurrentStateName == "Calm")
    withFile("""[{"name": "A", "transitions": {"Missing": 50}}]""")(MarkovEngine.loadStates)
    assert(MarkovEngine.getCurrentStateName == "Calm")
  }

  test("commands keep file names and accept entity names with spaces") {
    "Load entities Data/Heroes.json" match {
      case Main.loadEntityPattern(path) => assert(path == "Data/Heroes.json")
      case other => fail(s"not understood: $other")
    }
    "roll tech_rank with The arans" match {
      case Main.entityRollPattern(attribute, entity) => assert((attribute, entity) == ("tech_rank", "The arans"))
      case other => fail(s"not understood: $other")
    }
  }

  test("build version matches the VERSION file") {
    val read = (p: String) => new String(java.nio.file.Files.readAllBytes(java.nio.file.Paths.get(p)), "UTF-8")
    assert(read("build.sbt").contains(s"""version := "${read("VERSION").trim}""""))
    assert(Cli.Version == read("VERSION").trim)
  }
}
