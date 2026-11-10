//! Batch normal map / light mask generator.
//!
//! ```text
//! pixel-normals [--preset object|character|terrain|architecture]
//!               [--mask] [--background RRGGBB] [--out-dir DIR] INPUT.png...
//! ```
//!
//! Writes `<stem>_n.png` (normal map) and, with `--mask`, `<stem>_m.png`
//! next to each input or into `--out-dir`. Outputs are 8-bit RGBA PNGs with
//! no colour-space chunk; load them in Bevy with `is_srgb = false`.

use bevy_kit_pixel_normals::{
    MaskParams, NormalParams, Preset, generate_light_mask, generate_normal_map,
};
use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn read_rgba(path: &Path) -> Result<(Vec<u8>, u32, u32), String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut decoder = png::Decoder::new(BufReader::new(file));
    decoder.set_transformations(
        png::Transformations::EXPAND | png::Transformations::STRIP_16 | png::Transformations::ALPHA,
    );
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let size = reader.output_buffer_size().ok_or("image too large")?;
    let mut buf = vec![0; size];
    let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
    buf.truncate(info.buffer_size());
    let rgba = match info.color_type {
        png::ColorType::Rgba => buf,
        png::ColorType::GrayscaleAlpha => buf
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[0], p[0], p[1]])
            .collect(),
        other => return Err(format!("unsupported color type after expand: {other:?}")),
    };
    Ok((rgba, info.width, info.height))
}

fn write_rgba(path: &Path, rgba: &[u8], w: u32, h: u32) -> Result<(), String> {
    let file = File::create(path).map_err(|e| e.to_string())?;
    let mut encoder = png::Encoder::new(BufWriter::new(file), w, h);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(rgba).map_err(|e| e.to_string())
}

fn parse_hex(s: &str) -> Option<[u8; 3]> {
    let s = s.trim_start_matches('#');
    if s.len() != 6 {
        return None;
    }
    let v = u32::from_str_radix(s, 16).ok()?;
    Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}

fn output(input: &Path, out_dir: Option<&Path>, suffix: &str) -> PathBuf {
    let stem = input.file_stem().unwrap_or_default().to_string_lossy();
    let dir = out_dir
        .map(Path::to_path_buf)
        .unwrap_or_else(|| input.parent().unwrap_or(Path::new(".")).to_path_buf());
    dir.join(format!("{stem}{suffix}.png"))
}

fn main() -> ExitCode {
    let mut preset = Preset::Object;
    let mut mask = false;
    let mut background = None;
    let mut out_dir = None;
    let mut inputs = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--preset" => match args.next().as_deref().and_then(Preset::from_name) {
                Some(p) => preset = p,
                None => {
                    eprintln!("--preset needs object|character|terrain|architecture");
                    return ExitCode::from(2);
                }
            },
            "--mask" => mask = true,
            "--background" => match args.next().as_deref().and_then(parse_hex) {
                Some(c) => background = Some(c),
                None => {
                    eprintln!("--background needs RRGGBB");
                    return ExitCode::from(2);
                }
            },
            "--out-dir" => out_dir = args.next().map(PathBuf::from),
            "-h" | "--help" => {
                println!(
                    "pixel-normals [--preset NAME] [--mask] [--background RRGGBB] [--out-dir DIR] INPUT.png..."
                );
                return ExitCode::SUCCESS;
            }
            _ => inputs.push(PathBuf::from(arg)),
        }
    }
    if inputs.is_empty() {
        eprintln!("no input PNGs (see --help)");
        return ExitCode::from(2);
    }
    if let Some(dir) = &out_dir
        && let Err(e) = std::fs::create_dir_all(dir)
    {
        eprintln!("{}: {e}", dir.display());
        return ExitCode::FAILURE;
    }
    let normal_params = NormalParams {
        background,
        ..NormalParams::preset(preset)
    };
    let mask_params = MaskParams {
        background,
        ..MaskParams::default()
    };
    let mut failed = false;
    for input in &inputs {
        let result = read_rgba(input).and_then(|(rgba, w, h)| {
            let n = output(input, out_dir.as_deref(), "_n");
            write_rgba(&n, &generate_normal_map(&rgba, w, h, &normal_params), w, h)?;
            println!("{} -> {}", input.display(), n.display());
            if mask {
                let m = output(input, out_dir.as_deref(), "_m");
                write_rgba(&m, &generate_light_mask(&rgba, w, h, &mask_params), w, h)?;
                println!("{} -> {}", input.display(), m.display());
            }
            Ok(())
        });
        if let Err(e) = result {
            eprintln!("{}: {e}", input.display());
            failed = true;
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
