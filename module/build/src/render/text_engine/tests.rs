//! The text engine against Flutter 3.38.9 (golden/text, made by golden/text/flutter_ref with `flutter test`):
//! every number must be identical, not merely close. The width rules are the layout's port of TextPainter
//! (`layout::prim::paragraph::text_painter_layout`), so the whole path Text → RenderParagraph → ui.Paragraph is checked.
use std::sync::Arc;

use serde_json::{json, Value};

use super::fonts::{self, FontStore};
use super::skia::{default_family, EngineConfig, FlutterSettings, SkiaLines, SkiaTextEngine};
use crate::render::layout::geom::TextBaseline;
use crate::render::layout::prim::paragraph::{text_painter_layout, ParagraphBox, TextOverflow, TextWidthBasis};
use crate::render::layout::text::{FontStyle, LeadingDistribution, LineMetrics, ParagraphSpec, Placeholder, PlaceholderAlignment, Span, Strut, TextAlign, TextEngine, TextHeightBehavior, TextLines};

fn golden(name: &str) -> Value {
    let path = format!("{}/golden/text/{name}", crate::repo::root().display());
    serde_json::from_str(&exact_floats(&std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}")))).unwrap()
}

/// serde_json's float parsing can be one ulp off on 17-digit numbers (Dart prints the shortest round-trip form), so
/// the reference's floats are kept as text (`{"f": "…"}`) and parsed with `str::parse`, which rounds correctly.
fn exact_floats(json: &str) -> String {
    let mut out = String::with_capacity(json.len() + json.len() / 4);
    let mut chars = json.chars().peekable();
    let mut in_string = false;
    while let Some(c) = chars.next() {
        if in_string {
            out.push(c);
            if c == '\\' {
                out.extend(chars.next());
            } else if c == '"' {
                in_string = false;
            }
        } else if c == '"' {
            in_string = true;
            out.push(c);
        } else if c == '-' || c.is_ascii_digit() {
            let mut n = c.to_string();
            while let Some(&d) = chars.peek() {
                if d.is_ascii_digit() || matches!(d, '.' | 'e' | 'E' | '+' | '-') {
                    n.push(d);
                    chars.next();
                } else {
                    break;
                }
            }
            if n.contains(['.', 'e', 'E']) {
                out.push_str(&format!(r#"{{"f":"{n}"}}"#));
            } else {
                out.push_str(&n);
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// A reference number: an integer, or a float kept as `{"f": "…"}`.
fn num(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::Object(o) if o.len() == 1 => o.get("f").and_then(|s| s.as_str()).and_then(|s| s.parse().ok()),
        _ => None,
    }
}

/// What `flutter test` has: Inter (the editor's assets = google_fonts 6.3.3's files) loaded with FontLoader, no
/// system fallback.
fn engine() -> SkiaTextEngine {
    let e = SkiaTextEngine::new(EngineConfig { fallback: false, default_families: vec![default_family().into()], emoji: None });
    for f in ["Inter-Regular.ttf", "Inter-SemiBold.ttf", "Inter-Bold.ttf"] {
        let bytes = std::fs::read(format!("{}/assets/{f}", crate::repo::root().display())).unwrap();
        e.register_font("Inter", &bytes).unwrap();
    }
    e
}

fn align(a: &str) -> TextAlign {
    match a {
        "center" => TextAlign::Center,
        "right" => TextAlign::Right,
        "justify" => TextAlign::Justify,
        _ => TextAlign::Left,
    }
}

fn inter(text: &str, size: f64) -> Span {
    Span { font_family: "Inter".into(), ..Span::new(text, size) }
}

/// The case as golden/text/flutter_ref/lib/dump.dart builds it, with the child spans resolved the way the engine's
/// style stack resolves them (unset fields from the root style, except the leading distribution).
fn spec(c: &Value) -> ParagraphSpec {
    let root = Span {
        font_weight: c["weight"].as_u64().unwrap() as u16,
        font_style: if c["italic"] == json!(true) { FontStyle::Italic } else { FontStyle::Normal },
        letter_spacing: num(&c["letterSpacing"]),
        word_spacing: num(&c["wordSpacing"]),
        height: num(&c["height"]),
        leading_distribution: Some(if c["even"] == json!(true) { LeadingDistribution::Even } else { LeadingDistribution::Proportional }),
        ..inter(c["text"].as_str().unwrap(), num(&c["size"]).unwrap())
    };
    let mut spans = vec![root.clone()];
    for s in c["spans"].as_array().into_iter().flatten() {
        spans.push(Span {
            text: s["text"].as_str().unwrap().into(),
            font_size: num(&s["size"]).unwrap_or(root.font_size),
            font_weight: s["weight"].as_u64().map_or(root.font_weight, |w| w as u16),
            letter_spacing: num(&s["letterSpacing"]).or(root.letter_spacing),
            height: num(&s["height"]).or(root.height),
            leading_distribution: None,
            ..root.clone()
        });
    }
    let strut = c.get("strut").filter(|s| !s.is_null()).map(|s| Strut {
        font_family: s["family"].as_str().map(|f| f.to_string()),
        font_size: num(&s["fontSize"]),
        height: num(&s["height"]),
        leading: num(&s["leading"]),
        force_strut_height: s["forceHeight"] == json!(true),
        ..Default::default()
    });
    let hb = c["heightBehavior"].as_array().map(|v| TextHeightBehavior {
        apply_height_to_first_ascent: v[0].as_bool().unwrap(),
        apply_height_to_last_descent: v[1].as_bool().unwrap(),
        ..Default::default()
    });
    ParagraphSpec {
        spans,
        align: align(c["align"].as_str().unwrap()),
        max_lines: c["maxLines"].as_u64().map(|n| n as u32),
        ellipsis: None,
        text_scale: num(&c["textScale"]).unwrap_or(1.0),
        strut,
        height_behavior: hb.unwrap_or_default(),
        placeholders: Vec::new(),
        root: None,
    }
}

fn skia(lines: &Arc<dyn TextLines>) -> &SkiaLines {
    lines.as_any().downcast_ref::<SkiaLines>().expect("the skia engine's lines")
}

/// The metrics dump.dart writes, measured through the layout's RenderParagraph port and the engine.
/// `relayoutFirst` is ignored: the layout's TextPainter has no layout cache (it claims the same result).
fn measure_with(e: &SkiaTextEngine, c: &Value, basis: TextWidthBasis) -> Value {
    let spec = spec(c);
    let overflow = if c["ellipsis"] == json!(true) { TextOverflow::Ellipsis } else { TextOverflow::Clip };
    let pbox = ParagraphBox::new(e, spec.clone(), true, overflow, basis);
    let min_width = num(&c["minWidth"]).unwrap_or(0.0);
    let max_width = num(&c["maxWidth"]).unwrap_or(f64::INFINITY);
    let pl = text_painter_layout(&pbox, min_width, max_width);
    let layout_width = if max_width.is_finite() || spec.align == TextAlign::Left { max_width } else { pl.lines.max_intrinsic_line_extent() };
    let para = pbox.shaped.layout(layout_width);
    let mut starts: Vec<usize> = skia(&para).line_ranges_utf16().iter().filter(|(s, e)| e > s).map(|(s, _)| *s).collect();
    starts.dedup();
    let n16 = spec.text().encode_utf16().count();
    // `TextPainter.computeLineMetrics`: shifted by the paint offset.
    let lines: Vec<LineMetrics> = if pl.paint_offset_x.is_finite() {
        pl.lines.lines().iter().map(|l| LineMetrics { left: l.left + pl.paint_offset_x, ..*l }).collect()
    } else {
        Vec::new()
    };
    json!({
        "id": c["id"],
        "width": pl.content_width,
        "height": pl.lines.height(),
        "paraHeight": para.height(),
        "longestLine": para.longest_line(),
        // TextPainter's intrinsics are those of its current layout.
        "minIntrinsicWidth": skia(&pl.lines).min_intrinsic_width,
        "maxIntrinsicWidth": pl.lines.max_intrinsic_line_extent(),
        "alphabeticBaseline": para.alphabetic_baseline(),
        "didExceedMaxLines": pl.lines.did_exceed_max_lines(),
        "lineCount": lines.len(),
        "lineStarts": starts,
        "lines": lines.iter().map(|l| json!({
            "width": l.width, "left": l.left, "baseline": l.baseline, "ascent": l.ascent,
            "descent": l.descent, "height": l.height, "hardBreak": l.hard_break,
        })).collect::<Vec<_>>(),
        "boxes": skia(&para).boxes_for_range(0, n16).iter().map(|b| json!([b.left, b.top, b.right, b.bottom])).collect::<Vec<_>>(),
    })
}

/// Every difference between two dumps (numbers compared exactly, as f64).
fn diff(path: &str, a: &Value, b: &Value, out: &mut Vec<String>) {
    if let (Some(x), Value::Number(y)) = (num(a), b) {
        if Some(x) != y.as_f64() {
            out.push(format!("{path}: flutter {x:?} engine {y}"));
        }
        return;
    }
    match (a, b) {
        (Value::Array(x), Value::Array(y)) => {
            if x.len() != y.len() {
                out.push(format!("{path}: flutter {a} engine {b}"));
            } else {
                for (i, (p, q)) in x.iter().zip(y).enumerate() {
                    diff(&format!("{path}[{i}]"), p, q, out);
                }
            }
        }
        (Value::Object(x), Value::Object(_)) => {
            for (k, v) in x {
                diff(&format!("{path}.{k}"), v, &b[k], out);
            }
        }
        _ => {
            if a != b {
                out.push(format!("{path}: flutter {a} engine {b}"));
            }
        }
    }
}

/// The cases whose dump differs from Flutter's, with their differences.
fn compare(e: &SkiaTextEngine, cases: &str, reference: &str, basis: TextWidthBasis) -> Vec<(String, Vec<String>)> {
    let cases = golden(cases);
    let reference = golden(&per_os(reference));
    let cases = cases.as_array().unwrap();
    assert_eq!(cases.len(), reference.as_array().unwrap().len());
    let mut bad = Vec::new();
    for (c, f) in cases.iter().zip(reference.as_array().unwrap()) {
        assert_eq!(c["id"], f["id"]);
        let mut d = Vec::new();
        diff("", f, &measure_with(e, c, basis), &mut d);
        if !d.is_empty() {
            bad.push((c["id"].as_str().unwrap().to_string(), d));
        }
    }
    bad
}

/// The reference of a Flutter on the same OS: the glyph scaler is the platform's (CoreText on macOS, FreeType on
/// Linux), and their numbers differ by ~1e-4 px. macOS's are `flutter.json`, another OS's `flutter.<os>.json`
/// (golden/text/flutter_ref writes the one of the OS it runs on).
fn per_os(reference: &str) -> String {
    if cfg!(target_os = "macos") {
        reference.to_string()
    } else {
        let stem = reference.strip_suffix(".json").unwrap_or(reference);
        format!("{stem}.{}.json", std::env::consts::OS)
    }
}

fn report(bad: &[(String, Vec<String>)]) -> String {
    bad.iter().map(|(id, d)| format!("{id}:\n  {}", d.iter().take(6).cloned().collect::<Vec<_>>().join("\n  "))).collect::<Vec<_>>().join("\n")
}

fn ids(bad: &[(String, Vec<String>)]) -> Vec<&str> {
    bad.iter().map(|(id, _)| id.as_str()).collect()
}
/// The spike's 48 cases (45 Latin + 3 that would need the system fallback, which `flutter test` turns off):
/// line breaks, widths, heights, baselines, line metrics and boxes identical to Flutter's.
#[test]
fn golden_text_cases_identical_to_flutter() {
    let bad = compare(&engine(), "cases.json", "flutter.json", TextWidthBasis::Parent);
    assert!(bad.is_empty(), "{} of 48 cases differ from Flutter:\n{}", bad.len(), report(&bad));
}

/// Tabs, word spacing, text scale, struts, several spans, TextPainter's offsets, min width and relayouts, font
/// matching (Inter has 400/600/700 here), TextHeightBehavior, fractional widths.
#[test]
fn golden_text_settings_cases_identical_to_flutter() {
    let bad = compare(&engine(), "cases_settings.json", "flutter_settings.json", TextWidthBasis::Parent);
    let n = golden("cases_settings.json").as_array().unwrap().len();
    assert!(bad.is_empty(), "{} of {n} cases differ from Flutter:\n{}", bad.len(), report(&bad));
}

/// The settings `ParagraphBuilderSkia::TxtToSkia` imposes are the ones the engine builds with.
#[test]
fn paragraph_style_has_flutters_settings() {
    let e = engine();
    let spec = ParagraphSpec::new(vec![inter("Hello", 14.0)]);
    let ps = e.paragraph_style(&spec);
    assert!(!ps.hinting_is_on());
    assert!(ps.replace_tab_characters());
    assert!(!ps.apply_rounding_hack());
    // Untouched by Flutter: SkParagraph's defaults.
    assert!(ps.fake_missing_font_styles());
    assert!(!ps.strut_style().strut_enabled());
    assert_eq!(ps.text_height_behavior(), skia_safe::textlayout::TextHeightBehavior::All);
    assert_eq!(ps.text_style().font_size(), 14.0);
    assert!(ps.max_lines().is_none());
    // A StrutStyle with every field null is no strut (`_encodeStrut` sends nothing).
    let empty = ParagraphSpec { strut: Some(Strut::default()), ..spec.clone() };
    assert!(!e.paragraph_style(&empty).strut_style().strut_enabled());
    let strut = ParagraphSpec { strut: Some(Strut { font_size: Some(20.0), ..Default::default() }), ..spec };
    assert!(e.paragraph_style(&strut).strut_style().strut_enabled());
}

fn flipped(settings: FlutterSettings) -> SkiaTextEngine {
    let mut e = engine();
    e.set_flutter_settings(settings);
    e
}

/// SkParagraph's rounding hack (widths floored before line breaking) is off in Flutter: with it, "Hello World"
/// (75.59 wide) wraps in a 75.6 box, and paragraphs break elsewhere.
#[test]
fn rounding_hack_off_like_flutter() {
    let e = flipped(FlutterSettings { apply_rounding_hack: true, ..Default::default() });
    let mut bad = compare(&e, "cases.json", "flutter.json", TextWidthBasis::Parent);
    bad.extend(compare(&e, "cases_settings.json", "flutter_settings.json", TextWidthBasis::Parent));
    assert!(ids(&bad).contains(&"frac_w75.6"), "{:?}", ids(&bad));
}

/// Tabs are replaced by spaces in Flutter; SkParagraph would otherwise shape U+0009 with the font.
#[test]
fn tabs_replaced_like_flutter() {
    // On macOS U+0009 gets Inter's space glyph, so the setting changes nothing (the tab cases match either way; the
    // macOS system fonts probed — Helvetica, Times, Courier, Menlo, SF… — give a tab a space's advance too). Inter's
    // cmap has no U+0009, so that is CoreText's doing: on Linux (FreeType) the tab has no glyph and the setting moves
    // the tab cases.
    let e = flipped(FlutterSettings { replace_tab_characters: false, ..Default::default() });
    let bad = compare(&e, "cases_settings.json", "flutter_settings.json", TextWidthBasis::Parent);
    if cfg!(target_os = "macos") {
        assert!(bad.is_empty(), "{:?}", ids(&bad));
    } else {
        assert_eq!(ids(&bad), ["tab_14_w300", "tab_14_inf"]);
    }
    let mgr = skia_safe::FontMgr::new();
    let bytes = std::fs::read(format!("{}/assets/Inter-Regular.ttf", crate::repo::root().display())).unwrap();
    let font = skia_safe::Font::from_typeface(mgr.new_from_data(&bytes, None).unwrap(), 14.0);
    if cfg!(target_os = "macos") {
        assert_eq!(font.unichar_to_glyph('\t' as i32), font.unichar_to_glyph(' ' as i32));
    } else {
        assert_eq!(font.unichar_to_glyph('\t' as i32), 0);
    }
    // So the setting is checked on the style; the golden tab cases pin the result.
    assert!(engine().paragraph_style(&ParagraphSpec::plain("a\tb", 14.0)).replace_tab_characters());
}

/// Hinting is off in Flutter. With CoreText the outlines measure the same either way (no golden case moves), so the
/// setting is checked on the style.
#[test]
fn hinting_off_like_flutter() {
    let on = flipped(FlutterSettings { hinting_off: false, ..Default::default() });
    let mut bad = compare(&on, "cases.json", "flutter.json", TextWidthBasis::Parent);
    bad.extend(compare(&on, "cases_settings.json", "flutter_settings.json", TextWidthBasis::Parent));
    assert!(bad.is_empty(), "{:?}", ids(&bad));
    let spec = ParagraphSpec::plain("x", 14.0);
    assert!(on.paragraph_style(&spec).hinting_is_on());
    assert!(!engine().paragraph_style(&spec).hinting_is_on());
}

/// TextPainter's default width basis (`parent`: clamp(maxIntrinsicLineExtent, min, max)) is what matches; with
/// `longestLine` a wrapped paragraph is as wide as its longest line.
#[test]
fn width_is_clamped_intrinsic_like_text_painter() {
    let bad = compare(&engine(), "cases.json", "flutter.json", TextWidthBasis::LongestLine);
    assert!(ids(&bad).contains(&"p_14_w300"), "{:?}", ids(&bad));
}

/// `ui.LineMetrics.height` is `round(ascent + descent)` (lib/ui/text/paragraph.cc), not SkParagraph's line height:
/// they differ when `height` is not applied to the first ascent or last descent.
#[test]
fn line_height_is_rounded_ascent_plus_descent() {
    let e = engine();
    let c = golden("cases_settings.json").as_array().unwrap().iter().find(|c| c["id"] == "hb_nofirst_h2_w300").unwrap().clone();
    let lines = e.shape(&spec(&c)).layout(300.0);
    let l = lines.lines()[0];
    assert_eq!(l.height, (l.ascent + l.descent).round());
    let mut raw = e.build_paragraph(&spec(&c));
    raw.layout(300.0);
    assert_ne!(raw.get_line_metrics()[0].height, l.height);
}

/// Laying a shaped paragraph out at other widths and back gives the same lines as a fresh one.
#[test]
fn relayout_is_stable() {
    let e = engine();
    let c = golden("cases.json")[10].clone();
    let spec = spec(&c);
    let a = e.shape(&spec);
    let first: Vec<LineMetrics> = a.layout(300.0).lines().to_vec();
    let _ = a.layout(120.0);
    let _ = a.layout(f64::INFINITY);
    let again = a.layout(300.0);
    assert_eq!(first, again.lines());
    // The cache answers the same object for the same spec.
    assert!(Arc::ptr_eq(&e.shape(&spec), &a));
    // A fresh engine (new paragraph) agrees.
    let fresh = engine().shape(&spec).layout(300.0);
    assert_eq!(first, fresh.lines());
    assert_eq!(again.height(), fresh.height());
}

/// The paintable result: the paragraph drawn into an RGBA image at the given scale.
#[test]
fn raster_draws_the_glyphs() {
    let e = engine();
    let spec = ParagraphSpec::new(vec![inter("Hello World", 20.0)]);
    let lines = e.shape(&spec).layout(f64::INFINITY);
    let r1 = skia(&lines).raster(1.0).unwrap();
    let r2 = skia(&lines).raster(2.0).unwrap();
    assert!(Arc::ptr_eq(&r2, &skia(&lines).raster(2.0).unwrap()), "cached per scale");
    assert_eq!(r2.rgba_premultiplied.len(), r2.width * r2.height * 4);
    assert!(r2.width >= 2 * r1.width - 2 && r2.width <= 2 * r1.width + 2, "{} {}", r1.width, r2.width);
    let covered = r2.rgba_premultiplied.chunks(4).filter(|p| p[3] > 0).count();
    assert!(covered > 200, "{covered} pixels drawn");
    // The margin around the line boxes, black text.
    assert!(r2.origin.0 < 0.0 && r2.origin.1 < 0.0);
    assert!(r2.rgba_premultiplied.chunks(4).all(|p| p[0] == 0 && p[1] == 0 && p[2] == 0));
    // Empty text: no lines (like Flutter's), nothing to draw.
    let empty = e.shape(&ParagraphSpec::new(vec![])).layout(100.0);
    assert!(empty.lines().is_empty());
    assert!(skia(&empty).raster(1.0).is_none());
}

/// WidgetSpan boxes: a placeholder takes its width in the line, at its `char` index.
#[test]
fn placeholders_reserve_their_box() {
    let e = engine();
    let without = e.shape(&ParagraphSpec::new(vec![inter("ab", 14.0)])).layout(f64::INFINITY);
    let spec = ParagraphSpec {
        placeholders: vec![Placeholder {
            index: 1,
            width: 24.0,
            height: 10.0,
            alignment: PlaceholderAlignment::Baseline,
            baseline: TextBaseline::Alphabetic,
            baseline_offset: None,
        }],
        ..ParagraphSpec::new(vec![inter("ab", 14.0)])
    };
    let with = e.shape(&spec).layout(f64::INFINITY);
    let boxes = with.placeholder_boxes();
    assert_eq!(boxes.len(), 1);
    assert_eq!(boxes[0].w, 24.0);
    let a = skia(&without).boxes_for_range(0, 1)[0];
    assert!((boxes[0].x - a.right).abs() < 1e-3, "after 'a': {} vs {}", boxes[0].x, a.right);
    assert!((with.max_intrinsic_line_extent() - without.max_intrinsic_line_extent() - 24.0).abs() < 1e-3);
}

/// The google_fonts table: Inter's files are the editor's assets, the variant choice and names are the package's.
#[test]
fn google_fonts_like_the_package() {
    assert_eq!(fonts::GOOGLE_FONTS_VERSION, "6.3.3");
    assert_eq!(fonts::table_version(), fonts::GOOGLE_FONTS_VERSION);
    // Every family of `GoogleFonts.asMap()`, not only the editor's: by its name or the one the package registers.
    assert_eq!(fonts::families().len(), 1709);
    assert!(fonts::families().windows(2).all(|w| w[0].family < w[1].family));
    let mono = fonts::google_family("Roboto Mono").unwrap();
    assert_eq!((mono.api_family, mono.method), ("RobotoMono", "robotoMono"));
    assert_eq!(fonts::google_family("RobotoMono").map(|f| f.family), Some("Roboto Mono"));
    assert_eq!(fonts::google_fonts_families("Pacifico", 700, false).unwrap().0, ["Pacifico_regular", "Pacifico"]);
    assert!(fonts::google_family("Not A Google Font").is_none());
    // Every family the editor offers (left.rs FONTS) is in the table, with a regular file.
    for f in crate::editor::left::FONTS {
        let fam = fonts::google_family(f).unwrap_or_else(|| panic!("{f} missing"));
        assert!(fam.files.iter().any(|x| x.weight == 400 && !x.italic), "{f}");
    }
    for (asset, w) in [("Inter-Regular.ttf", 400), ("Inter-SemiBold.ttf", 600), ("Inter-Bold.ttf", 700)] {
        let bytes = std::fs::read(format!("{}/assets/{asset}", crate::repo::root().display())).unwrap();
        let (families, file) = fonts::google_fonts_families("Inter", w, false).unwrap();
        assert!(fonts::verify(file, &bytes), "{asset} is google_fonts' Inter w{w}");
        assert_eq!(families[1], "Inter");
    }
    // Names: GoogleFontsFamilyWithVariant.toString().
    assert_eq!(fonts::google_fonts_families("Inter", 400, false).unwrap().0, ["Inter_regular", "Inter"]);
    assert_eq!(fonts::google_fonts_families("Inter Tight", 600, false).unwrap().0, ["InterTight_600", "InterTight"]);
    assert_eq!(fonts::google_fonts_families("Inter Tight", 400, true).unwrap().0, ["InterTight_italic", "InterTight"]);
    assert_eq!(fonts::google_fonts_families("Lato", 700, true).unwrap().0, ["Lato_700italic", "Lato"]);
    // _closestMatch: Readex Pro stops at 700; Inter has no italic in 6.3.3 (style counts 2, weight 1 per 100).
    let readex = fonts::google_family("Readex Pro").unwrap();
    assert_eq!(fonts::closest_file(readex, 900, false).weight, readex.files.iter().map(|f| f.weight).max().unwrap());
    let inter = fonts::google_family("Inter").unwrap();
    assert!(inter.files.iter().all(|f| !f.italic));
    let f = fonts::closest_file(inter, 500, true);
    assert_eq!((f.weight, f.italic), (500, false));
    // A tie goes to the first variant of the package's map.
    let lato = fonts::google_family("Lato").unwrap();
    let f = fonts::closest_file(lato, 500, false);
    let first_tie = lato.files.iter().find(|x| !x.italic && (x.weight as i32 - 500).abs() == 100).map(|x| x.weight);
    assert_eq!(Some(f.weight), first_tie);
}

/// The store gives the bundled Inter offline, checks hashes, and fails cleanly when a file is neither cached nor
/// downloadable; the engine registers what it loads under google_fonts' name.
#[test]
fn font_store_offline() {
    let dir = std::env::temp_dir().join(format!("te_fonts_{}", std::process::id()));
    let store = FontStore { cache_dir: dir.clone(), allow_download: false };
    let (_, inter600) = fonts::google_fonts_families("Inter", 600, false).unwrap();
    assert!(fonts::verify(inter600, &store.bytes(inter600).unwrap()));
    let (_, sora) = fonts::google_fonts_families("Sora", 400, false).unwrap();
    assert!(store.bytes(sora).is_err());
    // A corrupt cached file is refused and removed.
    std::fs::create_dir_all(&dir).unwrap();
    let cached = dir.join(format!("{}.ttf", sora.sha256));
    std::fs::write(&cached, b"not a font").unwrap();
    assert!(store.bytes(sora).is_err());
    assert!(!cached.exists());
    let _ = std::fs::remove_dir_all(&dir);
    let e = SkiaTextEngine::new(EngineConfig { fallback: false, ..Default::default() });
    let (family, fallback) = e.load_google_font(&store, "Inter", 600, false).unwrap();
    assert_eq!((family.as_str(), fallback.as_slice()), ("Inter_600", ["Inter".to_string()].as_slice()));
    let span = Span { font_family: family, font_family_fallback: fallback, font_weight: 600, ..Span::new("Hello World", 14.0) };
    let w = e.shape(&ParagraphSpec::new(vec![span])).max_intrinsic_width();
    let direct = Span { font_weight: 600, ..inter("Hello World", 14.0) };
    assert_eq!(w, engine().shape(&ParagraphSpec::new(vec![direct])).max_intrinsic_width());
}


/// Emoji are drawn with the platform's colour emoji font (`EngineConfig::emoji`), named after a style's families
/// rather than left to the host's fallback. A style whose families aren't there keeps the default family for its
/// other characters (without it, SkParagraph would take the emoji font alone and draw the spaces with it). Without
/// fallback (`flutter test`), nothing is added.
#[test]
fn emoji_are_drawn_in_colour() {
    use super::skia::{default_emoji_family, has_emoji};
    assert!(has_emoji("\u{1F1EB}\u{1F1F7}") && has_emoji("ok \u{1F600}") && has_emoji("\u{2764}\u{FE0F}") && !has_emoji("Hello, World — «ok» ©"));
    let app = || {
        let e = SkiaTextEngine::new(EngineConfig::default());
        for f in ["Inter-Regular.ttf", "Inter-SemiBold.ttf", "Inter-Bold.ttf"] {
            e.register_font("Inter", &std::fs::read(format!("{}/assets/{f}", crate::repo::root().display())).unwrap()).unwrap();
        }
        // As layout::text::app settles it: the system's font, else the pinned Noto Color Emoji.
        if !e.has_family(default_emoji_family()) {
            assert!(matches!(e.pinned_font(&FontStore::default(), "Emoji", &fonts::NOTO_COLOR_EMOJI, true), super::skia::GoogleFont::Ready(..)));
            e.set_emoji_family(Some("Emoji".into()));
        }
        e
    };
    // [blue, red] pixels of the paragraph drawn at ×2.
    let colours = |e: &SkiaTextEngine, span: Span| {
        let lines = e.shape(&ParagraphSpec::new(vec![span])).layout(f64::INFINITY);
        let r = skia(&lines).raster(2.0).unwrap();
        let mut n = [0usize; 2];
        for p in r.rgba_premultiplied.chunks(4).filter(|p| p[3] == 255) {
            let [r, g, b] = [p[0] as i32, p[1] as i32, p[2] as i32];
            n[0] += (b > 100 && r < 60 && g < 110) as usize;
            n[1] += (r > 150 && g < 80 && b < 90) as usize;
        }
        n
    };
    let e = app();
    assert!(e.emoji_family().is_some_and(|f| e.has_family(&f)));
    let [blue, red] = colours(&e, inter("\u{1F1EB}\u{1F1F7}", 24.0));
    assert!(blue > 100 && red > 100, "the French flag: blue {blue}, red {red}");
    // Under `flutter test` (no fallback) no emoji font is added: no colour.
    assert_eq!(colours(&engine(), inter("\u{1F1EB}\u{1F1F7}", 24.0)), [0, 0]);
    // A family that isn't there: its letters in the default family, as without emoji.
    let missing = |text: &str| Span { font_family: "No Such Family".into(), ..Span::new(text, 20.0) };
    let w = |text: &str| e.shape(&ParagraphSpec::new(vec![missing(text)])).max_intrinsic_width();
    assert!(!e.has_family("No Such Family"));
    let (both, letters, flag) = (w("Hello \u{1F1EB}\u{1F1F7}"), w("Hello "), w("\u{1F1EB}\u{1F1F7}"));
    assert!((both - letters - flag).abs() < 0.5, "{both} ≠ {letters} + {flag}");
}
