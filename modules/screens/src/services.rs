use crate::{model::*, storage};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{io::Cursor, sync::OnceLock, time::Duration};

fn client() -> Result<reqwest::blocking::Client> {
    static CLIENT: OnceLock<reqwest::blocking::Client> = OnceLock::new();
    if let Some(client) = CLIENT.get() {
        return Ok(client.clone());
    }
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(120))
        .connect_timeout(Duration::from_secs(15))
        .user_agent(concat!("AppScreen/", env!("CARGO_PKG_VERSION")))
        .build()?;
    Ok(CLIENT.get_or_init(|| client).clone())
}

fn embedded_image(src: &str) -> Result<(&str, &str)> {
    let (prefix, data) = src.split_once(',').context("Invalid AI image")?;
    let mime = prefix
        .strip_prefix("data:")
        .and_then(|prefix| prefix.strip_suffix(";base64"))
        .filter(|mime| mime.starts_with("image/"))
        .context("Expected an embedded base64 image")?;
    Ok((mime, data))
}

fn response_json(response: reqwest::blocking::Response) -> Result<Value> {
    let status = response.status();
    let body: Value = response
        .json()
        .context("Provider returned a non-JSON response")?;
    ensure!(
        status.is_success(),
        "Provider error {status}: {}",
        body.pointer("/error/message")
            .and_then(Value::as_str)
            .unwrap_or("Request rejected")
    );
    Ok(body)
}
pub fn ask_ai(settings: &Settings, prompt: &str, images: &[String]) -> Result<Value> {
    let env = match settings.provider.as_str() {
        "anthropic" => "ANTHROPIC_API_KEY",
        "openai" => "OPENAI_API_KEY",
        "google" => "GEMINI_API_KEY",
        _ => bail!("Unknown AI provider"),
    };
    let key = if settings.api_key.is_empty() {
        std::env::var(env).unwrap_or_default()
    } else {
        settings.api_key.clone()
    };
    ensure!(!key.is_empty(), "Add an API key in Settings or set {env}");
    ensure!(!settings.model.trim().is_empty(), "Enter a model ID");
    let c = client()?;
    let response = match settings.provider.as_str() {
        "anthropic" => {
            let mut content = vec![json!({"type": "text", "text": prompt})];
            for src in images {
                let (mime, data) = embedded_image(src)?;
                content.push(json!({
                    "type": "image",
                    "source": {"type": "base64", "media_type": mime, "data": data}
                }));
            }
            c.post("https://api.anthropic.com/v1/messages")
                .header("x-api-key", &key)
                .header("anthropic-version", "2023-06-01")
                .json(&json!({
                    "model": settings.model,
                    "max_tokens": 8192,
                    "messages": [{"role": "user", "content": content}]
                }))
                .send()
        }
        "openai" => {
            let mut content = vec![json!({"type": "text", "text": prompt})];
            for src in images {
                content.push(json!({"type": "image_url", "image_url": {"url": src}}));
            }
            c.post("https://api.openai.com/v1/chat/completions")
                .bearer_auth(&key)
                .json(&json!({
                    "model": settings.model,
                    "max_completion_tokens": 8192,
                    "messages": [{"role": "user", "content": content}]
                }))
                .send()
        }
        _ => {
            let mut parts = vec![json!({"text": prompt})];
            for src in images {
                let (mime, data) = embedded_image(src)?;
                parts.push(json!({"inlineData": {"mimeType": mime, "data": data}}));
            }
            ensure!(
                settings
                    .model
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')),
                "Invalid Gemini model ID"
            );
            c.post(format!(
                "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent",
                settings.model
            ))
            .header("x-goog-api-key", &key)
            .json(&json!({
                "contents": [{"parts": parts}],
                "generationConfig": {"responseMimeType": "application/json"}
            }))
            .send()
        }
    }
    .map_err(|e| anyhow::anyhow!("Provider request failed: {}", e.without_url()))?;
    let body = response_json(response)?;
    let text = match settings.provider.as_str() {
        "anthropic" => body.get("content").and_then(Value::as_array).map(|c| {
            c.iter()
                .filter_map(|x| x.get("text").and_then(Value::as_str))
                .collect::<Vec<_>>()
                .join("\n")
        }),
        "openai" => body
            .pointer("/choices/0/message/content")
            .and_then(Value::as_str)
            .map(str::to_owned),
        _ => body
            .pointer("/candidates/0/content/parts")
            .and_then(Value::as_array)
            .map(|c| {
                c.iter()
                    .filter_map(|x| x.get("text").and_then(Value::as_str))
                    .collect::<Vec<_>>()
                    .join("\n")
            }),
    }
    .context("Provider returned no text")?;
    parse_ai_json(&text)
}

fn parse_ai_json(text: &str) -> Result<Value> {
    let start = text.find('{').context("Provider returned no JSON object")?;
    let end = text.rfind('}').context("Incomplete JSON response")?;
    let json = text.get(start..=end).context("Incomplete JSON response")?;
    serde_json::from_str(json).context("Provider returned invalid JSON")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_json_accepts_wrappers_and_rejects_malformed_responses() {
        assert_eq!(
            parse_ai_json("```json\n{\"titles\":[]}\n```").unwrap(),
            json!({"titles": []})
        );
        for text in ["no result", "} incomplete {", "{invalid}", "{"] {
            assert!(
                parse_ai_json(text).is_err(),
                "Malformed provider response: {text}"
            );
        }
        assert_eq!(
            embedded_image("data:image/png;base64,AA==").unwrap(),
            ("image/png", "AA==")
        );
        assert!(embedded_image("file:text/plain,AA==").is_err());
    }
}

#[derive(Clone, Debug)]
pub struct TextPatch {
    pub screenshot_id: String,
    pub language: String,
    pub headline: Option<String>,
    pub subheadline: Option<String>,
    pub elements: Vec<(String, String)>,
}
pub fn translate(project: &Project, settings: &Settings) -> Result<Vec<TextPatch>> {
    let source = &settings.source_language;
    let targets: Vec<_> = project
        .project_languages
        .iter()
        .filter(|l| *l != source)
        .collect();
    ensure!(!targets.is_empty(), "Add at least one target language");
    let entries: Vec<Value> = project
        .screenshots
        .iter()
        .map(|s| {
            let elements: Vec<_> = s.elements.iter()
            .filter(|e| e.kind == "text")
            .map(|e| json!({
                "id": e.id,
                "text": if e.texts.is_empty() { &e.text } else { localized(&e.texts, source) }
            }))
            .collect();
            json!({
                "id": s.id,
                "headline": localized(&s.text.headlines, source),
                "subheadline": localized(&s.text.subheadlines, source),
                "elements": elements
            })
        })
        .collect();
    let prompt = format!(
        "Translate this screenshot marketing text from {source} to these language codes: {}. Preserve IDs, meaning, line breaks and concise copy. Return ONLY JSON: {{\"translations\":{{\"language-code\":[{{\"id\":\"screenshot-id\",\"headline\":\"...\",\"subheadline\":\"...\",\"elements\":[{{\"id\":\"element-id\",\"text\":\"...\"}}]}}]}}}}. Input: {}",
        serde_json::to_string(&targets)?,
        serde_json::to_string(&entries)?
    );
    let result = ask_ai(settings, &prompt, &[])?;
    let mut patches = vec![];
    for lang in targets {
        let screens = result
            .get("translations")
            .and_then(|v| v.get(lang))
            .and_then(Value::as_array)
            .with_context(|| format!("Missing translations for {lang}"))?;
        for s in &project.screenshots {
            let row = screens
                .iter()
                .find(|r| r.get("id").and_then(Value::as_str) == Some(&s.id))
                .context("Missing screenshot translation")?;
            let elements = s
                .elements
                .iter()
                .filter(|e| e.kind == "text")
                .map(|e| {
                    let text = row
                        .get("elements")
                        .and_then(Value::as_array)
                        .and_then(|rows| {
                            rows.iter()
                                .find(|r| r.get("id").and_then(Value::as_str) == Some(&e.id))
                        })
                        .and_then(|r| r.get("text"))
                        .and_then(Value::as_str)
                        .context("Missing element translation")?;
                    Ok((e.id.clone(), text.into()))
                })
                .collect::<Result<Vec<_>>>()?;
            patches.push(TextPatch {
                screenshot_id: s.id.clone(),
                language: lang.clone(),
                headline: Some(
                    row.get("headline")
                        .and_then(Value::as_str)
                        .context("Missing headline")?
                        .into(),
                ),
                subheadline: Some(
                    row.get("subheadline")
                        .and_then(Value::as_str)
                        .context("Missing subheadline")?
                        .into(),
                ),
                elements,
            });
        }
    }
    Ok(patches)
}
pub fn generate_titles(project: &Project, settings: &Settings) -> Result<Vec<TextPatch>> {
    let mut images = vec![];
    let mut ids = vec![];
    for s in &project.screenshots {
        if let Some(a) = s.asset(&settings.source_language, &project.project_languages) {
            let img = crate::render::Renderer::default().image(&a.src)?;
            let img = crate::render::thumbnail(img.as_ref(), 1200, 1600);
            let mut out = Cursor::new(vec![]);
            img.write_to(&mut out, image::ImageFormat::Png)?;
            images.push(storage::data_url(out.get_ref(), "image/png"));
            ids.push(s.id.clone())
        }
    }
    ensure!(!images.is_empty(), "Import screenshot images first");
    let prompt = format!(
        "Analyze these {} app screenshots, in order. Generate unique, benefit-driven App Store titles in {}. First headline: main value proposition. Headlines 2–4 words, subheadlines 4–8 words. Context: {}. Return ONLY JSON {{\"titles\":[{{\"headline\":\"...\",\"subheadline\":\"...\"}}]}} with exactly one entry per input image.",
        images.len(),
        settings.source_language,
        settings.title_context
    );
    let result = ask_ai(settings, &prompt, &images)?;
    let titles = result
        .get("titles")
        .and_then(Value::as_array)
        .context("Missing generated titles")?;
    ensure!(
        titles.len() == ids.len(),
        "Provider returned the wrong number of titles"
    );
    ids.into_iter()
        .zip(titles)
        .map(|(s, v)| {
            Ok(TextPatch {
                screenshot_id: s,
                language: settings.source_language.clone(),
                headline: Some(
                    v.get("headline")
                        .and_then(Value::as_str)
                        .context("Missing headline")?
                        .into(),
                ),
                subheadline: Some(
                    v.get("subheadline")
                        .and_then(Value::as_str)
                        .context("Missing subheadline")?
                        .into(),
                ),
                elements: vec![],
            })
        })
        .collect()
}
pub fn apply_patches(project: &mut Project, patches: Vec<TextPatch>) {
    for p in patches {
        if !project.project_languages.contains(&p.language) {
            project.project_languages.push(p.language.clone())
        }
        if let Some(s) = project
            .screenshots
            .iter_mut()
            .find(|s| s.id == p.screenshot_id)
        {
            if let Some(t) = p.headline {
                s.text.headlines.insert(p.language.clone(), t);
                s.text.headline_enabled = true
            }
            if let Some(t) = p.subheadline {
                s.text.subheadlines.insert(p.language.clone(), t);
                s.text.subheadline_enabled = true
            }
            for (id, text) in p.elements {
                if let Some(e) = s.elements.iter_mut().find(|e| e.id == id) {
                    e.texts.insert(p.language.clone(), text);
                }
            }
        }
    }
}

pub fn font_catalog() -> Result<Vec<String>> {
    let cache = storage::data_dir().join("font-catalog.json");
    let result = (|| {
        let text = client()?
            .get("https://fonts.google.com/metadata/fonts")
            .send()?
            .error_for_status()?
            .text()?;
        let value: Value = serde_json::from_str(text.trim_start_matches(")]}'\n"))?;
        let mut names: Vec<String> = value["familyMetadataList"]
            .as_array()
            .context("Invalid font catalog")?
            .iter()
            .filter_map(|v| v["family"].as_str().map(str::to_owned))
            .collect();
        names.sort();
        storage::atomic_write(&cache, &serde_json::to_vec(&names)?)?;
        Ok(names)
    })();
    result.or_else(|e| {
        if cache.exists() {
            Ok(serde_json::from_slice(&std::fs::read(cache)?)?)
        } else {
            Err(e)
        }
    })
}
pub fn install_google_font(family: &str) -> Result<String> {
    ensure!(
        family.len() < 150 && !family.contains(['\r', '\n']),
        "Invalid font family"
    );
    let c = client()?;
    // The classic CSS endpoint returns TTF to this non-browser client.
    let css = c
        .get("https://fonts.googleapis.com/css")
        .query(&[(
            "family",
            format!("{family}:400,600,700,400italic,700italic"),
        )])
        .send()?
        .error_for_status()?
        .text()?;
    let mut count = 0;
    for (i, part) in css.split("url(").skip(1).enumerate() {
        let url = part
            .split(')')
            .next()
            .unwrap_or("")
            .trim_matches(['\'', '"']);
        ensure!(
            url.starts_with("https://fonts.gstatic.com/"),
            "Unexpected font host"
        );
        let bytes = c.get(url).send()?.error_for_status()?.bytes()?;
        let name = format!("{}-{i}.ttf", storage::safe_name(family));
        let mut db = cosmic_text::fontdb::Database::new();
        db.load_font_data(bytes.to_vec());
        ensure!(
            db.faces().next().is_some(),
            "Downloaded font format is not supported"
        );
        storage::atomic_write(&storage::data_dir().join("fonts").join(name), &bytes)?;
        count += 1;
    }
    ensure!(count > 0, "No downloadable fonts found");
    Ok(family.into())
}
pub fn fetch_icon(name: &str) -> Result<String> {
    ensure!(
        !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
        "Invalid icon name"
    );
    let path = storage::data_dir()
        .join("icons")
        .join(format!("{name}.svg"));
    let bytes = if path.exists() {
        std::fs::read(path)?
    } else {
        let bytes = client()?
            .get(format!(
                "https://raw.githubusercontent.com/lucide-icons/lucide/main/icons/{name}.svg"
            ))
            .send()?
            .error_for_status()?
            .bytes()?
            .to_vec();
        resvg::usvg::Tree::from_data(&bytes, &resvg::usvg::Options::default())?;
        storage::atomic_write(&path, &bytes)?;
        bytes
    };
    Ok(storage::data_url(&bytes, "image/svg+xml"))
}
