name := "SCALE"

version := "1.0.0"

scalaVersion := "2.13.12"

scalacOptions ++= Seq("-deprecation", "-feature", "-unchecked", "-Xlint", "-Werror")

libraryDependencies ++= Seq(
  "org.scalatest" %% "scalatest" % "3.2.17" % Test,
  "org.scala-lang.modules" %% "scala-parser-combinators" % "2.3.0",
  "com.lihaoyi" %% "upickle" % "3.1.0"
)

// The same folders as the other projects of the repository
Compile / scalaSource := baseDirectory.value / "src"
Test / scalaSource := baseDirectory.value / "tests"

// The dice and the session are shared objects, so the suites run one by one.
Test / parallelExecution := false
