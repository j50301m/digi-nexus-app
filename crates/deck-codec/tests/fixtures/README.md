# Legacy deck-code baseline

Before dependency updates, this JSON was produced with actual deck-codec/base64 0.22.1 artifacts. It fixes complete ordered decoded JSON, original codes and the old encoder's canonical_v5. Unit/HTTP cases compare every field, not just card counts.

v1/v5 are existing niamu reference vectors already present in lib.rs, including sideboards, icons and parallel IDs. v0/v2/v3/v4 are minimal handcrafted wires following current decoding layouts, accepted by the original decoder with their results captured. They control version paths, not actual historical player exports. Production encoding remains v5-only.

Seven rejection baselines cover bad prefixes, invalid length/characters/padding/newlines and checksum failures. Error strings were captured from the old decoder. Preserve URL_SAFE_NO_PAD strictness, external errors and code bytes; do not regenerate expectations with the new library.

Keep the captured inputs and expectations independent of the current implementation.
