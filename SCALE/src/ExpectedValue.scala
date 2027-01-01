/**
 * Exact expected value of a dice term under fair, independent rolls.
 *
 * The expected sum of the kept dice is the sum over every face v of the expected
 * number of kept dice that show at least v. An exploding die adds one extra roll
 * of the top face per explosion and always ends in a roll below the top face, so
 * the explosions and the final rolls are independent counts.
 */
object ExpectedValue {

  def of(node: DiceNode): Double = {
    val n = node.quantity
    val sides = node.sides
    node.keepConfig match {
      case None if node.explode => n * (sides + 1) / 2.0 * sides / (sides - 1)
      case None                 => n * (sides + 1) / 2.0
      case Some((kind, keep)) =>
        // Number of equally likely faces of a final roll.
        val faces = if (node.explode) sides - 1 else sides
        val extra = if (node.explode) cappedExplosions(n, sides, keep) else Array.fill(keep + 1)(0.0)
        val logChoose = logBinomials(n)
        (1 to sides).map { face =>
          if (kind == "kh") {
            val atLeast = (faces - face + 1).toDouble / faces
            expectation(logChoose, atLeast)(high => if (high >= keep) keep else high + extra(keep - high))
          } else {
            val below = (face - 1).toDouble / faces
            expectation(logChoose, below)(low => math.max(0, keep - low).toDouble)
          }
        }.sum
    }
  }

  /** E[min(m, explosions of n dice)] for m from 0 to limit. */
  private def cappedExplosions(n: Int, sides: Int, limit: Int): Array[Double] = {
    val again = 1.0 / sides
    val result = Array.fill(limit + 1)(0.0)
    var mass = math.pow(1.0 - again, n)
    var cumulative = mass
    for (m <- 1 to limit) {
      result(m) = result(m - 1) + math.max(0.0, 1.0 - cumulative)
      mass *= again * (n + m - 1) / m
      cumulative += mass
    }
    result
  }

  private def logBinomials(n: Int): Array[Double] =
    (1 to n).scanLeft(0.0)((sum, k) => sum + math.log((n - k + 1).toDouble / k)).toArray

  /** E[f(X)] for X binomial. Logarithms avoid underflow with many dice. */
  private def expectation(logChoose: Array[Double], p: Double)(f: Int => Double): Double = {
    val n = logChoose.length - 1
    if (p <= 0.0) f(0)
    else if (p >= 1.0) f(n)
    else {
      val (logP, logQ) = (math.log(p), math.log1p(-p))
      var sum = 0.0
      for (k <- 0 to n) sum += math.exp(logChoose(k) + k * logP + (n - k) * logQ) * f(k)
      sum
    }
  }
}
