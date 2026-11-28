# Legacy authentication baseline

This JSON was generated and verified before the upgrade using actual compiled artifacts: Argon2 0.5.3, password-hash 0.5.0, jsonwebtoken 9.3.1 and sha2 0.10.9. All passwords, secrets, UUIDs and emails are public test values, never production member data. Never deploy these secrets.

The four PHCs cover the original application's Argon2id v19 / m19456,t2,p1 / 32-byte output / 16-byte random salt, custom parameters/Unicode passwords, Argon2i v19 and Argon2d v16. The default PHC came from original `hash_password`; the others used old Argon2 with fixed public salts. Original `verify_password` verified all of them. Tests retain these old bytes instead of manufacturing new inputs with the upgraded library.

Session, email-verification and password-reset tokens were signed through the original public auth interface. Purpose salts are respectively email and the first PHC. Positive exp is fixed at 2100-01-01 UTC so the existing real-clock verifier can rerun long-term. This is fixture expiry only; production seven-day sessions and thirty-minute links are unchanged. Expired records use exp=0, with controls for wrong algorithms, missing exp and previously supported short secrets.

`token` unit tests require old tokens to verify and identical fixed inputs to produce identical signed bytes. Wrong signatures/purposes, rotated salts and expiry still fail. Isolated HTTP cases use old PHCs/fixed tokens for real login, profiles, purpose links and deck CRUD without sending email. This is not exhaustive coverage of all historical deployments/password policies.

Keep the captured inputs and expectations independent of the current implementation.
