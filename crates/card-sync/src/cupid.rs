//! `cupid.js` anti-bot challenge solver.
//!
//! The official sites sometimes serve an interstitial page instead of the
//! requested content. That page embeds, right after `<script src="/cupid.js">`,
//! an inline script of the form:
//!
//! ```js
//! a = toNumbers("<hex key>");
//! b = toNumbers("<hex iv>");
//! c = toNumbers("<hex ciphertext>");
//! document.cookie = "CUPID=" + toHex(slowAES.decrypt(c, 2, a, b)) + ...;
//! location.reload();
//! ```
//!
//! We extract `a`, `b`, `c` in order and compute
//! `CUPID = hex(AES-CBC-NoPadding-decrypt(ciphertext = c, key = a, iv = b))`,
//! then replay the original request with a `Cookie: CUPID=<value>` header.
//!
//! (Mirrors niamu/digimon-card-game `dcg.db.utils/cupid-headers` + `dcg.db.aes`.)

use aes::cipher::{BlockModeDecrypt, KeyIvInit, block_padding::NoPadding};
use anyhow::{Result, anyhow, bail};
use regex::Regex;

type Aes128CbcDec = cbc::Decryptor<aes::Aes128>;
type Aes256CbcDec = cbc::Decryptor<aes::Aes256>;

/// AES-CBC decrypt with no padding; all arguments and the result are hex.
pub fn aes_cbc_decrypt_hex(key_hex: &str, iv_hex: &str, ct_hex: &str) -> Result<String> {
    let key = hex::decode(key_hex)?;
    let iv = hex::decode(iv_hex)?;
    let mut ct = hex::decode(ct_hex)?;
    let pt: &[u8] = match key.len() {
        16 => Aes128CbcDec::new_from_slices(&key, &iv)
            .map_err(|e| anyhow!("aes128 init: {e}"))?
            .decrypt_padded::<NoPadding>(&mut ct)
            .map_err(|e| anyhow!("aes128 decrypt: {e}"))?,
        32 => Aes256CbcDec::new_from_slices(&key, &iv)
            .map_err(|e| anyhow!("aes256 init: {e}"))?
            .decrypt_padded::<NoPadding>(&mut ct)
            .map_err(|e| anyhow!("aes256 decrypt: {e}"))?,
        n => bail!("unexpected AES key length: {n} bytes"),
    };
    Ok(hex::encode(pt))
}

/// Does this response body look like the cupid interstitial?
pub fn is_challenge(body: &str) -> bool {
    body.contains("/cupid.js") && body.contains("toNumbers(")
}

/// Solve the challenge, returning the `CUPID` cookie value (hex), if present.
pub fn solve(body: &str) -> Option<String> {
    let re = Regex::new(r#"toNumbers\("([0-9a-fA-F]+)"\)"#).unwrap();
    let vals: Vec<&str> = re
        .captures_iter(body)
        .filter_map(|c| c.get(1).map(|m| m.as_str()))
        .collect();
    if vals.len() < 3 {
        return None;
    }
    // a = key, b = iv, c = ciphertext
    aes_cbc_decrypt_hex(vals[0], vals[1], vals[2]).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aes_cbc_matches_nist_vector() {
        // NIST SP800-38A F.2.2 AES-128-CBC, first block.
        let key = "2b7e151628aed2a6abf7158809cf4f3c";
        let iv = "000102030405060708090a0b0c0d0e0f";
        let ct = "7649abac8119b246cee98e9b12e9197d";
        let pt = aes_cbc_decrypt_hex(key, iv, ct).unwrap();
        assert_eq!(pt, "6bc1bee22e409f96e93d7e117393172a");
    }

    #[test]
    fn aes_cbc_preserves_both_nist_chains_without_padding() {
        // NIST SP 800-38A F.2.2/F.2.6: https://nvlpubs.nist.gov/nistpubs/Legacy/SP/nistspecialpublication800-38a.pdf
        let iv = "000102030405060708090a0b0c0d0e0f";
        let plain = concat!(
            "6bc1bee22e409f96e93d7e117393172a",
            "ae2d8a571e03ac9c9eb76fac45af8e51",
            "30c81c46a35ce411e5fbc1191a0a52ef",
            "f69f2445df4f9b17ad2b417be66c3710"
        );
        for (key, ciphertext) in [
            (
                "2b7e151628aed2a6abf7158809cf4f3c",
                concat!(
                    "7649abac8119b246cee98e9b12e9197d",
                    "5086cb9b507219ee95db113a917678b2",
                    "73bed6b8e3c1743b7116e69e22229516",
                    "3ff1caa1681fac09120eca307586e1a7"
                ),
            ),
            (
                concat!(
                    "603deb1015ca71be2b73aef0857d7781",
                    "1f352c073b6108d72d9810a30914dff4"
                ),
                concat!(
                    "f58c4c04d6e5f1ba779eabfb5f7bfbd6",
                    "9cfc4e967edb808d679f777bc6702c7d",
                    "39f23369a9d9bacfa530e26304231461",
                    "b2eb05e2c39be9fcda6c19078c6a9d1b"
                ),
            ),
        ] {
            assert_eq!(aes_cbc_decrypt_hex(key, iv, ciphertext).unwrap(), plain);
            assert_eq!(
                aes_cbc_decrypt_hex(key, iv, "").unwrap(),
                "",
                "NoPadding accepts an empty block sequence"
            );
        }
    }

    #[test]
    fn aes_cbc_retains_the_original_invalid_input_boundary() {
        let key = "2b7e151628aed2a6abf7158809cf4f3c";
        let iv = "000102030405060708090a0b0c0d0e0f";
        let block = "7649abac8119b246cee98e9b12e9197d";
        for (key, iv, ct) in [
            ("gg", iv, block),
            ("0", iv, block),
            ("", iv, block),
            (
                "000000000000000000000000000000000000000000000000",
                iv,
                block,
            ),
            (key, "gg", block),
            (key, "00", block),
            (key, "0000000000000000000000000000000000ff", block),
            (key, iv, "gg"),
            (key, iv, "0"),
            (key, iv, "00"),
        ] {
            assert!(aes_cbc_decrypt_hex(key, iv, ct).is_err());
        }
    }

    #[test]
    fn solves_synthetic_challenge() {
        let body = r#"
            <script type="text/javascript" src="/cupid.js"></script>
            <script>
              a = toNumbers("2b7e151628aed2a6abf7158809cf4f3c");
              b = toNumbers("000102030405060708090a0b0c0d0e0f");
              c = toNumbers("7649abac8119b246cee98e9b12e9197d");
              document.cookie = "CUPID=" + toHex(slowAES.decrypt(c, 2, a, b));
            </script>"#;
        assert!(is_challenge(body));
        assert_eq!(solve(body).unwrap(), "6bc1bee22e409f96e93d7e117393172a");
    }
}
