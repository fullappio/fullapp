//! The theme of the person's custom code (lot 4c, PLAN_CODE_PROPRE.md phases 4 and 6c).
//!
//! The generator writes the theme as the export says it, `context.appColors.primary` and
//! `context.appTextStyles.bodyMedium` (codegen::expr::theme_color, codegen::style): the theme file is Flutter's
//! `ThemeData` with the project's colours and text styles as theme extensions (codegen::theme). The custom code
//! written with FlutterFlow's theme (`FlutterFlowTheme.of(context).primary`, which `standard::custom_code` names
//! `AppTheme.of(context).primary`) is said the same way by this step of `standard::finish`, over the person's code only.
//!
//! What can't be said so (the theme kept in a variable, `final theme = AppTheme.of(context);`, or a style's font,
//! `bodyMediumFamily`: VocoStar's custom widgets, the chat widget of lib/core/) reads `AppThemeNames.of(context)`, the
//! colours and styles by their names, added to the theme file only when some code says it.

use super::standard::{parts, Part};
use super::*;

fn ident_char(c: u8) -> bool { c.is_ascii_alphanumeric() || c == b'_' || c == b'$' }

/// `src` with each `AppTheme.of(<context>).<member>` of its code said by the theme extensions; the others (no member,
/// a member that isn't a colour or a style) by `AppThemeNames.of(<context>)`. Whether some code still needs it.
fn rewrite(project: &Project, src: &str) -> (String, bool) {
    let n = &Names::STANDARD;
    let call = format!("{}.of(", n.theme);
    if !src.contains(&call) { return (src.to_string(), false); }
    let colors: Vec<String> = project.theme.colors.iter().map(|c| camel(&c.name)).collect();
    let styles: Vec<String> = project.theme.styles.iter().map(|s| camel(&s.name)).collect();
    let mut by_name = false;
    let mut out = String::with_capacity(src.len());
    for (range, part) in parts(src) {
        let text = &src[range.clone()];
        if !matches!(part, Part::Code | Part::Interpolation) { out.push_str(text); continue; }
        let mut at = 0;
        while let Some(found) = text[at..].find(&call) {
            let i = at + found;
            out.push_str(&text[at..i]);
            let start = range.start + i;
            let b = src.as_bytes();
            let after = &text[i + call.len()..];
            let context_len = after.bytes().take_while(|&c| ident_char(c)).count();
            let standalone = start == 0 || !(ident_char(b[start - 1]) || b[start - 1] == b'.');
            if !standalone || context_len == 0 || !after[context_len..].starts_with(')') {
                out.push_str(&call);
                at = i + call.len();
                if standalone { by_name = true; }
                continue;
            }
            let context = &after[..context_len];
            let rest = &after[context_len + 1..];
            let member_len = rest.strip_prefix('.').map(|m| m.bytes().take_while(|&c| ident_char(c)).count()).unwrap_or(0);
            let member = if member_len > 0 { &rest[1..1 + member_len] } else { "" };
            let kind = if colors.iter().any(|c| c == member) { Some("appColors") } else if styles.iter().any(|s| s == member) { Some("appTextStyles") } else { None };
            match kind {
                Some(kind) => {
                    out.push_str(&format!("{context}.{kind}.{member}"));
                    at = i + call.len() + context_len + 1 + 1 + member_len;
                }
                None => {
                    by_name = true;
                    out.push_str(&format!("{}Names.of({context})", n.theme));
                    at = i + call.len() + context_len + 1;
                }
            }
        }
        out.push_str(&text[at..]);
    }
    (out, by_name)
}

/// Whether the code of `src` (not a string's text or a comment) says the word `name`.
fn text_uses(src: &str, name: &str) -> bool {
    src.contains(name) && parts(src).into_iter().any(|(r, p)| {
        let text = &src[r];
        matches!(p, Part::Code | Part::Interpolation) && text.match_indices(name).any(|(i, _)| {
            let b = text.as_bytes();
            (i == 0 || !ident_char(b[i - 1])) && !b.get(i + name.len()).is_some_and(|&c| ident_char(c))
        })
    })
}

/// The custom code's theme, and `AppThemeNames` when some code reads it (a step of `standard::finish`).
pub(crate) fn finish(project: &Project, files: &mut [CodeFile]) {
    let n = &Names::STANDARD;
    let theme_path = format!("lib/{}", n.support(n.theme_file));
    let mut by_name = false;
    let class = format!("{}Names", n.theme);
    for file in files.iter_mut().filter(|f| f.path.ends_with(".dart") && f.path != theme_path) {
        if file.path.starts_with("lib/custom_code/") {
            let (text, needs) = rewrite(project, &file.text);
            file.text = text;
            by_name |= needs;
        }
        // The generator (the chat widget) and the custom code rewritten when the project was opened
        // (codegen::custom_rewrite) say `AppThemeNames.of(context)` themselves.
        by_name |= text_uses(&file.text, &class);
    }
    if by_name {
        if let Some(theme) = files.iter_mut().find(|f| f.path == theme_path) {
            theme.text.push('\n');
            theme.text.push_str(&super::theme::standard_theme_by_name(project));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_theme_is_read_from_its_extensions() {
        let project = Project::blank("Theme");
        let src = "Text('AppTheme.of(context).primary', style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(ctx).primaryText));\nfinal theme = AppTheme.of(context);\nfinal f = AppTheme.of(context).bodyMediumFamily;\n";
        let (out, by_name) = rewrite(&project, src);
        assert!(by_name);
        assert_eq!(out, "Text('AppTheme.of(context).primary', style: context.appTextStyles.bodyMedium.override(color: ctx.appColors.primaryText));\nfinal theme = AppThemeNames.of(context);\nfinal f = AppThemeNames.of(context).bodyMediumFamily;\n");
        assert_eq!(rewrite(&project, "x(AppTheme.of(context).primary);").0, "x(context.appColors.primary);");
        assert!(!rewrite(&project, "x(AppTheme.of(context).primary);").1);
    }
}
