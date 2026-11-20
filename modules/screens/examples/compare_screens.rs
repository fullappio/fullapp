//! Compare real browser/native screenshots at CSS-pixel resolution.
use anyhow::{Context, Result, ensure};
use image::imageops::FilterType;
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    if args.get(1).is_some_and(|s| s == "--normalize") {
        ensure!(
            args.len() == 4,
            "Usage: compare_screens --normalize reference.png output.png"
        );
        image::open(&args[2])?
            .resize_exact(1440, 900, FilterType::Lanczos3)
            .save(&args[3])?;
        return Ok(());
    }
    if args.get(1).is_some_and(|s| s == "--normalize-all") {
        for entry in std::fs::read_dir(&args[2])? {
            let path = entry?.path();
            if path.extension().is_none_or(|s| s != "png") {
                continue;
            }
            let image = image::open(&path)?;
            if image.width() == 2880 && image.height() == 1800 {
                image
                    .resize_exact(1440, 900, FilterType::Lanczos3)
                    .save(path.with_file_name(format!(
                        "{}-css.png",
                        path.file_stem().unwrap().to_string_lossy()
                    )))?;
            }
        }
        return Ok(());
    }
    ensure!(
        args.len() >= 3,
        "Usage: compare_screens reference.png native.png [--assert-shell]"
    );
    let read = |path: &str| -> Result<_> {
        Ok(image::open(path)
            .with_context(|| path.to_owned())?
            .resize_exact(1440, 900, FilterType::Lanczos3)
            .into_rgb8())
    };
    let reference = read(&args[1])?;
    let native = read(&args[2])?;
    let mae = reference
        .pixels()
        .zip(native.pixels())
        .map(|(a, b)| {
            (0..3)
                .map(|i| (a[i] as f64 - b[i] as f64).abs())
                .sum::<f64>()
        })
        .sum::<f64>()
        / (1440. * 900. * 3.);
    println!("Mean absolute RGB difference: {mae:.3}/255");
    let mut failed = vec![];
    for (name, x, y) in [
        ("left sidebar", 8, 300),
        ("canvas area", 350, 40),
        ("right sidebar", 1430, 800),
        ("preview gradient", 710, 600),
        ("preview top", 710, 105),
        ("header background", 15, 15),
    ] {
        let a = reference.get_pixel(x, y);
        let b = native.get_pixel(x, y);
        let error = (0..3)
            .map(|i| (a[i] as i16 - b[i] as i16).unsigned_abs())
            .max()
            .unwrap();
        println!(
            "{name}: reference={:?} native={:?} max_error={error}",
            a.0, b.0
        );
        if error > 4 {
            failed.push(name)
        }
    }
    if args.iter().any(|s| s == "--assert-shell") {
        ensure!(
            failed.is_empty(),
            "Visual shell mismatch: {}",
            failed.join(", ")
        )
    }
    Ok(())
}
