use std::path::Path;

pub(crate) fn printed_corpus_at(path: &Path) -> String {
    corpus_at(path, "--printed-corpus-stdin")
}

/// Current official corrections replace their source field; retired wording is not a union.
pub(crate) fn current_corpus_at(path: &Path) -> String {
    corpus_at(path, "--corpus-stdin")
}

fn corpus_at(path: &Path, mode: &str) -> String {
    let text = std::fs::read_to_string(path).unwrap_or_else(|error| {
        panic!(
            "storage/cards.jsonl is unreadable at {}: {error} — refusing to pass a gate whose oracle could not be loaded",
            path.display()
        )
    });
    let requested: Vec<_> = crate::cards::all_cards()
        .into_iter()
        .filter(|card| !card.token)
        .map(|card| card.number)
        .collect();
    corpus_from(&text, mode, &requested).unwrap_or_else(|error| panic!("{error}"))
}

fn corpus_from(text: &str, mode: &str, requested: &[&str]) -> Result<String, String> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let mut child = std::process::Command::new("node")
        .arg(format!("{root}/tools/text-sources.mjs"))
        .arg(mode)
        .args(requested)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|error| format!("could not start the official source reader: {error}"))?;
    let mut input = child
        .stdin
        .take()
        .ok_or("official source reader has no stdin")?;
    std::io::Write::write_all(&mut input, text.as_bytes()).map_err(|error| {
        format!("could not send the corpus to the official source reader: {error}")
    })?;
    drop(input);
    let output = child
        .wait_with_output()
        .map_err(|error| format!("could not wait for the official source reader: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "official source reader failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    String::from_utf8(output.stdout)
        .map_err(|error| format!("official source reader returned invalid UTF-8: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use std::collections::BTreeMap;

    fn rows(jsonl: &str) -> BTreeMap<String, Value> {
        jsonl
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| {
                let row: Value = serde_json::from_str(line).expect("valid corpus row");
                (row["card_number"].as_str().unwrap().to_owned(), row)
            })
            .collect()
    }

    #[test]
    fn printed_reader_adds_only_requested_reviewed_cards_and_keeps_existing_rows() {
        let frozen = rows(
            &std::fs::read_to_string(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/data/text-sources/reviewed-corpus/cards.jsonl"
            ))
            .expect("reviewed frozen corpus"),
        );
        let requested = ["P-245", "P-246", "P-247", "P-248", "P-249", "P-250"];
        let added = rows(&corpus_from("", "--printed-corpus-stdin", &requested).unwrap());
        assert_eq!(added.len(), requested.len());
        for number in requested {
            assert_eq!(added[number], frozen[number], "{number}");
        }
        assert!(!added.contains_key("EX13-001"));

        let mut newer = frozen["P-245"].clone();
        newer["localizations"]["ja"]["name"] = "A newer printed name".into();
        newer["localizations"]["ja"]["inherited_effect"] = "A newer printed effect".into();
        let existing = serde_json::to_string(&newer).unwrap();
        let merged =
            rows(&corpus_from(&existing, "--printed-corpus-stdin", &["P-245", "P-246"]).unwrap());
        assert_eq!(merged.len(), 2);
        assert_eq!(merged["P-245"], newer);
        assert_eq!(merged["P-246"], frozen["P-246"]);
    }

    #[test]
    fn printed_reader_rejects_unknown_cards_and_malformed_or_duplicate_rows() {
        for unknown in ["P-226", "UNKNOWN-SOURCE"] {
            let error = corpus_from("", "--printed-corpus-stdin", &[unknown]).unwrap_err();
            assert!(error.contains("official card data missing"), "{error}");
        }
        for malformed in [
            "not json",
            "{}",
            "{\"card_number\":\"TEST\",\"localizations\":[]}",
        ] {
            assert!(corpus_from(malformed, "--printed-corpus-stdin", &[]).is_err());
        }
        let duplicate = "{\"card_number\":\"TEST\",\"localizations\":{}}\n{\"card_number\":\"TEST\",\"localizations\":{}}";
        assert!(
            corpus_from(duplicate, "--printed-corpus-stdin", &[])
                .unwrap_err()
                .contains("Duplicate card number")
        );
    }
}
