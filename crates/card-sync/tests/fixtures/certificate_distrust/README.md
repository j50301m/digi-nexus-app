# Certificate distrust fixtures

Upstream notices are preserved in [LICENSE-webpki](LICENSE-webpki) (ISC) and
[LICENSE-webpki-roots](LICENSE-webpki-roots) (CDLA-Permissive-2.0). The latter is
the historical source revision's `LICENSE-CCADB`, referenced by its package
license file. These notices apply to the reused public-key material; the test
private key is deliberately public and must never be used for deployment.

`leaves.pem` contains nine locally synthesized server-auth certificates with localhost SANs, serials 1–9 and validity 2026-10-20–2126-09-26. The existing `../transport_tls_key.pem` test key signs them; their issuer matches `../transport_tls_cert.pem`, trusted only when tests explicitly install it. No production CA issued them and no affected CA private key is present; they cannot impersonate official websites.

Serial 1 uses the existing valid test public key; 2–9 place eight upstream distrusted keys in leaves. Signatures and other conditions are valid for the public Rustls verifier at fixed 2030-01-01. These are leaf-SPKI distrust cases, not real affected intermediate chains or full private-key TLS handshakes. Existing fetch tests separately cover normal h2, unknown roots, hostnames and proxy handshakes.

Public keys come from [rustls-webpki 0.103.16 at its pinned distrust revision](https://github.com/rustls/webpki/tree/8ecdcc76f56b68fda67a6adf7976f5eed5006a4c/src/data/distrusted). Originals are SPKI contents without the outer SEQUENCE tag/length. Source package SHA256 `4443b1b6d39d7c663139942cc4558262562d2c84123bb6282ef177009ca8b281` was checked against the official registry; see the upstream [LICENSE](https://github.com/rustls/webpki/blob/8ecdcc76f56b68fda67a6adf7976f5eed5006a4c/LICENSE).

| Serial | Public key | SPKI contents SHA256 |
| --- | --- | --- |
| 1 | valid-control | `5165458e259c6a4fccc4d02be1311d874f087dbbeeaeceb141a5f2a2c0714182` |
| 2 | EMDVTLSCAG3B | `2d5f988ee3ceaf696845a34299ca3e05816429cdb5de92427889533175f97b95` |
| 3 | EMDVTLSCAG3C | `616e9a92539c40f454813f7fb8ae4a6db719498495215774f02d8b8b5a615d36` |
| 4 | EMEVTLSCAG3B | `bdf5ab18303069ebc3e3ddbb0fc0613693acef01b2fb7be1a0624aab60fbff0d` |
| 5 | EMEVTLSCAG3C | `b941c7577b918f7b9a9374aff3b02d8eda92545c86adb5b5268d1e121fe58ce2` |
| 6 | EMOVCSCAG3B | `e8263cea915a92109a29fb497105dceeeb58fa099c2552c4082aff1e1a9a33b2` |
| 7 | EMOVCSCAG3C | `09f75d128061fcdc6d31d8317ce3fe0aea4dab2c66777ce548858dd23f763ce7` |
| 8 | EMOVTLSCAG3B | `7f09de2d155cc9fbc2dc4585f2c134ea3fc04ea9d9b3e31fa2d6bf9fdc0a02a2` |
| 9 | EMOVTLSCAG3C | `6fc13706463e00b2cd2ae357f86de2441e59d501e322c7a02a531a9871e450f6` |

To reconstruct, use Python cryptography to read the existing test certificate/key, wrap those SPKI contents in an outer DER SEQUENCE and load each public key. CertificateBuilder sets the stated issuer/subject/SAN/validity, critical CA=false and serverAuth EKU; sign each serial with the test key and ECDSA-SHA256 and concatenate PEM. ECDSA signatures may not reproduce identical bytes; this is not permission to refresh fixtures. Tests only need fixed data, without Python or OpenSSL.

`emsign-ecc-root-g3.spki.der` comes from the emSign ECC Root CA - G3 certificate comment in [pinned webpki-roots 1.0.7](https://github.com/rustls/webpki-roots/blob/be948464fd5907af6227213a066743a161221688/webpki-roots/src/lib.rs). Original DER certificate SHA256 is `86a1ecba089c4a8d3bbe2734c612ba341d813e043cf9e8a862cd5c57a36bbe6b`; public-key contents SHA256 is `e5004cd7da050648e22344ab697f6975ad6a5a0c005428f1d6fca14e92c7582d`. Root-set tests compare keys so renaming cannot bypass them; they do not block every other emSign root.