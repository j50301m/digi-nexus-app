// Applying the server's board patches, and proving we applied them right.
//
// The engine is the only thing that knows how a board changes (rejected a client-side
// event reducer for exactly that reason). What arrives here is a diff between two boards the
// SERVER projected, in a format that knows nothing about cards, zones or turns — this file must
// stay that way. If it ever needs to ask "is this a Digimon", the design has gone wrong.
//
// Everything below mirrors `crates/live-match/src/board_delta.rs` byte for byte. The pinned hash
// vector in `boardDelta.test.ts` is the same one that file asserts: if the two implementations
// drift, every board in the game fails its check and the client resyncs forever, so the vector
// is the tripwire.
import type { BoardDelta, JsonDelta } from "../../types";

/** Apply one patch, returning a NEW value and sharing everything it did not touch. Structural
 * sharing is not an optimisation here: the board feeds memoised components, and cloning the
 * whole tree would re-render every zone on every frame. */
export function applyDelta(target: unknown, delta: JsonDelta): unknown {
  if ("set" in delta) return delta.set;
  if ("obj" in delta) {
    if (target == null || typeof target !== "object" || Array.isArray(target)) return target;
    const out: Record<string, unknown> = { ...(target as Record<string, unknown>) };
    for (const [key, sub] of Object.entries(delta.obj)) {
      // A patch never adds or removes keys — the producer falls back to a whole replacement
      // when the shape changes, so an unknown key here means the payload does not match this
      // board and the hash check is about to say so.
      if (key in out) out[key] = applyDelta(out[key], sub);
    }
    return out;
  }
  if ("arr" in delta) {
    if (!Array.isArray(target)) return target;
    const out = target.slice();
    for (const [index, sub] of Object.entries(delta.arr.at)) {
      const i = Number(index);
      if (Number.isInteger(i) && i >= 0 && i < out.length) out[i] = applyDelta(out[i], sub);
    }
    if (out.length > delta.arr.len) out.length = delta.arr.len;
    for (const item of delta.arr.tail ?? []) {
      if (out.length >= delta.arr.len) break;
      out.push(item);
    }
    return out;
  }
  return target;
}

const FNV_OFFSET = 0xcbf29ce484222325n;
const FNV_PRIME = 0x100000001b3n;
const MASK = (1n << 64n) - 1n;

/** FNV-1a (64-bit) over the canonical JSON encoding, lowercase hex — the server's
 * `board_hash`. A corruption detector, not a security primitive. */
export function boardHash(value: unknown): string {
  const bytes = new TextEncoder().encode(canonicalJson(value));
  let hash = FNV_OFFSET;
  for (const byte of bytes) {
    hash = ((hash ^ BigInt(byte)) * FNV_PRIME) & MASK;
  }
  return hash.toString(16).padStart(16, "0");
}

/** JSON with object keys sorted at every depth, so neither side's field order matters.
 *
 * Sorting is by code unit, which matches Rust's byte-wise `String: Ord` for the ASCII
 * snake_case keys a board view is made of. `JSON.stringify` of a leaf matches `serde_json`'s
 * `Display` for strings, booleans, null and integers — a board view carries no floats, which
 * are the one shape the two encoders disagree on (`1.0` vs `1`). */
function canonicalJson(value: unknown): string {
  if (Array.isArray(value)) return `[${value.map(canonicalJson).join(",")}]`;
  if (value != null && typeof value === "object") {
    const entries = Object.keys(value as Record<string, unknown>).sort();
    return `{${entries
      .map((k) => `${JSON.stringify(k)}:${canonicalJson((value as Record<string, unknown>)[k])}`)
      .join(",")}}`;
  }
  return JSON.stringify(value) ?? "null";
}

/** Rebuild the board a delta describes: the push's authoritative view with the patch on top,
 * plus whether it reproduced what the server hashed. A `false` here is not a cosmetic problem —
 * the client is holding a board the server never projected. */
export function rebuildBoard<V>(view: V, delta: BoardDelta): { board: V; verified: boolean } {
  const board = applyDelta(view, delta.patch) as V;
  return { board, verified: boardHash(board) === delta.board_hash };
}
