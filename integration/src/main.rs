//! Command line for the NEXUS adapters.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::str::FromStr;

use nexus_integration::adapters;
use nexus_integration::contracts::{self, Result};
use nexus_integration::{link, record};
use serde_json::Value;

const USAGE: &str = "usage: nexus-adapters COMMAND ARGUMENTS

commands:
  validate CONTRACT...
  apply-scale-event TACTICAL EVENT OUTPUT
  beam-from-tactical TACTICAL OUTPUT [--frequency-hz HZ] [--python PROGRAM]
  build-aegis-case POLICY OUTPUT [--tactical FILE] [--communication FILE]
      needs at least one of the two files
  build-levi-request STELLAR OUTPUT [--origin INDEX] [--target INDEX]
      [--communication FILE] [--minimum-gain GAIN]
  eden-export-state METRICS_CSV OUTPUT
  eden-initialization-to-config INITIALIZATION OUTPUT [--generations N] [--seed N]
  ethos-export-profile RESULTS_DIR REFERENCE TARGET OUTPUT
  ethos-to-eden PROFILE POLICY OUTPUT [--population-size N]
  levi-transfer-request REQUEST GEOMETRY_POLICY OUTPUT
  link POLICY INPUT OUTPUT [--seed N]
      moves values from the output of one project to the input of another
  record PROJECT RUN_DIRECTORY FILE...
      writes a run record that ATLAS reads without HERMES
  scale-rolls-to-event ROLLS POLICY OUTPUT [--event-id ID]
  spartan-snapshot SNAPSHOT OUTPUT [--pointing POLICY]
  stellar-to-gaia-csv STELLAR OUTPUT
  tactical-to-spartan-import TACTICAL OUTPUT";

const TACTICAL: &str = "nexus.tactical_state.v1";
const COMMUNICATION: &str = "nexus.communication_state.v1";
const STELLAR: &str = "nexus.stellar_system.v1";

struct Arguments {
    positional: Vec<String>,
    options: Vec<(String, String)>,
}

impl Arguments {
    fn parse(raw: &[String]) -> Result<Self> {
        let mut parsed = Self {
            positional: Vec::new(),
            options: Vec::new(),
        };
        let mut raw = raw.iter();
        while let Some(item) = raw.next() {
            if let Some(name) = item.strip_prefix("--") {
                if parsed.options.iter().any(|(known, _)| known == name) {
                    return Err(format!("option --{name} appears twice"));
                }
                let value = raw
                    .next()
                    .ok_or_else(|| format!("option --{name} needs a value"))?;
                parsed.options.push((name.into(), value.clone()));
            } else {
                parsed.positional.push(item.clone());
            }
        }
        Ok(parsed)
    }

    fn option<T: FromStr>(&mut self, name: &str) -> Result<Option<T>> {
        let Some(index) = self.options.iter().position(|(known, _)| known == name) else {
            return Ok(None);
        };
        let (_, value) = self.options.remove(index);
        value
            .parse()
            .map(Some)
            .map_err(|_| format!("invalid value for --{name}: {value:?}"))
    }

    /// Optional contract file given as `--name FILE`.
    fn contract(&mut self, name: &str, schema: &str) -> Result<Option<Value>> {
        self.option::<PathBuf>(name)?
            .map(|path| contracts::load(&path, schema))
            .transpose()
    }

    fn take<const N: usize>(&self) -> Result<[&Path; N]> {
        if let Some((name, _)) = self.options.first() {
            return Err(format!("unknown option --{name}\n\n{USAGE}"));
        }
        let paths: Vec<&Path> = self.positional.iter().map(Path::new).collect();
        paths.try_into().map_err(|given: Vec<&Path>| {
            format!("expected {N} arguments, got {}\n\n{USAGE}", given.len())
        })
    }
}

fn run(raw: &[String]) -> Result<()> {
    let (command, rest) = raw.split_first().ok_or(USAGE)?;
    let mut arguments = Arguments::parse(rest)?;
    let output = match command.as_str() {
        "validate" => {
            if arguments.positional.is_empty() || !arguments.options.is_empty() {
                return Err(USAGE.into());
            }
            for name in &arguments.positional {
                contracts::validate(&contracts::read_json(Path::new(name))?)
                    .map_err(|error| format!("{name}: {error}"))?;
                println!("[OK] {name}");
            }
            return Ok(());
        }
        "apply-scale-event" => {
            let [tactical, event, output] = arguments.take()?;
            let result = adapters::apply_scale_event(
                &contracts::load(tactical, TACTICAL)?,
                &contracts::load(event, "nexus.stochastic_event.v1")?,
            )?;
            contracts::write(output, &result)?;
            output
        }
        "beam-from-tactical" => {
            let frequency = arguments.option("frequency-hz")?.unwrap_or(1.0e9);
            let python: String = arguments
                .option("python")?
                .unwrap_or_else(|| adapters::PYTHON.into());
            let [tactical, output] = arguments.take()?;
            let state = contracts::load(tactical, TACTICAL)?;
            contracts::write(
                output,
                &adapters::beam_from_tactical(&state, frequency, &python)?,
            )?;
            output
        }
        "build-aegis-case" => {
            let tactical = arguments.contract("tactical", TACTICAL)?;
            let communication = arguments.contract("communication", COMMUNICATION)?;
            let [policy, output] = arguments.take()?;
            let case = adapters::build_aegis_case(
                tactical.as_ref(),
                communication.as_ref(),
                &contracts::read_json(policy)?,
            )?;
            contracts::write_text(output, &case)?;
            output
        }
        "build-levi-request" => {
            let origin = arguments.option("origin")?.unwrap_or(0);
            let target = arguments.option("target")?.unwrap_or(1);
            let gain = arguments
                .option("minimum-gain")?
                .unwrap_or(adapters::NOMINAL_GAIN);
            let communication = arguments.contract("communication", COMMUNICATION)?;
            let [stellar, output] = arguments.take()?;
            let request = adapters::build_levi_request(
                &contracts::load(stellar, STELLAR)?,
                communication.as_ref(),
                origin,
                target,
                gain,
            )?;
            contracts::write(output, &request)?;
            output
        }
        "eden-export-state" => {
            let [metrics, output] = arguments.take()?;
            contracts::write(output, &adapters::eden_export_state(metrics)?)?;
            output
        }
        "eden-initialization-to-config" => {
            let generations = arguments.option("generations")?.unwrap_or(500);
            let seed = arguments.option("seed")?.unwrap_or(42);
            let [initialization, output] = arguments.take()?;
            let value = contracts::load(initialization, "nexus.eden_initialization.v1")?;
            let config = adapters::eden_initialization_to_config(&value, generations, seed)?;
            contracts::write_text(output, &config)?;
            output
        }
        "ethos-export-profile" => {
            let [results, reference, target, output] = arguments.take()?;
            let group = |path: &Path| path.to_string_lossy().into_owned();
            let profile =
                adapters::ethos_export_profile(results, &group(reference), &group(target))?;
            contracts::write(output, &profile)?;
            output
        }
        "ethos-to-eden" => {
            let population = arguments.option("population-size")?.unwrap_or(500);
            let [profile, policy, output] = arguments.take()?;
            let value = contracts::load(profile, "nexus.semantic_culture_profile.v1")?;
            let policy = contracts::read_json(policy)?;
            contracts::write(
                output,
                &adapters::ethos_to_eden(&value, &policy, population)?,
            )?;
            output
        }
        "spartan-snapshot" => {
            let pointing: Option<String> = arguments.option("pointing")?;
            let pointing = pointing
                .map(|path| contracts::read_json(Path::new(&path)))
                .transpose()?;
            let [snapshot, output] = arguments.take()?;
            let state =
                adapters::spartan_snapshot(&contracts::read_text(snapshot)?, pointing.as_ref())?;
            contracts::write(output, &state)?;
            output
        }
        "levi-transfer-request" => {
            let [request, policy, output] = arguments.take()?;
            let transfer = adapters::levi_transfer_request(
                &contracts::load(request, "nexus.trajectory_request.v1")?,
                &contracts::read_json(policy)?,
            )?;
            contracts::write_text(output, &format!("{transfer:#}\n"))?;
            output
        }
        "link" => {
            let seed = arguments.option("seed")?;
            let [policy, input, output] = arguments.take()?;
            let linked = link::link(&contracts::read_json(policy)?, input, seed)
                .map_err(|error| format!("{}: {error}", policy.display()))?;
            contracts::write_text(output, &linked.text)?;
            for value in &linked.moved {
                println!(
                    "{} {} -> {} {}{}",
                    value.source,
                    value.read,
                    value.target,
                    value.written,
                    if value.limited { " (limited)" } else { "" }
                );
            }
            output
        }
        "record" => {
            if arguments.positional.len() < 3 || !arguments.options.is_empty() {
                return Err(USAGE.into());
            }
            let files: Vec<PathBuf> = arguments.positional[2..].iter().map(Into::into).collect();
            let run = Path::new(&arguments.positional[1]);
            record::record(&arguments.positional[0], run, &files)?;
            run
        }
        "scale-rolls-to-event" => {
            let event_id: Option<String> = arguments.option("event-id")?;
            let [rolls, policy, output] = arguments.take()?;
            let event = adapters::scale_rolls_to_event(
                &contracts::read_json(rolls)?,
                &contracts::read_json(policy)?,
                event_id.as_deref(),
            )?;
            contracts::write(output, &event)?;
            output
        }
        "tactical-to-spartan-import" => {
            let [tactical, output] = arguments.take()?;
            let queue =
                adapters::tactical_to_spartan_import(&contracts::load(tactical, TACTICAL)?)?;
            contracts::write_text(output, &queue)?;
            output
        }
        "stellar-to-gaia-csv" => {
            let [stellar, output] = arguments.take()?;
            let table = adapters::stellar_to_gaia_csv(&contracts::load(stellar, STELLAR)?)?;
            contracts::write_text(output, &table)?;
            output
        }
        "help" | "-h" | "--help" => {
            println!("{USAGE}");
            return Ok(());
        }
        other => return Err(format!("unknown command {other:?}\n\n{USAGE}")),
    };
    println!("{}", output.display());
    Ok(())
}

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    match run(&raw) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
