//! sigma-build — SigmaOS reproducible build system CLI
#![forbid(unsafe_code)]
//! Drives `sigmaos_build_system::BuildSystem` from a TOML build manifest.

use sigmaos_build_system::BuildSystem;
use std::env;
use std::path::PathBuf;
use std::process::exit;
use tracing_subscriber::EnvFilter;

fn usage() -> ! {
    eprintln!("usage: sigma-build --manifest <path.toml> <command> [--json]");
    eprintln!("commands:");
    eprintln!("  info      show manifest summary");
    eprintln!("  build     build all packages in the manifest");
    eprintln!("  verify    verify the build without rebuilding");
    eprintln!("  clean     remove build/ and target/ directories");
    exit(2);
}

fn main() {
    let filter = EnvFilter::try_from_env("SIGMAOS_LOG").unwrap_or_else(|_| EnvFilter::new("warn"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() < 3 || args[0] != "--manifest" {
        usage();
    }
    let manifest_path = PathBuf::from(&args[1]);
    let command = args[2].as_str();
    let json_output = args.get(3).map(|s| s.as_str()) == Some("--json");

    let manifest = match BuildSystem::load_manifest(&manifest_path) {
        Ok(m) => m,
        Err(e) => {
            eprintln!(
                "sigma-build: cannot load manifest {}: {e}",
                manifest_path.display()
            );
            exit(1);
        }
    };

    // Determine root from manifest file's parent directory
    let manifest_root = manifest_path
        .canonicalize()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));

    let sys = match BuildSystem::new_with_root(manifest, manifest_root) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("sigma-build: {e}");
            exit(1);
        }
    };

    let result: Result<(), String> = (|| {
        match command {
            "info" => {
                let m = sys.get_manifest();
                if json_output {
                    let json = serde_json::to_string_pretty(m).map_err(|e| e.to_string())?;
                    println!("{json}");
                } else {
                    println!("name: {}", m.name);
                    println!("version: {}", m.version);
                    println!("description: {}", m.description);
                    println!("packages: {}", m.packages.len());
                    for p in &m.packages {
                        println!("  - {p}");
                    }
                    println!(
                        "options: parallel={} clean={} verbose={} reproducible={}",
                        m.build_options.parallel,
                        m.build_options.clean,
                        m.build_options.verbose,
                        m.build_options.reproducible
                    );
                }
            }
            "build" => match sys.build() {
                Ok(r) => {
                    if json_output {
                        let json = serde_json::to_string_pretty(&r).map_err(|e| e.to_string())?;
                        println!("{json}");
                    } else {
                        println!("built {} package(s)", r.packages.len());
                        println!(
                            "verification: {}",
                            if r.verification.valid {
                                "valid"
                            } else {
                                "FAILED"
                            }
                        );
                        for e in &r.verification.errors {
                            eprintln!("  error: {e}");
                        }
                    }
                    if !r.verification.valid {
                        return Err("build verification failed".into());
                    }
                }
                Err(e) => return Err(e.to_string()),
            },
            "verify" => match sys.verify() {
                Ok(true) => println!("build verification: valid"),
                Ok(false) => return Err("build verification failed".into()),
                Err(e) => return Err(e.to_string()),
            },
            "clean" => {
                sys.clean().map_err(|e| e.to_string())?;
                println!("cleaned build artifacts");
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();

    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigma-build: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
