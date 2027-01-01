use nexus_tools::{
    compatibility, isolation, package, preflight, repository_root, Result, PROJECTS,
};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage: nexus-tools COMMAND

  preflight                                 check the structure of the repository
  package PROJECT|all [--historical VERSION]
                                            build release ZIPs, or print a preserved one
  check-isolation [ZIP ...]                 check release ZIPs, by default every built one
  check-hermes-atlas --hermes PATH --atlas PATH
                                            run both executables together";

fn run(arguments: &[String]) -> Result<()> {
    let root = repository_root();
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["preflight"] => {
            let versions = preflight::run(&root)?;
            println!("[OK] NEXUS structural preflight passed");
            for (project, version) in versions {
                println!("  {project:<8} {version}");
            }
        }
        ["package", "all"] => {
            for project in PROJECTS {
                println!("{}", package::build(&root, project)?.display());
            }
        }
        ["package", project] => println!("{}", package::build(&root, project)?.display()),
        ["package", project, "--historical", version] => {
            println!(
                "{}",
                package::historical(&root, project, version)?.display()
            );
        }
        ["check-isolation", archives @ ..] => {
            let archives: Vec<PathBuf> = if archives.is_empty() {
                isolation::built_archives(&root)?
            } else {
                archives.iter().map(PathBuf::from).collect()
            };
            for archive in archives {
                isolation::check(&archive)?;
                println!("[OK] {}", archive.display());
            }
        }
        ["check-hermes-atlas", "--hermes", hermes, "--atlas", atlas] => {
            for passed in compatibility::check(&root, Path::new(hermes), Path::new(atlas))? {
                println!("[OK] {passed}");
            }
        }
        _ => return Err(USAGE.into()),
    }
    Ok(())
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match run(&arguments) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) if message == USAGE => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
        Err(message) => {
            eprintln!("[FAIL] {message}");
            ExitCode::FAILURE
        }
    }
}
