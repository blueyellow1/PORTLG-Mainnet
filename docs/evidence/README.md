# Evidence Register

Store only non-secret, reproducible evidence in this folder.

Suggested subfolders:
- `build/` — toolchain output, build logs, artifact sizes and SHA-256 records.
- `tests/` — unit and Contracts-pallet integration test output.
- `deployment/` — approved deployment transaction and block evidence.
- `screenshots/` — screenshots that support a documented result.

Every evidence item should include the date, tested commit SHA, environment and what it proves. Do not upload seed phrases, private keys, wallet backups, passwords or other secrets. Do not place an unverified screenshot in a folder as if it proves a test passed.
