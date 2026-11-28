//! DCG deck codec — encode/decode Digimon Card Game (2020) decks to the
//! community "DCG…" deck-code string (heroi.cc compatible).
//!
//! Wire-format reference: niamu/digimon-card-game; attribution is in NOTICE.md.
//! We emit version 5 and decode versions 0–5 for import compatibility. The format:
//! - string = `"DCG"` + URL-safe base64 (no padding)
//! - byte0 = `version<<4 | egg_card_count` (v3–4 also pack `language<<3`)
//! - byte1 = checksum (sum of the card-region bytes, low 8 bits)
//! - byte2 = name length (v5: `language<<6 | len&0x3F`)
//! - v≥2: sideboard byte (v≥4: bit7 = has icon, low 7 = sideboard count)
//! - card groups (eggs, then deck, then sideboard), each: base36 set name
//!   (bit7 = continue), `padding-1<<6 | count` (varint carry), then per card a
//!   `count-1` byte and `parallel<<5 | number-offset` (varint carry)
//! - name UTF-8 appended at the tail (v≥4: icon = first 8 chars of the name)

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};

const PREFIX: &str = "DCG";
const VERSION: u32 = 5;

/// One card entry in a deck.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Card {
    pub number: String,
    pub count: u32,
    #[serde(rename = "parallel-id", default, skip_serializing_if = "is_zero")]
    pub parallel_id: u32,
}

fn is_zero(v: &u32) -> bool {
    *v == 0
}

/// A decoded deck (mirrors the heroi.cc deck JSON shape).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Deck {
    #[serde(default)]
    pub name: String,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(rename = "digi-eggs", default)]
    pub digi_eggs: Vec<Card>,
    #[serde(default)]
    pub deck: Vec<Card>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sideboard: Vec<Card>,
}

fn default_language() -> String {
    "en".to_string()
}

#[derive(Debug, thiserror::Error)]
pub enum CodecError {
    #[error("deck code must start with 'DCG'")]
    BadPrefix,
    #[error("invalid base64")]
    Base64(#[from] base64::DecodeError),
    #[error("unexpected end of data")]
    UnexpectedEnd,
    #[error("checksum mismatch")]
    Checksum,
    #[error("unsupported deck version {0}")]
    UnsupportedVersion(u32),
    #[error("invalid card number {0:?}")]
    BadCardNumber(String),
    #[error("invalid UTF-8 in deck name")]
    Utf8,
}

// --- base36 (0-9A-Z) ---

fn char_to_base36(c: char) -> u8 {
    match c {
        '0'..='9' => c as u8 - b'0',
        'A'..='Z' => c as u8 - b'A' + 10,
        _ => 0,
    }
}

fn base36_to_char(v: u8) -> char {
    match v {
        0..=9 => (b'0' + v) as char,
        10..=35 => (b'A' + v - 10) as char,
        _ => '0',
    }
}

// --- language ---

fn language_number(lang: &str) -> u32 {
    match lang {
        "ja" => 0,
        "zh-Hans" => 2,
        "ko" => 3,
        _ => 1, // en
    }
}

fn language_code(num: u32) -> String {
    match num {
        0 => "ja",
        2 => "zh-Hans",
        3 => "ko",
        _ => "en",
    }
    .to_string()
}

// --- varint with high-bit carry ---

/// Low `bits-1` value bits, plus the top bit set when `value` overflows them.
fn bits_with_carry(value: u32, bits: u32) -> u32 {
    let limit = 1u32 << (bits - 1);
    let mut r = value & (limit - 1);
    if value >= limit {
        r |= limit;
    }
    r
}

/// Append the bits of `value` that didn't fit in the first `already_written`-bit
/// field, in 7-bit chunks with a continue bit.
fn append_rest(out: &mut Vec<u8>, value: u32, already_written: u32) {
    let mut remaining = value >> (already_written - 1);
    while remaining > 0 {
        out.push(bits_with_carry(remaining, 8) as u8);
        remaining >>= 7;
    }
}

// --- encode (version 5) ---

struct Group {
    set: String,
    padding: u32,
    cards: Vec<Card>,
}

fn split_number(number: &str) -> Result<(String, String), CodecError> {
    let (set, num) = number
        .split_once('-')
        .ok_or_else(|| CodecError::BadCardNumber(number.to_string()))?;
    if num.is_empty() || !num.bytes().all(|b| b.is_ascii_digit()) {
        return Err(CodecError::BadCardNumber(number.to_string()));
    }
    Ok((set.to_string(), num.to_string()))
}

fn group_cards(cards: &[Card]) -> Result<Vec<Group>, CodecError> {
    let mut sorted = cards.to_vec();
    sorted.sort_by(|a, b| {
        a.number
            .cmp(&b.number)
            .then(a.parallel_id.cmp(&b.parallel_id))
    });
    let mut out: Vec<Group> = Vec::new();
    for c in sorted {
        let (set, num) = split_number(&c.number)?;
        let padding = num.len() as u32;
        match out.last_mut() {
            Some(g) if g.set == set && g.padding == padding => g.cards.push(c),
            _ => out.push(Group {
                set,
                padding,
                cards: vec![c],
            }),
        }
    }
    Ok(out)
}

fn truncate_to_bytes(s: &str, max: usize) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        if out.len() + ch.len_utf8() > max {
            break;
        }
        out.push(ch);
    }
    out
}

/// Encode a deck to a `"DCG…"` deck code (codec version 5).
pub fn encode(deck: &Deck) -> Result<String, CodecError> {
    let lang_num = language_number(&deck.language);
    let mut out: Vec<u8> = Vec::new();

    // header
    let egg_count = (deck.digi_eggs.len() as u32) & 0x0F;
    out.push(((VERSION << 4) | egg_count) as u8);
    out.push(0); // checksum placeholder

    // name (icon is prefixed into the name, left-padded to 8 chars)
    let mut name = deck.name.clone();
    if let Some(icon) = &deck.icon {
        let mut ic = icon.clone();
        while ic.chars().count() < 8 {
            ic.push(' ');
        }
        name = format!("{ic}{}", deck.name);
    }
    // The length field is the BYTE length of the appended UTF-8 name — decode
    // uses it as a byte offset to split the card region from the name tail
    // (`bytes.len() - name_len`, `remaining() > name_len`). A multibyte name
    // (ja/zh/ko — the format has a language field for exactly these) must count
    // bytes, not chars, or the boundary lands mid-name and checksum fails.
    let name = truncate_to_bytes(&name, 0x3F);
    let name_len = name.len() as u32;
    out.push(((lang_num << 6) | (name_len & 0x3F)) as u8);
    let header_size = out.len();

    // sideboard byte (bit7 = has icon)
    let mut sb = deck.sideboard.len() as u32;
    if deck.icon.is_some() {
        sb |= 0x80;
    }
    out.push(sb as u8);

    // grouped cards: eggs, then deck, then sideboard
    let mut groups = group_cards(&deck.digi_eggs)?;
    groups.extend(group_cards(&deck.deck)?);
    groups.extend(group_cards(&deck.sideboard)?);
    for g in &groups {
        let chars: Vec<char> = g.set.chars().collect();
        for (i, ch) in chars.iter().enumerate() {
            let mut b = char_to_base36(*ch);
            if i + 1 < chars.len() {
                b |= 0x80;
            }
            out.push(b);
        }
        let count = g.cards.len() as u32;
        out.push((((g.padding - 1) << 6) | bits_with_carry(count, 6)) as u8);
        append_rest(&mut out, count, 6);

        let mut prev = 0u32;
        for c in &g.cards {
            let (_, num) = split_number(&c.number)?;
            let n: u32 = num
                .parse()
                .map_err(|_| CodecError::BadCardNumber(c.number.clone()))?;
            let offset = n.wrapping_sub(prev);
            out.push((c.count - 1) as u8);
            out.push(((c.parallel_id << 5) | bits_with_carry(offset, 5)) as u8);
            append_rest(&mut out, offset, 5);
            prev = n;
        }
    }

    // checksum over the card region, then append the name
    let checksum: u32 = out[header_size..].iter().map(|&b| b as u32).sum::<u32>() & 0xFF;
    out.extend_from_slice(name.as_bytes());
    out[1] = checksum as u8;

    Ok(format!("{PREFIX}{}", URL_SAFE_NO_PAD.encode(&out)))
}

// --- decode (versions 0–5) ---

struct Cursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn u8(&mut self) -> Result<u32, CodecError> {
        let b = *self.bytes.get(self.pos).ok_or(CodecError::UnexpectedEnd)?;
        self.pos += 1;
        Ok(b as u32)
    }
    fn take(&mut self, n: usize) -> Result<&'a [u8], CodecError> {
        let end = self.pos + n;
        let s = self
            .bytes
            .get(self.pos..end)
            .ok_or(CodecError::UnexpectedEnd)?;
        self.pos = end;
        Ok(s)
    }
    fn remaining(&self) -> usize {
        self.bytes.len().saturating_sub(self.pos)
    }
}

fn read_bits(byte: u32, mask_bits: u32, shift: u32, out_bits: u32) -> u32 {
    ((byte & ((1 << mask_bits) - 1)) << shift) | out_bits
}

fn is_carry(byte: u32, mask_bits: u32) -> bool {
    byte & (1 << mask_bits) != 0
}

fn read_encoded_u32(
    mut base: u32,
    current_byte: u32,
    mut delta_shift: u32,
    cur: &mut Cursor,
) -> Result<u32, CodecError> {
    if delta_shift - 1 == 0 || is_carry(current_byte, delta_shift - 1) {
        loop {
            let next = cur.u8()?;
            base = read_bits(next, 7, delta_shift - 1, base);
            if !is_carry(next, 7) {
                break;
            }
            delta_shift += 7;
        }
        Ok(base)
    } else {
        Ok(read_bits(current_byte, delta_shift - 1, 0, 0))
    }
}

fn deserialize_card(
    version: u32,
    cur: &mut Cursor,
    set: &str,
    padding: usize,
    prev: u32,
) -> Result<(u32, Card), CodecError> {
    let first = cur.u8()?;
    let count = if version == 0 {
        (first >> 6) + 1
    } else {
        first + 1
    };
    let current = if version == 0 { first } else { cur.u8()? };
    let parallel = if version == 0 {
        (current >> 3) & 0x07
    } else {
        current >> 5
    };
    let delta_shift = if version == 0 { 3 } else { 5 };
    let base = read_bits(current, delta_shift - 1, 0, 0);
    let inc = read_encoded_u32(base, current, delta_shift, cur)?;
    let n = prev + inc;
    let card = Card {
        number: format!("{set}-{n:0width$}", width = padding),
        count,
        parallel_id: parallel,
    };
    Ok((n, card))
}

/// Decode a `"DCG…"` deck code into a [`Deck`].
pub fn decode(s: &str) -> Result<Deck, CodecError> {
    let code = s.strip_prefix(PREFIX).ok_or(CodecError::BadPrefix)?;
    let bytes = URL_SAFE_NO_PAD.decode(code)?;
    let mut cur = Cursor {
        bytes: &bytes,
        pos: 0,
    };

    let v_and_egg = cur.u8()?;
    let version = v_and_egg >> 4;
    if version > VERSION {
        return Err(CodecError::UnsupportedVersion(version));
    }
    let egg_mask = if (3..=4).contains(&version) {
        0x07
    } else {
        0x0F
    };
    let egg_count = (v_and_egg & egg_mask) as usize;
    let checksum = cur.u8()?;
    let mut name_len = cur.u8()?;
    let lang_num = if version >= 5 {
        name_len >> 6
    } else {
        (v_and_egg >> 3) & 0x01
    };
    if version >= 5 {
        name_len &= 0x3F;
    }
    let name_len = name_len as usize;
    let language = language_code(lang_num);

    let header_size = cur.pos;
    let total_card_bytes = (bytes.len() - header_size)
        .checked_sub(name_len)
        .ok_or(CodecError::UnexpectedEnd)?;
    let computed: u32 = bytes[header_size..header_size + total_card_bytes]
        .iter()
        .map(|&b| b as u32)
        .sum::<u32>()
        & 0xFF;
    if checksum != computed {
        return Err(CodecError::Checksum);
    }

    let sideboard_byte = if version >= 2 { cur.u8()? } else { 0 };
    let has_icon = version >= 4 && (sideboard_byte >> 7) > 0;
    let sideboard_count = if version >= 4 {
        (sideboard_byte & 0x7F) as usize
    } else {
        sideboard_byte as usize
    };

    let mut cards: Vec<Card> = Vec::new();
    while cur.remaining() > name_len {
        let set = if version == 0 {
            std::str::from_utf8(cur.take(4)?)
                .map_err(|_| CodecError::Utf8)?
                .trim()
                .to_string()
        } else {
            let mut s = String::new();
            let mut b = cur.u8()?;
            s.push(base36_to_char((b & 0x3F) as u8));
            while b >> 7 != 0 {
                b = cur.u8()?;
                s.push(base36_to_char((b & 0x3F) as u8));
            }
            s
        };
        let pad_and_count = cur.u8()?;
        let padding = ((pad_and_count >> 6) + 1) as usize;
        let set_count = if version >= 2 {
            read_encoded_u32(pad_and_count, pad_and_count, 6, &mut cur)?
        } else {
            pad_and_count & 0x3F
        };

        let mut prev = 0u32;
        for _ in 0..set_count {
            let (n, card) = deserialize_card(version, &mut cur, &set, padding, prev)?;
            prev = n;
            cards.push(card);
        }
    }

    let mut name = std::str::from_utf8(&bytes[cur.pos..])
        .map_err(|_| CodecError::Utf8)?
        .trim()
        .to_string();

    let total = cards.len();
    let main_end = total
        .checked_sub(sideboard_count)
        .ok_or(CodecError::UnexpectedEnd)?;
    let digi_eggs = cards[..egg_count.min(total)].to_vec();
    let deck_cards = cards[egg_count.min(main_end)..main_end].to_vec();
    let sideboard = if version >= 2 && sideboard_count > 0 {
        cards[main_end..].to_vec()
    } else {
        vec![]
    };

    let mut icon = None;
    if has_icon {
        let chars: Vec<char> = name.chars().collect();
        let ic: String = chars.iter().take(8).collect();
        name = chars.iter().skip(8).collect::<String>().trim().to_string();
        icon = Some(ic.trim().to_string());
    }

    Ok(Deck {
        name,
        language,
        icon,
        digi_eggs,
        deck: deck_cards,
        sideboard,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_codes_keep_all_fields_and_canonical_output() {
        let fixture: serde_json::Value =
            serde_json::from_str(include_str!("../tests/fixtures/legacy_codes.json")).unwrap();
        let decks = fixture["decks"].as_array().unwrap();
        assert_eq!(decks.len(), 6);
        for row in decks {
            let deck = decode(row["code"].as_str().unwrap()).unwrap();
            assert_eq!(serde_json::to_value(&deck).unwrap(), row["decoded"]);
            assert_eq!(
                encode(&deck).unwrap(),
                row["canonical_v5"].as_str().unwrap()
            );
        }
        let invalid = fixture["invalid"].as_array().unwrap();
        assert_eq!(invalid.len(), 7);
        for row in invalid {
            assert_eq!(
                decode(row["code"].as_str().unwrap())
                    .unwrap_err()
                    .to_string(),
                row["error"].as_str().unwrap()
            );
        }
    }

    fn card(number: &str, count: u32) -> Card {
        Card {
            number: number.to_string(),
            count,
            parallel_id: 0,
        }
    }
    fn pcard(number: &str, count: u32, p: u32) -> Card {
        Card {
            number: number.to_string(),
            count,
            parallel_id: p,
        }
    }

    // Reference vectors from the niamu codec test suite.
    const V1_ST1: &str = "DCGETsdnJ0BQQMBnJ0BTwMCAwEDAQMBAwEBAQMBAwEBAQEBAwEDAQMBAQEBAVN0YXJ0ZXIgRGVjaywgR2FpYSBSZWQgW1NULTFd";
    const V5_ZH: &str = "DCGUsC_h4udAoEDAZydAUEAAYudAYQACQMKAQEBMQSLnQKBAxABi50DhQMIAwUCAwECAwGLnQOBAhgEnJ0BRgMCAwECAwABAiABCUJBQ0stMDAxX19fX19fX19fX19fX19fX19fX19fX19fX19fX19fX19fX19fX19fX19fX19fX19fX19fX19fXw";

    #[test]
    fn decode_v1_st1() {
        let d = decode(V1_ST1).unwrap();
        assert_eq!(d.name, "Starter Deck, Gaia Red [ST-1]");
        assert_eq!(d.digi_eggs, vec![card("ST1-01", 4)]);
        assert_eq!(d.deck.len(), 15);
        assert_eq!(d.deck[0], card("ST1-02", 4));
        assert_eq!(d.deck[5], card("ST1-07", 2));
        assert_eq!(d.deck[14], card("ST1-16", 2));
        assert!(d.sideboard.is_empty());
    }

    #[test]
    fn decode_v5_zh_with_icon_sideboard_parallel() {
        let d = decode(V5_ZH).unwrap();
        assert_eq!(d.language, "zh-Hans");
        assert_eq!(d.icon.as_deref(), Some("BACK-001"));
        assert_eq!(d.name, "_".repeat(55));
        assert_eq!(d.digi_eggs, vec![card("BT2-001", 4), card("ST1-01", 1)]);
        assert_eq!(d.deck[3], pcard("BT1-085", 2, 1));
        assert_eq!(d.sideboard.len(), 7);
        assert_eq!(d.sideboard[5], pcard("ST1-07", 3, 1));
    }

    #[test]
    fn reencode_v5_matches_reference() {
        // Decoding then re-encoding the v5 vector must reproduce it byte-for-byte.
        let d = decode(V5_ZH).unwrap();
        assert_eq!(encode(&d).unwrap(), V5_ZH);
    }

    #[test]
    fn roundtrip_simple() {
        let d = Deck {
            name: "My Deck".to_string(),
            language: "en".to_string(),
            icon: None,
            digi_eggs: vec![card("BT1-001", 4), card("ST1-01", 1)],
            deck: vec![
                card("BT1-010", 4),
                pcard("BT1-085", 2, 1),
                card("BT10-009", 3),
            ],
            sideboard: vec![],
        };
        assert_eq!(decode(&encode(&d).unwrap()).unwrap(), d);
    }

    #[test]
    fn roundtrip_multibyte_name() {
        // A deck named in Chinese must round-trip: the length field counts bytes,
        // not chars. Before the fix, decode read the char count as a byte offset,
        // split the card region mid-name, and failed the checksum.
        let d = Deck {
            name: "紅色速攻".to_string(), // 4 chars, 12 UTF-8 bytes
            language: "zh-Hans".to_string(),
            icon: None,
            digi_eggs: vec![card("BT1-001", 4)],
            deck: vec![card("BT1-010", 4), card("BT1-085", 2)],
            sideboard: vec![],
        };
        assert_eq!(decode(&encode(&d).unwrap()).unwrap(), d);
    }

    #[test]
    fn bad_prefix_and_checksum() {
        assert!(matches!(decode("XYZabc"), Err(CodecError::BadPrefix)));
        // flip a card byte → checksum should fail
        let mut s = V1_ST1.to_string();
        s.truncate(s.len() - 30); // corrupt tail → invalid
        assert!(decode(&s).is_err());
    }
}
