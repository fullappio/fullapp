//! Small forms of the code the generator writes, said as `flutter_lints` asks (PLAN_CODE_PROPRE.md phase 6): a step
//! of `standard::finish` over every file the generator writes (not the person's custom code). Each rewrite gives the
//! same value:
//!
//! - `'Bearer ${token}'` → `'Bearer $token'` when the next character can't continue the name
//!   (`unnecessary_brace_in_string_interps`: API calls' URLs, headers and bodies);
//! - `'${result}'`, a string that is only a local name, → `result.toString()` (`unnecessary_string_interpolations`:
//!   an action's output shown in a text);
//! - `dynamic chat = null;` → `dynamic chat;` (`avoid_init_to_null`: page state and app state without a value).

use super::standard::{parts, Part};
use super::CodeFile;

pub(super) fn finish(files: &mut [CodeFile]) {
    for file in files.iter_mut().filter(|f| f.path.ends_with(".dart") && !f.path.starts_with("lib/custom_code/")) {
        let text = simple_interpolations(&file.text);
        let text = no_null_initializers(&text);
        file.text = text;
    }
}

fn ident_char(c: char) -> bool { c.is_ascii_alphanumeric() || c == '_' }

/// A local name, as an interpolation of it can be shortened (`$name`): no member, no `$`.
fn is_name(code: &str) -> bool {
    code.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') && code.chars().all(ident_char) && code != "this"
}

/// `${name}` → `$name` when what follows can't continue the name; `'${name}'` alone → `name.toString()`.
pub(crate) fn simple_interpolations(src: &str) -> String {
    if !src.contains("${") { return src.to_string(); }
    let mut parts: Vec<(String, Part)> = parts(src).into_iter().map(|(r, p)| (src[r].to_string(), p)).collect();
    for i in 0..parts.len() {
        if parts[i].1 != Part::Text || !parts[i].0.ends_with("${") { continue; }
        let (Some((name, Part::Interpolation)), Some((after, Part::Text))) = (parts.get(i + 1).cloned(), parts.get(i + 2).cloned()) else { continue };
        if !is_name(&name) || !after.starts_with('}') { continue; }
        let quote = parts[i].0[..parts[i].0.len() - 2].to_string();
        if (quote == "'" || quote == "\"") && after == format!("}}{quote}") {
            // The whole string is the name: its text.
            parts[i].0 = format!("{name}.toString()");
            parts[i + 1].0.clear();
            parts[i + 2].0.clear();
        } else if !after[1..].starts_with(ident_char) {
            let text = &parts[i].0;
            parts[i].0 = format!("{}$", &text[..text.len() - 2]);
            parts[i + 2].0 = after[1..].to_string();
        }
    }
    parts.into_iter().map(|(text, _)| text).collect()
}

/// A field or a variable declared nullable (`dynamic`, `T?`) with `= null`: the same without it.
pub(crate) fn no_null_initializers(src: &str) -> String {
    static NULL_INIT: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"(?m)^(\s*(?:late\s+)?(?:dynamic|[A-Za-z_][\w<>, ]*\?)\s+[A-Za-z_]\w*)\s*=\s*null;").unwrap());
    if !src.contains(" = null;") { return src.to_string(); }
    NULL_INIT.replace_all(src, "$1;").into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interpolations_and_null_initializers() {
        assert_eq!(simple_interpolations("headers: {'Authorization': 'Bearer ${bearerAuth}', 'x': '${a}b ${c.d} ${e}.f'}, body: '{\"refs\": \"${refs}\"}', t: Text('${actionResult}'), u: '${x}y'"),
            "headers: {'Authorization': 'Bearer $bearerAuth', 'x': '${a}b ${c.d} $e.f'}, body: '{\"refs\": \"$refs\"}', t: Text(actionResult.toString()), u: '${x}y'");
        // A comment and a raw string don't change.
        assert_eq!(simple_interpolations("// '${a}'\nr'${b}'"), "// '${a}'\nr'${b}'");
        assert_eq!(no_null_initializers("  dynamic chat = null;\n  String? name = null;\n  final x = null;\n  Map<String, int>? m = null;\n"),
            "  dynamic chat;\n  String? name;\n  final x = null;\n  Map<String, int>? m;\n");
    }
}
