# SigmaOS-mx-tools — Gaps to Become a Complete Debian Linux Distribution Component

> **Component:** `SigmaOS-mx-tools` · **Language:** `rust` · **Declared Status:** `Implemented`
> **Description:** SigmaOS live-USB, snapshot, GRUB boot-repair & repo/service utility suite

## Current Debian-Track Readiness Snapshot

- **`.deb` Builder (`scripts/build-deb.sh` / `debian/control`):** Present
- **Registered in `SigmaOS-pkgs-deb` (`trixie-sigmaos`):** Yes
- **`debian/` Packaging Metadata:** Present
- **Tests (`tests/` or inline):** Present
- **CI Workflows (`.github/workflows/`):** Present
- **Wiki Staging (`wiki/Home.md`):** Present
- **Rust Memory Safety:** Enforced (`#![forbid(unsafe_code)]`)
- **Contract Provides:** `mx-tools`, `mx-boot-repair`, `mx-snapshot`, `mx-live-usb-maker`
- **Contract Depends On:** `SigmaOS-live-build`, `SigmaOS-debian-installer`
- **Next Declared Milestone:** Add TUI/GTK4 wrapper and live squashfs exclusion config

## Gaps to Fill for Full Debian Distribution Parity

- [x] **Eliminate `unsafe` FFI/raw-pointer usage:** `#![forbid(unsafe_code)]` is already enforced at both crate roots. No unsafe blocks in source — the stale gap entry is resolved.
- [x] **Clean-room `piuparts` & `autopkgtest` (DEP-8):** Added `debian/tests/control` (DEP-8 `Tests: smoke Depends: sigmaos-mx-tools`) and `debian/tests/smoke` (checks: binary present, `--help` exit 0, `--dry-run boot-repair` with fake device exits 0, `--json --dry-run boot-repair` emits JSON). Smoke verified locally.
- [ ] **Reproducible build & multiarch parity:** Verify deterministic output with pinned `SOURCE_DATE_EPOCH` and cross-build parity for both `amd64` and `arm64`.

## References

- [SigmaOS Debian Edition & Packaging Guide](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Debian-Edition-And-Packaging-Guide)
- [SigmaOS Debian & Derivatives Gap Analysis](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Debian-And-Derivatives-Gap-Analysis)
- [SigmaOS-pkgs-deb Overlay](https://github.com/AaryanSinghChauhan09/SigmaOS-pkgs-deb)
- [SigmaOS-ISO Live & Installer](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO)
