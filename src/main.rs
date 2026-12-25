#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! SigmaOS live-USB, snapshot & boot-repair utility CLI (`sigmaos-mx-tools`).

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use sigmaos_mx_tools_lib::{plan_boot_repair, plan_snapshot, BootRepairMode, MxToolsError};

fn print_usage() {
    println!(
        "sigmaos-mx-tools — SigmaOS live-USB, snapshot & boot-repair utility suite\n\
         \n\
         USAGE:\n\
         \tsigmaos-mx-tools [--json] [--dry-run|--apply] <COMMAND> [OPTIONS]\n\
         \n\
         COMMANDS:\n\
         \tboot-repair --device </dev/vda> [--root </mnt/target>] [--mode <uefi|bios|config>] [--out <path>]\n\
         \tsnapshot --source </> --out <snapshot.iso> [--suite <trixie>] [--comp <zstd|xz>]\n\
         \t--help"
    );
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

fn flag_value(args: &[String], flag: &str) -> Option<String> {
    let mut i = 0;
    while i + 1 < args.len() {
        if args[i] == flag {
            return Some(args[i + 1].clone());
        }
        i += 1;
    }
    None
}

fn run(args: &[String]) -> Result<String, MxToolsError> {
    let mut json_mode = false;
    let mut dry_run = true;
    let mut pos: Vec<String> = Vec::new();

    for a in args {
        match a.as_str() {
            "--json" => json_mode = true,
            "--dry-run" => dry_run = true,
            "--apply" => dry_run = false,
            "-h" | "--help" => {
                print_usage();
                return Ok(String::new());
            }
            _ => pos.push(a.clone()),
        }
    }

    if pos.is_empty() {
        print_usage();
        return Ok(String::new());
    }

    let cmd = pos[0].as_str();
    let rest = &pos[1..];

    match cmd {
        "boot-repair" => {
            let dev = flag_value(rest, "--device")
                .ok_or_else(|| MxToolsError::Validation("missing --device".into()))?;
            let root = PathBuf::from(flag_value(rest, "--root").unwrap_or_else(|| "/".into()));
            let mode = BootRepairMode::parse(
                &flag_value(rest, "--mode").unwrap_or_else(|| "uefi".into()),
            )?;
            let out = flag_value(rest, "--out").map(PathBuf::from);
            let steps = plan_boot_repair(&dev, &root, mode, out.as_deref(), dry_run)?;
            if json_mode {
                Ok(format!(
                    "{{\"status\":\"ok\",\"mode\":\"{}\",\"dry_run\":{},\"steps\":{}}}",
                    mode.as_str(),
                    dry_run,
                    steps.len()
                ))
            } else {
                Ok(steps.join("\n"))
            }
        }
        "snapshot" => {
            let src = PathBuf::from(flag_value(rest, "--source").unwrap_or_else(|| "/".into()));
            let out = PathBuf::from(
                flag_value(rest, "--out")
                    .ok_or_else(|| MxToolsError::Validation("missing --out".into()))?,
            );
            let suite = flag_value(rest, "--suite").unwrap_or_else(|| "trixie".into());
            let comp = flag_value(rest, "--comp").unwrap_or_else(|| "zstd".into());
            let plan = plan_snapshot(&src, &out, &suite, &comp, dry_run)?;
            if json_mode {
                Ok(format!(
                    "{{\"status\":\"ok\",\"suite\":\"{}\",\"compression\":\"{}\",\"output\":\"{}\",\"dry_run\":{},\"steps\":{}}}",
                    json_escape(&plan.suite),
                    json_escape(&plan.compression),
                    json_escape(&plan.output_iso),
                    plan.dry_run,
                    plan.steps.len()
                ))
            } else {
                Ok(format!(
                    "snapshot plan ({}, {}, dry_run={}):\n{}",
                    plan.suite,
                    plan.compression,
                    plan.dry_run,
                    plan.steps.join("\n")
                ))
            }
        }
        other => Err(MxToolsError::Validation(format!(
            "unknown subcommand '{other}'"
        ))),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(out) => {
            if !out.is_empty() {
                println!("{out}");
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}
