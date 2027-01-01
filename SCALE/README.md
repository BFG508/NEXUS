<p><img src="brand/logo.svg" alt="SCALE logo" width="96"></p>

# SCALE
**S**cala **C**alculator **A**nd **L**uck **E**ngine

SCALE is an experimental Scala framework for parsing/evaluating dice notation while exploring stochastic state transitions, contextual entities, scalar Kalman fusion, and PI-based variance compensation. The project combines a command-line engine with JSON-driven state.

The control-inspired randomness mechanisms are research/prototyping experiments. SCALE does not claim that Kalman-fused output is cryptographically uniform, that PI compensation improves statistical fairness in a formal sense, or that its stochastic game mechanisms are substitutes for a validated probabilistic model.

## Core capabilities

### Dice grammar and AST evaluation

`DiceParser.scala` and `DiceEngine.scala` parse structured dice expressions into an abstract syntax representation rather than relying on a single regular expression. The current syntax includes combinations such as:

```text
4d6!kh3+2
2d20kh1+5
```

A roll accepts up to 1000 dice of 2 to 10000 sides, and keeps between 1 and all of them. A die with one side cannot explode.

The engine includes exploding-dice and keep-high/keep-low behavior as implemented by the parser/evaluator.

### Experimental scalar Kalman entropy fusion

`EntropyFusionFilter.scala` combines normalized measurements from `scala.util.Random` and `java.security.SecureRandom` through an implemented scalar Kalman estimator before mapping the fused state back into a roll range.

The fusion is off by default, and dice are uniform draws from `SecureRandom`. `fusion on` enables it for experiments. It concentrates the rolls around the mean, so the dice stop being fair.

### PI karma controller

`KarmaController.scala` uses proportional/integral feedback around a configured statistical target and accumulates an error state to generate a compensation signal.

The implementation is PI, not PID: there is no derivative term in the current controller.

### Markov environment engine

`MarkovEngine.scala` and related state models load discrete environment states/transitions from JSON and evaluate stochastic transitions through the dice engine.

### Contextual entity management

`EntityManager.scala` deserializes JSON entities with uPickle so dice expressions can be evaluated with named context rather than only raw numeric input.

### Terminal telemetry

`TelemetryVisualizer.scala` renders compact ASCII telemetry/sparklines for the interactive CLI.

## NEXUS integration

SCALE owns stochastic dice/state-transition behavior. NEXUS represents downstream stochastic outcomes with `nexus.stochastic_event.v1`; repository-level adapters apply those events to other domain states. The standalone SCALE release contains no BEAM/SPARTAN integration scripts and no reimplementation of sibling models.

A NEXUS stochastic-event payload is an interchange record, not a claim that every SCALE roll has a direct physical interpretation.

## Reproducibility

JSON state under `data/` provides repository fixtures for entities/environment scenarios. For repeatable stochastic studies, preserve the input JSON, command/configuration, JVM/Scala dependency state, and any explicit seed path used by the experiment.

Dice come from `SecureRandom` by default, which has no seed and cannot be repeated. `--seed N`, or `seed N` in the interactive session, switches to `java.util.Random`. The Java specification fixes its sequence, so the same seed gives the same dice on every JVM.

## JVM and Scala requirements

Current build targets Scala 2.13.12 through `sbt`.

Recommended local toolchain:

- JDK 11 or newer, up to 21;
- sbt 1.9.9, set in `project/build.properties`.

Compile/test with:

```bash
cd SCALE
sbt test
```

## Repository structure

```text
SCALE/
├── README.md, CHANGELOG.md, VERSION
├── build.sbt, project/build.properties
├── brand/logo.svg
├── src/
│   ├── Main.scala                 Interactive session
│   ├── Cli.scala                  Commands for scripts
│   ├── DiceParser.scala           Grammar of the expressions
│   ├── DiceEngine.scala           Rolls and random sources
│   ├── ExpectedValue.scala        Exact means
│   ├── EntropyFusionFilter.scala  Optional entropy fusion
│   ├── KarmaController.scala      PI controller of the luck
│   ├── MarkovEngine.scala         Environment states
│   ├── EntityManager.scala        Entities and their attributes
│   ├── StateManager.scala         Macros and the saved session
│   ├── TelemetryVisualizer.scala  Histograms in the terminal
│   └── Models.scala               Shared data types
├── data/                          Example entities and environment
└── tests/                         ScalaTest suites
```

## Usage

Launch the CLI:

```bash
cd SCALE
sbt run
```

Representative commands include:

```text
scale> 2d20kh1+5
scale> load entities characters.json
scale> load environment weather.json
scale> telemetry show
scale> fusion on
scale> seed 42
```

### Rolls for scripts

`roll` evaluates the expressions once and writes a JSON document. It uses no karma and no macros:

```bash
sbt "run roll --seed 7 --output rolls.json integrity=0-4d6 2d20kh1+5"
```

`--fusion` uses the entropy filter. Without `--output` the document goes to standard output, where `sbt` mixes it with its own messages.

Run the tests with:

```bash
sbt test
```

## Tests and CI

`tests/DiceEngineTest.scala` is a ScalaTest suite covering parser/evaluator behavior, keep-high logic, limits, uniformity of the default dice, exact expected values, environment validation, bounded entropy fusion, and the PI controller. `CliTest.scala` covers seeds, the JSON document and the exit codes.

`.github/workflows/scale.yml` runs the tests with Java 21 on Linux, Windows and macOS, and with Java 11 on Linux.

## Stability

SCALE 1.x keeps these stable:

- the dice grammar, its limits and the rule that every face of a default die is equally likely;
- the `version` and `roll` commands, with exit codes 0 for success, 1 for an invalid expression and 2 for a wrong command line;
- the dice that a seed gives for the same expressions, with and without fusion;
- the JSON formats of entities and environments;
- the `scale.rolls.v1` document. A 1.x release may add fields to it.

| Field of `scale.rolls.v1` | Meaning |
| --- | --- |
| `schema`, `scale_version` | Identify the document and its producer |
| `seed` | Seed as text, or `null` for unpredictable dice |
| `fusion` | Whether the entropy filter was on. If true, the dice are not fair |
| `rolls[].name`, `rolls[].expression` | Name and notation of each roll |
| `rolls[].individual_rolls`, `rolls[].kept_rolls` | Every die, and the dice that count |
| `rolls[].expected_mean` | Exact mean of the notation with fair dice |
| `rolls[].total` | Result |

The interactive session is for people, and its text may change. It holds one state per process: macros, karma, entities and environment. CI tests Java 21 on Linux, Windows and macOS, and Java 11 on Linux.

## Important modeling assumptions

- The scalar Kalman fusion is an experimental variance-reduction/fusion mechanism and is not intended to preserve a uniform cryptographic roll distribution.
- The karma controller is PI only; no derivative feedback is implemented.
- Dice/parser tests validate logic and bounds, not statistical certification of every distribution.
- Markov transitions are determined by the configured JSON states/thresholds and dice behavior rather than a domain-calibrated stochastic process model.
- SCALE is an experimental stochastic/game-system framework, not a cryptographic randomness service or safety-critical probabilistic engine.
