//! Derive ICO, macOS iconset, Linux hicolor icons, and a .desktop template.
use std::path::PathBuf;
use std::process::ExitCode;

use bevy_kit_window::{DecodedIcon, PackageIcons, package_app_icons};

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    let mut source = None;
    let mut out_dir = PathBuf::from("packaging/icons");
    let mut app_id = None;
    let mut app_name = None;
    let mut exec = None;
    let mut compile_icns = false;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--source" => {
                source = Some(require_value(&args, &mut index, "--source")?);
            }
            "--out-dir" => {
                out_dir = PathBuf::from(require_value(&args, &mut index, "--out-dir")?);
            }
            "--app-id" => {
                app_id = Some(require_value(&args, &mut index, "--app-id")?);
            }
            "--app-name" => {
                app_name = Some(require_value(&args, &mut index, "--app-name")?);
            }
            "--exec" => {
                exec = Some(require_value(&args, &mut index, "--exec")?);
            }
            "--compile-icns" => {
                compile_icns = true;
                index += 1;
            }
            "--help" | "-h" => {
                print_usage();
                return Ok(());
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }

    let source = source.ok_or("missing --source")?;
    let app_id = app_id.ok_or("missing --app-id")?;
    let app_name = app_name.unwrap_or_else(|| app_id.clone());
    let exec = exec.unwrap_or_else(|| app_id.clone());
    let decoded = DecodedIcon::from_path(&source).map_err(|error| error.to_string())?;
    let meta = PackageIcons::new(app_id, app_name, exec);
    match package_app_icons(&decoded, &out_dir, &meta, compile_icns) {
        Ok(packaged) => {
            println!("Wrote {}", packaged.ico.display());
            println!("Wrote iconset {}", packaged.iconset_dir.display());
            println!("Wrote Linux icons under {}", packaged.linux_dir.display());
            println!("Wrote {}", packaged.desktop.display());
            println!("Wrote {}", packaged.resource_script.display());
            if let Some(icns) = packaged.icns {
                println!("Wrote {}", icns.display());
            } else if compile_icns {
                return Err("requested --compile-icns, but no .icns file was produced".into());
            } else {
                println!(
                    "Skipped .icns compilation (pass --compile-icns on macOS with iconutil to build it)"
                );
            }
            Ok(())
        }
        Err(error) => Err(error.to_string()),
    }
}

fn require_value(args: &[String], index: &mut usize, flag: &str) -> Result<String, String> {
    let value = args
        .get(*index + 1)
        .cloned()
        .ok_or_else(|| format!("{flag} requires a value"))?;
    *index += 2;
    Ok(value)
}

fn print_usage() {
    println!(
        "Package desktop icons from a square RGB or RGBA PNG master.\n\
         \n\
         Usage:\n\
           package_app_icons --source AppIcon.png --out-dir packaging/icons \\\n\
             --app-id com.example.game --app-name \"Game Name\" --exec game-bin\n\
         \n\
         Options:\n\
           --compile-icns   Run iconutil (macOS only) to write AppIcon.icns\n\
         \n\
         Git LFS pointers are rejected. This tool does not embed a Windows PE\n\
         resource; compile the generated app.rc with embed-resource in the\n\
         product build.rs. It also does not sign or notarize a macOS .app."
    );
}
