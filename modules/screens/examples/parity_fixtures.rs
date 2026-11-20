//! Reproducible inputs for browser/native visual comparison (no user data).
use appscreen::{model::*, render, storage};
fn main() -> anyhow::Result<()> {
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "artifacts/parity".into());
    let dir = std::path::Path::new(&dir);
    std::fs::create_dir_all(dir)?;
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="1080" height="2340"><rect width="1080" height="2340" fill="#f5f5f7"/><rect width="1080" height="200" fill="#161b29"/><circle cx="110" cy="100" r="46" fill="#0a84ff"/><rect x="210" y="64" width="650" height="26" rx="13" fill="#ffffff"/><rect x="210" y="116" width="400" height="18" rx="9" fill="#a1a1a6"/><rect x="60" y="270" width="960" height="500" rx="32" fill="#667eea"/><circle cx="540" cy="520" r="160" fill="#ffffff"/><path d="M500 430 L500 610 L650 520Z" fill="#764ba2"/><rect x="60" y="840" width="440" height="520" rx="32" fill="#ff9f0a"/><rect x="550" y="840" width="470" height="520" rx="32" fill="#30d158"/><rect x="60" y="1430" width="960" height="280" rx="32" fill="#ffffff"/><rect x="100" y="1490" width="700" height="26" rx="13" fill="#1d1d1f"/><rect x="100" y="1550" width="860" height="22" rx="11" fill="#d2d2d7"/><rect x="100" y="1600" width="560" height="22" rx="11" fill="#d2d2d7"/><rect x="60" y="1780" width="960" height="280" rx="32" fill="#ff453a"/><rect y="2180" width="1080" height="160" fill="#161b29"/><circle cx="180" cy="2260" r="32" fill="#0a84ff"/><circle cx="540" cy="2260" r="32" fill="#a1a1a6"/><circle cx="900" cy="2260" r="32" fill="#a1a1a6"/></svg>"##;
    let image = render::svg(svg.as_bytes(), 2340)?;
    let bytes = render::png_bytes(&image)?;
    std::fs::write(dir.join("fixture-image.png"), &bytes)?;
    let mut p: Project = if dir.join("reference-project.json").exists() {
        serde_json::from_slice(&std::fs::read(dir.join("reference-project.json"))?)?
    } else {
        let mut p = Project::default();
        p.add_blank();
        p
    };
    let s = p.current_mut().unwrap();
    s.id = "parity-screen".into();
    s.name = "Reference image".into();
    s.device_type = "iphone".into();
    s.localized_images.insert(
        "en".into(),
        Asset {
            name: "reference-en.png".into(),
            src: storage::data_url(&bytes, "image/png"),
        },
    );
    s.text
        .headlines
        .insert("en".into(), "Parité visuelle\nMême composition".into());
    s.text
        .subheadlines
        .insert("en".into(), "Comparer les deux versions".into());
    s.text.subheadline_enabled = true;
    s.text.headline_font = "Arial, sans-serif".into();
    s.text.subheadline_font = "Arial, sans-serif".into();
    s.text.headline_size = 90.;
    s.text.subheadline_size = 44.;
    s.text.offset_y = 7.;
    s.screenshot.y = 78.;
    s.screenshot.scale = 66.;
    for scene in [
        "2d",
        "bottom",
        "elements",
        "popouts",
        "3d-iphone",
        "3d-samsung",
        "background-image",
    ] {
        let mut p = p.clone();
        let s = p.current_mut().unwrap();
        match scene {
            "bottom" => {
                s.text.position = "bottom".into();
                s.text.offset_y = 12.;
                s.screenshot.y = 15.;
                s.screenshot.scale = 60.;
            }
            "elements" => {
                s.elements.push(Element {
                    name: "Text".into(),
                    text: "4.9 / 5".into(),
                    texts: std::collections::BTreeMap::from([("en".into(), "4.9 / 5".into())]),
                    font: "Arial, sans-serif".into(),
                    font_size: 70.,
                    width: 45.,
                    x: 50.,
                    y: 88.,
                    frame: "laurel-detailed-star".into(),
                    ..Default::default()
                });
            }
            "popouts" => s.popouts.push(Popout::default()),
            "3d-iphone" | "3d-samsung" => {
                s.screenshot.use_3d = true;
                s.screenshot.device_3d = if scene == "3d-samsung" {
                    "samsung"
                } else {
                    "iphone"
                }
                .into();
                s.screenshot.rotation_3d = Rotation {
                    x: 10.,
                    y: -18.,
                    z: -5.,
                };
            }
            "background-image" => {
                s.background.kind = "image".into();
                s.background.image_src = s.localized_images.get("en").map(|a| a.src.clone());
                s.background.image_blur = 12.;
                s.background.overlay_opacity = 35.;
            }
            _ => {}
        }
        std::fs::write(
            dir.join(format!("fixture-{scene}.json")),
            serde_json::to_vec(&p)?,
        )?;
        for (tab, label) in [
            ("Background", "background"),
            ("Device", "device"),
            ("Text", "text"),
            ("Elements", "elements"),
            ("Popouts", "popouts"),
        ] {
            let folder = dir.join(format!("native-{scene}-{label}"));
            std::fs::create_dir_all(&folder)?;
            let w = Workspace {
                projects: vec![p.clone()],
                settings: Settings {
                    theme: "dark".into(),
                    tab: tab.into(),
                    ..Default::default()
                },
                ..Default::default()
            };
            std::fs::write(folder.join("workspace.json"), serde_json::to_vec(&w)?)?;
        }
    }
    Ok(())
}
