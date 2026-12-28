use std::env;
use std::path::Path;
use std::process::{Command, ExitCode};

mod shards;

const DEFAULT_RELEASE_FEATURES: &str = "sound,gui,client-retail";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("release") => release(args.next().as_deref(), args.collect()),
        Some("test-shards") => match args.next() {
            None => write_test_shards(),
            Some(argument) => Err(format!("unknown argument: {argument}\n{USAGE}")),
        },
        Some("--help" | "-h") => {
            println!("{USAGE}");
            Ok(())
        }
        Some(command) => Err(format!("unknown xtask command: {command}\n{USAGE}")),
        None => Err(USAGE.to_string()),
    }
}

fn write_test_shards() -> Result<(), String> {
    let root = Path::new(env!("WOW_UI_SIM_TEST_SOURCE_ROOT"));
    let plan = shards::plan(root);
    plan.write(root)
        .map_err(|error| format!("failed to write the integration targets: {error}"))?;
    println!("new modules: {:?}", plan.unlisted);
    Ok(())
}

fn release(platform: Option<&str>, extra_cargo_args: Vec<String>) -> Result<(), String> {
    let target = release_target(platform)?;
    let features = release_features();

    let mut command = Command::new("cargo");
    command.args([
        "build",
        "--release",
        "--no-default-features",
        "--features",
        &features,
        "--features",
        "tools",
        "--target",
        target,
        "--bin",
        "wow-sim",
        "--bin",
        "wow-cli",
    ]);
    command.args(extra_cargo_args);

    println!("running: {command:?}");
    let status = command
        .status()
        .map_err(|error| format!("failed to start cargo build: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "release build failed for target {target}: {status}"
        ))
    }
}

fn release_target(platform: Option<&str>) -> Result<&'static str, String> {
    let target = match platform {
        Some("windows") | Some("win") => "x86_64-pc-windows-msvc",
        Some("linux") => "x86_64-unknown-linux-gnu",
        Some("macos") | Some("mac") => "aarch64-apple-darwin",
        Some("current") | None => current_target()?,
        Some(platform) => return Err(format!("unknown release platform: {platform}\n{USAGE}")),
    };
    Ok(target)
}

fn release_features() -> String {
    env::var("WOW_UI_SIM_RELEASE_FEATURES").unwrap_or_else(|_| DEFAULT_RELEASE_FEATURES.into())
}

fn current_target() -> Result<&'static str, String> {
    if cfg!(target_os = "windows") {
        Ok("x86_64-pc-windows-msvc")
    } else if cfg!(target_os = "linux") {
        Ok("x86_64-unknown-linux-gnu")
    } else if cfg!(target_os = "macos") {
        Ok("aarch64-apple-darwin")
    } else {
        Err("current platform is not supported for release builds".to_string())
    }
}

const USAGE: &str = "\
usage:
  cargo xtask release [current|windows|linux|macos] [cargo build args...]
  cargo xtask test-shards      write the modules of each integration test target
  cargo release-current [cargo build args...]
  cargo release-windows [cargo build args...]
  cargo release-linux [cargo build args...]
  cargo release-macos [cargo build args...]";
