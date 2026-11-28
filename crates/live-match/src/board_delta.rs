//! The board-diff codec: a **game-agnostic** structural diff over `serde_json::Value`, plus
//! the hash a client uses to prove it applied the diff correctly.
//!
//! ## Why a diff at all
//! Gives the client one board per *settled frame* instead of one per push, so the
//! numbers on screen move when the animation explaining them plays. Sending a whole masked
//! [`engine_core::PlayerView`] per frame multiplies board traffic several-fold; consecutive
//! frames differ by a few hundred bytes. The diff is therefore a transport optimisation, never
//! an authority: the server's per-seat masked view is the truth, and a client that cannot
//! reproduce it re-fetches a full snapshot (see [`BoardDelta::board_hash`]).
//!
//! ## Why it must stay game-agnostic
//! The engine produces both views. This module diffs their JSON trees.
//!
//! ## The masking rule (a leak boundary, not a detail)
//! Every diff and every hash is computed on the **already per-seat-masked** view. Diffing
//! unmasked boards would leak hidden information through the *shape* of the patch — an
//! opponent drawing a card would be visible as a patch touching their hand — even though the
//! payload itself carried no card ids. [`crate::engine_step`] therefore masks first
//! (`player_view`) and diffs the masked results.

use std::collections::BTreeMap;

use engine_core::FrameKind;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A structural edit turning one JSON value into another.
///
/// Deliberately tiny: whole-value replacement, per-key object recursion, and per-index array
/// recursion with an explicit final length. Anything it cannot express degenerates to
/// [`JsonDelta::Set`], so correctness never depends on the cleverness of the diff.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JsonDelta {
    /// Replace the value here outright. Also the "keyframe" form: a whole board as one `Set`.
    Set(Value),
    /// Recurse into these object keys; keys not listed are unchanged. Only emitted when both
    /// sides are objects with the SAME key set (a fixed-shape struct), so a patch can never
    /// add or remove a key.
    Obj(BTreeMap<String, JsonDelta>),
    /// Recurse into these array indices, then resize to `len`, then append `tail`.
    /// `at` only ever names indices below both lengths, so applying is order-independent.
    Arr {
        at: BTreeMap<usize, JsonDelta>,
        len: usize,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        tail: Vec<Value>,
    },
}

/// The diff turning `from` into `to`, or `None` when they are already equal.
///
/// Structural recursion is abandoned in favour of a whole replacement whenever it would not
/// pay for itself (more than half the common array indices changed, or the objects have
/// different key sets). That keeps the worst case at "same as sending the value".
pub fn diff(from: &Value, to: &Value) -> Option<JsonDelta> {
    if from == to {
        return None;
    }
    match (from, to) {
        (Value::Object(a), Value::Object(b)) => {
            // Different key sets ⇒ the shape changed; `Obj` cannot express add/remove.
            if a.len() != b.len() || !a.keys().all(|k| b.contains_key(k)) {
                return Some(JsonDelta::Set(to.clone()));
            }
            let mut fields = BTreeMap::new();
            for (k, bv) in b {
                let Some(av) = a.get(k) else {
                    return Some(JsonDelta::Set(to.clone()));
                };
                if let Some(d) = diff(av, bv) {
                    fields.insert(k.clone(), d);
                }
            }
            Some(JsonDelta::Obj(fields))
        }
        (Value::Array(a), Value::Array(b)) => {
            let common = a.len().min(b.len());
            let mut at = BTreeMap::new();
            for i in 0..common {
                let (Some(av), Some(bv)) = (a.get(i), b.get(i)) else {
                    continue;
                };
                if let Some(d) = diff(av, bv) {
                    at.insert(i, d);
                }
            }
            // A middle insertion/removal shifts every later element, so an index-wise patch
            // costs about as much as the array itself — send the array instead.
            if common > 0 && at.len() * 2 > common {
                return Some(JsonDelta::Set(to.clone()));
            }
            let tail = b.get(common..).map(|t| t.to_vec()).unwrap_or_default();
            Some(JsonDelta::Arr {
                at,
                len: b.len(),
                tail,
            })
        }
        _ => Some(JsonDelta::Set(to.clone())),
    }
}

/// Apply `delta` to `target` in place. Total: a patch that does not fit the value it is applied
/// to is ignored rather than panicking (the client's hash check is what catches a bad apply —
/// this side must never take the server down over a malformed shape).
pub fn apply(target: &mut Value, delta: &JsonDelta) {
    match delta {
        JsonDelta::Set(v) => *target = v.clone(),
        JsonDelta::Obj(fields) => {
            let Value::Object(map) = target else { return };
            for (k, d) in fields {
                if let Some(slot) = map.get_mut(k) {
                    apply(slot, d);
                }
            }
        }
        JsonDelta::Arr { at, len, tail } => {
            let Value::Array(items) = target else { return };
            for (i, d) in at {
                if let Some(slot) = items.get_mut(*i) {
                    apply(slot, d);
                }
            }
            items.truncate(*len);
            for v in tail {
                if items.len() >= *len {
                    break;
                }
                items.push(v.clone());
            }
        }
    }
}

/// One intermediate board on the wire: the settled board after `events_len` of this push's
/// delivered events, expressed as a patch on the board named by `base_seq`.
///
/// The three fields that make the stream self-checking:
/// - `seq` — this board's position in the match's monotone board stream;
/// - `base_seq` — the board this patch applies to (`0` = none: `patch` is a whole board);
/// - `board_hash` — the hash of the **masked** view AFTER applying, so a client can prove it
///   rebuilt exactly what the server projected.
///
/// A client that cannot chain (`base_seq` is not the board it holds) or cannot match the hash
/// must re-fetch a full snapshot rather than present a board it guessed at.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BoardDelta {
    pub seq: u64,
    pub base_seq: u64,
    /// How many of the push's DELIVERED events have fully landed on this board.
    pub events_len: usize,
    pub kind: FrameKind,
    pub patch: JsonDelta,
    pub board_hash: String,
}

/// FNV-1a (64-bit) over the canonical JSON encoding, as lowercase hex.
///
/// Canonical = `serde_json`'s object maps are sorted by key, so both ends hash the same bytes
/// regardless of struct field order or how a client's JSON parser happened to store the object.
/// Not a security primitive — a corruption detector for a stream the client also re-derives.
pub fn board_hash(view: &Value) -> String {
    let canonical = canonical_json(view);
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in canonical.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// Serialize with object keys sorted at every depth. `serde_json::Map` is a `BTreeMap` unless
/// the `preserve_order` feature is on, so re-parsing through `Value` is the sort — but doing it
/// explicitly keeps the guarantee from silently depending on a feature flag some other crate in
/// the workspace could enable.
fn canonical_json(value: &Value) -> String {
    let mut out = String::new();
    write_canonical(value, &mut out);
    out
}

fn write_canonical(value: &Value, out: &mut String) {
    match value {
        Value::Object(map) => {
            out.push('{');
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            for (i, k) in keys.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&Value::String((*k).clone()).to_string());
                out.push(':');
                if let Some(v) = map.get(*k) {
                    write_canonical(v, out);
                }
            }
            out.push('}');
        }
        Value::Array(items) => {
            out.push('[');
            for (i, v) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_canonical(v, out);
            }
            out.push(']');
        }
        other => out.push_str(&other.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn round_trip(from: Value, to: Value) {
        let Some(d) = diff(&from, &to) else {
            assert_eq!(from, to, "diff said equal");
            return;
        };
        // Through serde, exactly as the wire would carry it.
        let wire = serde_json::to_string(&d).expect("serialize");
        let parsed: JsonDelta = serde_json::from_str(&wire).expect("deserialize");
        let mut applied = from.clone();
        apply(&mut applied, &parsed);
        assert_eq!(applied, to, "patch did not reproduce the target: {wire}");
    }

    #[test]
    fn a_scalar_change_deep_in_an_object_patches_only_that_field() {
        let from = json!({"a": {"b": 1, "c": [1, 2, 3]}, "d": "x"});
        let to = json!({"a": {"b": 2, "c": [1, 2, 3]}, "d": "x"});
        let d = diff(&from, &to).expect("changed");
        let wire = serde_json::to_string(&d).expect("serialize");
        assert!(!wire.contains("\"c\""), "untouched key rode along: {wire}");
        assert!(!wire.contains("\"d\""), "untouched key rode along: {wire}");
        round_trip(from, to);
    }

    #[test]
    fn an_appended_array_element_sends_only_the_tail() {
        let from = json!({"trash": ["BT1-001", "BT1-002"]});
        let to = json!({"trash": ["BT1-001", "BT1-002", "BT1-003"]});
        let d = diff(&from, &to).expect("changed");
        let wire = serde_json::to_string(&d).expect("serialize");
        assert!(!wire.contains("BT1-001"), "resent the prefix: {wire}");
        assert!(wire.contains("BT1-003"), "missing the new element: {wire}");
        round_trip(from, to);
    }

    #[test]
    fn a_shrunk_array_round_trips() {
        round_trip(json!([1, 2, 3, 4]), json!([1, 2]));
    }

    #[test]
    fn a_leading_removal_falls_back_to_a_whole_replacement() {
        // Every later index shifts, so the structural form would cost more than the array.
        let from = json!([{"iid": 1}, {"iid": 2}, {"iid": 3}, {"iid": 4}, {"iid": 5}]);
        let to = json!([{"iid": 2}, {"iid": 3}, {"iid": 4}, {"iid": 5}]);
        assert!(matches!(
            diff(&from, &to).expect("changed"),
            JsonDelta::Set(_)
        ));
        round_trip(from, to);
    }

    #[test]
    fn a_removal_that_shifts_little_still_patches_structurally() {
        let from = json!([{"iid": 1}, {"iid": 2}, {"iid": 3}]);
        let to = json!([{"iid": 1}, {"iid": 3}]);
        assert!(matches!(
            diff(&from, &to).expect("changed"),
            JsonDelta::Arr { .. }
        ));
        round_trip(from, to);
    }

    #[test]
    fn a_changed_key_set_falls_back_to_a_whole_replacement() {
        // `skip_serializing_if` fields appear and disappear; `Obj` must never try to express it.
        let from = json!({"a": 1});
        let to = json!({"a": 1, "b": 2});
        assert!(matches!(
            diff(&from, &to).expect("changed"),
            JsonDelta::Set(_)
        ));
        round_trip(from, to);
    }

    #[test]
    fn a_null_to_value_transition_round_trips() {
        // The trap a JSON merge-patch would fall into: `null` means "the value is null", never
        // "remove this key".
        round_trip(json!({"winner": null}), json!({"winner": 1}));
        round_trip(json!({"winner": 1}), json!({"winner": null}));
    }

    #[test]
    fn identical_values_produce_no_delta() {
        assert!(
            diff(
                &json!({"a": [1, {"b": null}]}),
                &json!({"a": [1, {"b": null}]})
            )
            .is_none()
        );
    }

    #[test]
    fn the_hash_ignores_key_order_but_not_content() {
        let a: Value = serde_json::from_str(r#"{"x":1,"y":[1,2]}"#).expect("parse");
        let b: Value = serde_json::from_str(r#"{"y":[1,2],"x":1}"#).expect("parse");
        assert_eq!(board_hash(&a), board_hash(&b));
        let c: Value = serde_json::from_str(r#"{"y":[2,1],"x":1}"#).expect("parse");
        assert_ne!(board_hash(&a), board_hash(&c), "array order must matter");
    }

    /// The one shared constant between the Rust producer and the TypeScript consumer. The
    /// client re-implements FNV-1a/canonical JSON; if either side drifts, every board in the
    /// game fails its hash check and the client resyncs forever. `web/src/features/battle/
    /// boardDelta.test.ts` asserts the SAME vector.
    #[test]
    fn the_cross_language_hash_vector_is_pinned() {
        let v: Value =
            serde_json::from_str(r#"{"b":[1,2,{"c":null}],"a":"x","d":true}"#).expect("parse");
        assert_eq!(board_hash(&v), "84c87d1adad8be99");
    }
}
