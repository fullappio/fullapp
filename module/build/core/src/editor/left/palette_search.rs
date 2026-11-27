//! Installed 7.2.41 named-item search: 0x1f58ab4 / 0x1f58c7c.
//! Scorer 0x1497740, Jaro-Winkler 0x1497d1c, strict filter 0x14ab8d8.
//! See MECHANICS.md and evidence/deep-function-pass20261111 for original bytes.

pub const MATCH_THRESHOLD: f64 = 2.0; // Boxed Double at PP+0x23bb0.

/// ReCase 0xecfb0 and 0x15b6404. Its uppercase boundary is ASCII [A-Z].
fn sentence_case(name: &str) -> String {
    let chars: Vec<_> = name.chars().collect();
    let all_caps = name == name.to_uppercase();
    let separator = |c| matches!(c, ' ' | '.' | '/' | '_' | '\\' | '-');
    let mut words = Vec::new();
    let mut word = String::new();
    for (i, ch) in chars.iter().copied().enumerate() {
        if separator(ch) { continue; }
        word.push_str(ch.to_string().trim());
        let next = chars.get(i + 1).copied();
        if next.is_none_or(|c| separator(c) || (c.is_ascii_uppercase() && !all_caps)) {
            words.push(std::mem::take(&mut word).to_lowercase());
        }
    }
    if let Some(first) = words.first_mut() {
        if let Some(ch) = first.chars().next() {
            first.replace_range(..ch.len_utf8(), &ch.to_uppercase().to_string());
        }
    }
    words.join(" ")
}

/// The original stores exactly these five terms, each with zero penalty.
fn terms(name: &str) -> [String; 5] {
    let packed = name.replace(' ', "");
    [name.into(), sentence_case(name), name.to_lowercase(), packed.clone(), packed.to_lowercase()]
}

/// Preserve Dart String length/index semantics, including supplementary characters.
fn len(text: &str) -> usize { text.encode_utf16().count() }

fn jaro_winkler(first: &str, second: &str) -> f64 {
    let a: Vec<_> = first.encode_utf16().collect();
    let b: Vec<_> = second.encode_utf16().collect();
    if a.is_empty() || b.is_empty() { return 0.0; }
    if a == b { return 1.0; }
    // This original uses the first string's length, not max(a.len(), b.len()).
    let distance = a.len().div_ceil(2) - 1;
    let mut matched_a = vec![false; a.len()];
    let mut matched_b = vec![false; b.len()];
    let mut matches = 0;
    for i in 0..a.len() {
        let start = i.saturating_sub(distance);
        let end = (i + distance).min(b.len() - 1);
        for j in start..=end {
            if !matched_b[j] && a[i] == b[j] {
                matched_a[i] = true;
                matched_b[j] = true;
                matches += 1;
                break;
            }
        }
    }
    if matches == 0 { return 0.0; }
    let mut k = 0;
    let mut transpositions = 0;
    for i in 0..a.len() {
        if !matched_a[i] { continue; }
        while !matched_b[k] { k += 1; }
        transpositions += usize::from(a[i] != b[k]);
        k += 1;
    }
    let m = matches as f64;
    let jaro = (m / a.len() as f64 + m / b.len() as f64
        + (m - transpositions as f64 / 2.0) / m) / 3.0;
    let prefix = a.iter().zip(&b).take(4).take_while(|(a,b)| a == b).count();
    jaro + prefix as f64 * 0.1 * (1.0 - jaro)
}

fn score_term(query: &str, term: &str, always_match_prefix: bool) -> f64 {
    // These checks deliberately precede case folding in the original.
    if len(term) == 1 { return if query.starts_with(term) { 0.0 } else { 4.0 }; }
    if always_match_prefix && term.starts_with(query) { return 0.0; }
    let query = query.to_lowercase();
    let term = term.to_lowercase();
    if query == term { return 0.0; }
    let initial = (1.0 - jaro_winkler(&query, &term)) * len(&query) as f64;
    if !term.contains(' ') { return initial; }
    let fraction = len(&query) as f64 / len(&term) as f64;
    if term.starts_with(&query) { return 0.05_f64.max(0.5 - fraction); }
    if term.contains(&query) { return 0.05_f64.max(0.7 - fraction); }
    let words: Vec<_> = term.split(' ').collect();
    let word_score = words.iter().filter(|word| len(word) > 1)
        .map(|word| ((words.len() + 1) as f64).sqrt() * (0.1 + score_term(&query, word, false)))
        .reduce(f64::min);
    let Some(word_score) = word_score else { return 0.0; };
    let packed = score_term(&query.replace(' ', ""), &term.replace(' ', ""), false);
    initial.min(word_score).min(packed)
}

pub fn named_score(name: &str, query: &str) -> f64 {
    terms(name).iter().map(|term| score_term(query, term, true)).fold(f64::INFINITY, f64::min)
}

/// main.dart's action chooser (0x2340a58 / 0x1939838) indexes one raw
/// action name, with no prefix override, and calls fastSearch at PP+0x23bb0.
/// Empty input retains source order; stable score ties are a local choice.
pub fn action_items<'a, T>(items: impl Iterator<Item=&'a T>, name: impl Fn(&T) -> &str, query: &str) -> Vec<&'a T> {
    if query.is_empty() { return items.collect(); }
    let mut ranked: Vec<_> = items.filter_map(|item| {
        let score = score_term(query, name(item), false);
        (score < MATCH_THRESHOLD).then_some((item, score))
    }).collect();
    ranked.sort_by(|a,b| a.1.total_cmp(&b.1));
    ranked.into_iter().map(|(item,_)|item).collect()
}

// Variable hierarchy: 0x16125dc calls fastSearch with PP+0x1d808 = 1.0.
// Unlike named items, fromTerms (0x230d9a0 / 0x1498680) uses each display
// name/alias as-is and term-score-map 0x14976ac passes alwaysMatchPrefix=false.
pub const VARIABLE_MATCH_THRESHOLD: f64 = 1.0;

pub fn variable_matches(name: &str, query: &str) -> bool {
    // _filterHierarchy 0x161279c retains literal name/alias matches as well
    // as fuzzy hits, and keeps their descendants in hierarchy order.
    query.is_empty() || name.to_lowercase().contains(&query.to_lowercase())
        || score_term(query, name, false) < VARIABLE_MATCH_THRESHOLD
}

/// Empty input keeps source order. Otherwise lower scores appear first.
/// Stable ties are a local adapter choice; Dart List.sort does not promise them.
pub fn named_items<'a, T>(items: impl Iterator<Item=&'a T>, name: impl Fn(&T) -> &str, query: &str) -> Vec<&'a T> {
    if query.is_empty() { return items.collect(); }
    let mut ranked: Vec<_> = items.filter_map(|item| {
        let score = named_score(name(item), query);
        (score < MATCH_THRESHOLD).then_some((item, score))
    }).collect();
    ranked.sort_by(|a,b| a.1.total_cmp(&b.1));
    ranked.into_iter().map(|(item,_)|item).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn action_chooser_matches_independently_executed_single_term_fast_search() {
        let reference: serde_json::Value = serde_json::from_str(include_str!("../../../../../../evidence/file-settings-functions20261112/reference-vectors.json")).unwrap();
        let rows=reference["vectors"].as_array().unwrap();
        assert_eq!(rows.len(),135);
        for row in rows {
            let name=row["name"].as_str().unwrap();
            let query=row["query"].as_str().unwrap();
            let score=score_term(query,name,false);
            assert!((score-row["score"].as_f64().unwrap()).abs()<1e-12,"{name:?}/{query:?}");
            let items=[name];
            assert_eq!(!action_items(items.iter(),|n|n,query).is_empty(),row["included"].as_bool().unwrap());
        }
        let names=["initializeApp","finalizeApp","resetCache","fetchProfile","ProfileHeader","Profile Header","aaaa","f","😀 Panel"];
        for (query,expected) in reference["orders"].as_object().unwrap() {
            let actual=action_items(names.iter(),|n|n,query);
            let expected:Vec<_>=expected.as_array().unwrap().iter().map(|v|v.as_str().unwrap()).collect();
            let mut members:Vec<_>=actual.iter().map(|n|**n).collect();
            let mut expected_members=expected.clone();
            members.sort();expected_members.sort();
            assert_eq!(members,expected_members,"{query:?}");
            if query.is_empty() { assert_eq!(actual,names.iter().collect::<Vec<_>>()); }
            else {
                let actual_scores:Vec<_>=actual.iter().map(|n|score_term(query,n,false)).collect();
                let expected_scores:Vec<_>=expected.iter().map(|n|score_term(query,n,false)).collect();
                assert_eq!(actual_scores,expected_scores,"{query:?}");
            }
        }
        assert_eq!(score_term("zz","aaaa",false),2.0);
        assert!(action_items(["aaaa"].iter(),|n|n,"zz").is_empty());
        assert_eq!(score_term("init","initializeApp",true),0.0);
        assert!(score_term("init","initializeApp",false)>0.0);
    }

    #[test]
    fn original_five_terms_and_sentence_boundaries() {
        assert_eq!(terms("ProfileHeader"), ["ProfileHeader", "Profile header", "profileheader", "ProfileHeader", "profileheader"]);
        assert_eq!(sentence_case("HTTPServer"), "H t t p server");
        assert_eq!(sentence_case("HTTP_SERVER"), "Http server");
        assert_eq!(sentence_case(" user.profile-card/path\\part "), "User profile card path part");
        assert_eq!(named_score("Credit Card", "creditcard"), 0.0);
        assert_eq!(named_score("ProfileHeader", "profile header"), 0.0);
    }

    #[test]
    fn recovered_numeric_score_rules() {
        assert!((jaro_winkler("martha", "marhta") - 0.9611111111111111).abs() < 1e-12);
        assert_eq!(jaro_winkler("", ""), 0.0);
        assert_eq!(jaro_winkler("😀", "😀"), 1.0);
        assert_eq!(len("😀"), 2);
        assert_eq!(score_term("flo", "floatingActionButton", true), 0.0);
        assert_eq!(score_term("floating", "f", true), 0.0);
        assert_eq!(score_term("Floating", "f", true), 4.0);
        assert_eq!(score_term("one", "one two", false), 0.5 - 3.0 / 7.0);
        assert_eq!(score_term("two", "one two", false), 0.7 - 3.0 / 7.0);
    }

    #[test]
    fn named_results_use_original_threshold_and_score_order() {
        let names = ["ProfileGallery", "Unrelated", "ProfileHeader", "Profile Header", "zzzzzzzz"];
        let found = named_items(names.iter(), |name|name, "profile header");
        assert_eq!(found[..2], [&"ProfileHeader", &"Profile Header"]);
        assert!(!found.contains(&&"zzzzzzzz"));
        assert!(named_score("ProfileHeader", "profil hedar") < MATCH_THRESHOLD);
        assert_eq!(named_items(names.iter(), |name|name, ""), names.iter().collect::<Vec<_>>());
        // The filter is strictly < 2, so a score at the threshold is excluded.
        assert_eq!(score_term("zz", "aaaa", true), MATCH_THRESHOLD);
        assert!(named_items(["aaaa"].iter(), |name|name, "zz").is_empty());
    }

    #[test]
    fn matches_independently_executed_dart_source_vectors() {
        let reference: serde_json::Value = serde_json::from_str(include_str!("../../../../../../evidence/deep-function-pass20261111/reference-vectors.json")).unwrap();
        let vectors = reference["vectors"].as_array().unwrap();
        assert_eq!(vectors.len(), 171);
        for row in vectors {
            let name = row["name"].as_str().unwrap();
            let query = row["query"].as_str().unwrap();
            let actual = named_score(name, query);
            let expected = row["score"].as_f64().unwrap();
            assert!((actual-expected).abs() < 1e-12, "{name:?} / {query:?}: {actual} != {expected}");
            assert_eq!(actual < MATCH_THRESHOLD, row["included"].as_bool().unwrap());
        }
    }

    #[test]
    fn variable_hierarchy_matches_upstream_with_its_own_options() {
        let reference: serde_json::Value = serde_json::from_str(include_str!("../../../../../../evidence/picker-search-deep20261112/reference-vectors.json")).unwrap();
        let vectors = reference["vectors"].as_array().unwrap();
        assert_eq!(vectors.len(), 190);
        for row in vectors {
            let name = row["name"].as_str().unwrap();
            let query = row["query"].as_str().unwrap();
            let actual = score_term(query, name, false);
            assert!((actual-row["score"].as_f64().unwrap()).abs() < 1e-12,
                "{name:?}/{query:?}: {actual}");
            assert_eq!(variable_matches(name, query), row["included"].as_bool().unwrap(),
                "{name:?}/{query:?}");
        }
        assert!(!variable_matches("aaaa", "z"), "A score exactly 1.0 is excluded");
        assert!(variable_matches("Screen Width", "scren widht"));
        assert!(variable_matches("Global Properties", "globl propertes"));
    }
}


