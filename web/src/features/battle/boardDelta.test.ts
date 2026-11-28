import { describe, expect, it } from "vitest";
import { applyDelta, boardHash } from "./boardDelta";
import type { JsonDelta } from "../../types";

describe("applyDelta", () => {
  it("replaces a whole value", () => {
    expect(applyDelta({ a: 1 }, { set: { b: 2 } })).toEqual({ b: 2 });
  });

  it("patches only the named object keys", () => {
    const before = { a: { b: 1, c: [1, 2] }, d: "x" };
    const after = applyDelta(before, { obj: { a: { obj: { b: { set: 2 } } } } }) as typeof before;
    expect(after).toEqual({ a: { b: 2, c: [1, 2] }, d: "x" });
    // Structural sharing: an untouched subtree must be the SAME object, or every memoised zone
    // re-renders on every frame of every push.
    expect(after.a.c).toBe(before.a.c);
    expect(before.a.b).toBe(1);
  });

  it("ignores a key the target does not have", () => {
    expect(applyDelta({ a: 1 }, { obj: { nope: { set: 9 } } })).toEqual({ a: 1 });
  });

  it("grows an array by its tail and shrinks it by length", () => {
    expect(applyDelta([1, 2], { arr: { at: {}, len: 3, tail: [3] } })).toEqual([1, 2, 3]);
    expect(applyDelta([1, 2, 3], { arr: { at: {}, len: 1 } })).toEqual([1]);
  });

  it("patches array elements in place", () => {
    const delta: JsonDelta = { arr: { at: { "1": { obj: { iid: { set: 7 } } } }, len: 2 } };
    expect(applyDelta([{ iid: 1 }, { iid: 2 }], delta)).toEqual([{ iid: 1 }, { iid: 7 }]);
  });

  it("leaves a mismatched shape alone rather than throwing", () => {
    expect(applyDelta(5, { obj: { a: { set: 1 } } })).toBe(5);
    expect(applyDelta({ a: 1 }, { arr: { at: {}, len: 0 } })).toEqual({ a: 1 });
  });
});

describe("boardHash", () => {
  it("ignores key order but not array order", () => {
    expect(boardHash({ x: 1, y: [1, 2] })).toBe(boardHash({ y: [1, 2], x: 1 }));
    expect(boardHash({ x: 1, y: [1, 2] })).not.toBe(boardHash({ x: 1, y: [2, 1] }));
  });

  it("distinguishes null from absent-looking neighbours", () => {
    expect(boardHash({ a: null })).not.toBe(boardHash({ a: 0 }));
    expect(boardHash({ a: null })).not.toBe(boardHash({ a: "null" }));
  });

  /** The one constant shared with the Rust producer. `board_delta.rs`'s
   * `the_cross_language_hash_vector_is_pinned` asserts the SAME string for the SAME value; if
   * the two encoders ever drift, every board fails its check and the client resyncs forever. */
  it("matches the pinned cross-language vector", () => {
    expect(boardHash({ b: [1, 2, { c: null }], a: "x", d: true })).toBe("84c87d1adad8be99");
  });
});
