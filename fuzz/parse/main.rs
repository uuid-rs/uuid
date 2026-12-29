use std::str::FromStr;

fn main() {
    uuid_fuzz::main(de);
}

pub fn de(input: &[u8]) {
    use std::str::FromStr;

    let Ok(input) = std::str::from_utf8(input) else {
        return;
    };

    let cases = [
        ("all", uuid::Uuid::from_str(input)),
        ("hyphenated", uuid::fmt::Hyphenated::from_str(input).map(|uuid| uuid.into_uuid())),
        ("simple", uuid::fmt::Simple::from_str(input).map(|uuid| uuid.into_uuid())),
        ("urn", uuid::fmt::Urn::from_str(input).map(|uuid| uuid.into_uuid())),
        ("braced", uuid::fmt::Braced::from_str(input).map(|uuid| uuid.into_uuid())),
    ];

    for (ac, a) in &cases {
        // Ensure parsed UUIDs agree
        for (bc, b) in &cases {
            if let (Some(a), Some(b)) = (a.as_ref().ok().copied(), b.as_ref().ok().copied()) {
                assert_eq!(a, b, "{ac} == {bc}");
            }
        }

        // Ensure error messages are well-formed
        if let Err(err) = a {
            let err = err.to_string();

            'check_err: {
                // ErrorKind::ParseChar
                if let Some(err) = err.strip_prefix("invalid character: ") {
                    // found `{character}` at {index}"

                    let (character, err) = parse(ac, err, "found `", "` at ");
                    let (index, _) = parse(ac, err, "", "");

                    assert!(index < input.len(), "{ac}: index is outside {input:?}: {err}");
                    assert!(input.is_char_boundary(index), "{ac}: index is inside a character in {input:?}: {err}");
                    assert_eq!(input[index..].chars().next(), Some(character), "{ac}: wrong character in {input:?}: {err}");

                    break 'check_err;
                }

                // ErrorKind::ParseGroupCount
                if let Some(err) = err.strip_prefix("invalid group count: ") {
                    // expected 5, found {count}

                    let (count, _) = parse(ac, err, "expected 5, found ", "");

                    assert_ne!(5, count, "{ac}: valid group count for {input:?}: {err}");
                    assert_eq!(input.split('-').count(), count, "{ac}: wrong group count for {input:?}: {err}");

                    break 'check_err;
                }

                // ErrorKind::ParseGroupLength
                if let Some(err) = err.strip_prefix("invalid group length: ") {
                    // in group {group} expected {expected}, found {len}

                    let (group, err) = parse(ac, err, "in group ", " expected ");
                    let (expected, err) = parse(ac, err, "", ", found ");
                    let (len, _) = parse(ac, err, "", "");

                    let uuid = match input.get(..9) {
                        Some(prefix) if prefix.eq_ignore_ascii_case("urn:uuid:") => &input[9..],
                        _ => input
                            .strip_prefix('{')
                            .and_then(|input| input.strip_suffix('}'))
                            .unwrap_or(input),
                    };

                    assert_eq!(Some(&expected), [8, 4, 4, 4, 12].get(group), "{ac}: wrong expected group length for {input:?}: {err}");
                    assert_ne!(expected, len, "{ac}: valid group length for {input:?}: {err}");
                    assert_eq!(uuid.split('-').nth(group).map(str::len), Some(len), "{ac}: wrong group length for {input:?}: {err}");

                    break 'check_err;
                }

                // ErrorKind::ParseLength
                if let Some(err) = err.strip_prefix("invalid length: ") {
                    // found {len}

                    let (len, _) = parse(ac, err, "found ", "");

                    assert_eq!(input.len(), len, "{ac}: wrong length for {input:?}: {err}");

                    break 'check_err;
                }

                // ErrorKind::ParseByteLength
                if let Some(err) = err.strip_prefix("invalid byte length: ") {
                    // found {len}

                    let (len, _) = parse(ac, err, "found ", "");

                    assert_eq!(input.len(), len, "{ac}: wrong byte length for {input:?}: {err}");

                    break 'check_err;
                }

                // ErrorKind::InvalidSystemTime
                if err.starts_with("the system timestamp is invalid: ") {
                    break 'check_err;
                }

                // ErrorKind::ParseOther
                if err == "failed to parse a UUID" {
                    break 'check_err;
                }

                // ErrorKind::ParseInvalidUTF8
                if err == "non-UTF8 input" {
                    break 'check_err;
                }

                // ErrorKind::Nil
                if err == "the UUID is nil" {
                    break 'check_err;
                }

                panic!("unexpected error message: {err}");
            }
        }
    }
}

fn parse<'a, T: FromStr>(case: &str, err: &'a str, prefix: &str, suffix: &str) -> (T, &'a str) {
    let err = if prefix.len() > 0 {
        err.strip_prefix(prefix).unwrap_or_else(|| panic!("{case}: missing value prefix `{prefix}` in {err}"))
    } else {
        err
    };

    let (value, err) = if suffix.len() > 0 {
        err.split_once(suffix).unwrap_or_else(|| panic!("{case}: missing value suffix `{suffix}` in {err}"))
    } else {
        (err, "")
    };

    let value = value
        .parse()
        .unwrap_or_else(|_| panic!("{case}: malformed value {value:?} in error: {err}"));

    (value, err)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial() {
        uuid_fuzz::initial_cases("parse", de);
    }

    #[test]
    fn repro() {
        uuid_fuzz::repro_cases("parse", de);
    }
}
