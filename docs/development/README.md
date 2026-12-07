# Development Records

This folder contains reproducible toolchain and build records. The earlier successful Colab run is recorded as historical; current source must be rebuilt and retested on the exact commit before release.

**Canonical contract crate:** `contracts/portlguard_lite/`. The root-level `Cargo.toml` and `lib.rs` are retained as earlier project files and are not the source targeted by the current contract notebook/CI workflow. Do not use the root-level crate for release without an explicit migration and verification.
