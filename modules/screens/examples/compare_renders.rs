//! Pixel comparison for exported compositions, plus optional normalized previews.
use anyhow::{Result, ensure};
use image::{
    GenericImageView,
    imageops::{self, FilterType},
};
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    ensure!(
        args.len() >= 3,
        "Usage: compare_renders reference.png native.png [output-prefix]"
    );
    let reference = image::open(&args[1])?.into_rgb8();
    let native = image::open(&args[2])?.into_rgb8();
    ensure!(
        reference.dimensions() == native.dimensions(),
        "Different dimensions"
    );
    let (w, h) = reference.dimensions();
    for (name, x, y, cw, ch) in [
        ("all", 0, 0, w, h),
        ("text", 0, 0, w, h / 5),
        ("device", 0, h / 4, w, h * 3 / 4),
    ] {
        let a = reference.view(x, y, cw, ch);
        let b = native.view(x, y, cw, ch);
        let error = a
            .pixels()
            .zip(b.pixels())
            .map(|((_, _, a), (_, _, b))| (0..3).map(|c| a[c].abs_diff(b[c]) as f64).sum::<f64>())
            .sum::<f64>()
            / (cw as f64 * ch as f64 * 3.);
        println!("{name}: mean absolute RGB error {error:.3}/255");
    }
    for (name, bitmap) in [("reference", &reference), ("native", &native)] {
        let mut start = None;
        let mut xmin = w;
        let mut xmax = 0;
        for y in 0..h / 5 {
            let xs: Vec<_> = (0..w)
                .filter(|x| {
                    let p = bitmap.get_pixel(*x, y);
                    p.0.iter().all(|c| *c > 210)
                })
                .collect();
            if xs.len() > 4 {
                start.get_or_insert(y);
                xmin = xmin.min(xs[0]);
                xmax = xmax.max(*xs.last().unwrap());
            } else if let Some(top) = start.take() {
                println!(
                    "{name} text: [{xmin}, {top}, {}, {}]",
                    xmax - xmin + 1,
                    y - top
                );
                xmin = w;
                xmax = 0;
            }
        }
    }
    if let Some(prefix) = args.get(3) {
        let sh = 900;
        let sw = w * sh / h;
        imageops::resize(&reference, sw, sh, FilterType::Lanczos3)
            .save(format!("{prefix}-reference.png"))?;
        imageops::resize(&native, sw, sh, FilterType::Lanczos3)
            .save(format!("{prefix}-native.png"))?;
    }
    Ok(())
}
