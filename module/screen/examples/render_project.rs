//! Render a saved comparison scene without starting the editor.
fn main() -> anyhow::Result<()> {
    let args: Vec<_> = std::env::args().collect();
    anyhow::ensure!(
        args.len() >= 3,
        "Usage: render_project project.json output.png [max-side]"
    );
    let project: fullapp_screen::model::Project =
        serde_json::from_slice(&std::fs::read(&args[1])?)?;
    fullapp_screen::render::Renderer::default()
        .render(
            &project,
            0,
            &project.current_language,
            args.get(3).map(|s| s.parse()).transpose()?,
        )?
        .save(&args[2])?;
    Ok(())
}
