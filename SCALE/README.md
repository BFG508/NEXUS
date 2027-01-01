# SCALE 🎲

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

`SecureRandom` has no seed, so a session cannot be repeated. Tests validate bounds and logic rather than asserting a particular random sequence.

## JVM and Scala requirements

Current build targets Scala 2.13.12 through `sbt`.

Recommended local toolchain:

- JDK 17;
- sbt 1.9.9, set in `project/build.properties`.

Compile/test with:

```bash
cd SCALE
sbt test
```

## Repository structure

```text
SCALE/
├── data/
│   ├── astra_entities.json        ASTRA compatibility payload
│   ├── entities.json              Entity fixture
│   └── environment.json           Markov environment fixture
├── src/
│   ├── main/scala/
│   │   ├── DiceEngine.scala
│   │   ├── DiceParser.scala
│   │   ├── EntityManager.scala
│   │   ├── EntropyFusionFilter.scala
│   │   ├── ExpectedValue.scala
│   │   ├── KarmaController.scala
│   │   ├── Main.scala
│   │   ├── MarkovEngine.scala
│   │   ├── Models.scala
│   │   ├── StateManager.scala
│   │   └── TelemetryVisualizer.scala
│   └── test/scala/
│       └── DiceEngineTest.scala
├── build.sbt
├── CHANGELOG.md
├── VERSION
└── README.md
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
```

Run the tests with:

```bash
sbt test
```

## Tests and CI

`src/test/scala/DiceEngineTest.scala` is a ScalaTest suite covering parser/evaluator behavior, keep-high logic, limits, uniformity of the default dice, exact expected values, environment validation, bounded entropy fusion, and the PI controller.

`.github/workflows/scale.yml` configures JDK 17/sbt, and runs the tests.

## Important modeling assumptions

- The scalar Kalman fusion is an experimental variance-reduction/fusion mechanism and is not intended to preserve a uniform cryptographic roll distribution.
- The karma controller is PI only; no derivative feedback is implemented.
- Dice/parser tests validate logic and bounds, not statistical certification of every distribution.
- Markov transitions are determined by the configured JSON states/thresholds and dice behavior rather than a domain-calibrated stochastic process model.
- SCALE is an experimental stochastic/game-system framework, not a cryptographic randomness service or safety-critical probabilistic engine.
