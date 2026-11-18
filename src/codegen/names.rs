//! Dart names made from the project's names: snake_case files, camelCase fields, PascalCase classes.


pub fn snake(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 && !out.ends_with('_') {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        } else if c.is_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('_') {
            out.push('_');
        }
    }
    out.trim_matches('_').to_string()
}

pub fn camel(name: &str) -> String {
    let mut out = String::new();
    let mut up = false;
    for (i, c) in name.chars().enumerate() {
        if !c.is_alphanumeric() {
            up = true;
            continue;
        }
        if i == 0 {
            out.extend(c.to_lowercase());
        } else if up {
            out.extend(c.to_uppercase());
            up = false;
        } else {
            out.push(c);
        }
    }
    out
}

pub fn pascal(name: &str) -> String {
    let c = camel(name);
    let mut ch = c.chars();
    match ch.next() {
        Some(f) => f.to_uppercase().collect::<String>() + ch.as_str(),
        None => "Page".into(),
    }
}
