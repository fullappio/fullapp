use crate::core::model::Project;
use crate::core::project_setting::Key;
use sha1::{Digest, Sha1};

fn dart_trim(value: &str) -> &str {
    value.trim_matches(|c: char| (c.is_whitespace() && c != '\u{0085}') || c == '\u{feff}')
}

pub fn deployment_hash(p: &Project, keys: &[Key], tail: Option<&str>) -> String {
    let mut input = String::new();
    for key in keys {
        input.push_str(dart_trim(key.str(p)));
    }
    if let Some(tail) = tail {
        input.push_str(dart_trim(tail));
    }
    format!("{:x}", Sha1::digest(input.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::project_setting::{braintree, mux, onesignal, razorpay};

    #[test]
    fn recovered_deployment_hashes_use_trimmed_ordered_credentials() {
        let mut p = Project::blank("Hash");
        let braintree_keys = [braintree::SANDBOX_MERCHANT, braintree::SANDBOX_PUBLIC_KEY, braintree::SANDBOX_PRIVATE_KEY, braintree::PRODUCTION_MERCHANT, braintree::PRODUCTION_PUBLIC_KEY, braintree::PRODUCTION_PRIVATE_KEY];
        for (key, value) in braintree_keys.iter().zip([" a ", "b", "c", "d", "e", " f "]) {
            key.set(&mut p, value);
        }
        let hash = deployment_hash(&p, &braintree_keys, None);
        assert_eq!(hash, "1f8ac10f23c5b5bc1167bda84b833e5c057a77d2");
        braintree::SANDBOX_TOKENIZATION.set(&mut p, "ignored-by-original-hash");
        braintree::SANDBOX.set(&mut p, false);
        assert_eq!(deployment_hash(&p, &braintree_keys, None), hash);
        braintree::PRODUCTION_PRIVATE_KEY.set(&mut p, "changed");
        assert_ne!(deployment_hash(&p, &braintree_keys, None), hash);
        for (keys, tail) in [
            (vec![razorpay::TEST_KEY, razorpay::TEST_SECRET, razorpay::PRODUCTION_KEY, razorpay::PRODUCTION_SECRET], None),
            (vec![mux::TOKEN_ID, mux::TOKEN_SECRET], None),
            (vec![onesignal::APP_ID, onesignal::API_KEY, onesignal::ORGANIZATION_KEY], Some("[]")),
        ] {
            let input: String = keys.iter().enumerate().map(|(i, key)| {
                let value = char::from(b'a' + i as u8).to_string();
                key.set(&mut p, format!(" {value} "));
                value
            }).collect();
            let expected = format!("{input}{}", tail.unwrap_or(""));
            assert_eq!(deployment_hash(&p, &keys, tail), format!("{:x}", Sha1::digest(expected.as_bytes())));
        }
        assert_eq!(dart_trim("\u{feff} key \u{feff}"), "key");
        assert_eq!(dart_trim("\u{0085}key\u{0085}"), "\u{0085}key\u{0085}");
    }
}
