# SigmaOS-mx-tools Wiki

`SigmaOS-mx-tools` is the SigmaOS live-USB, snapshot & boot-repair utility suite (`sigmaos-mx-tools`).

## Implemented Features

- `boot-repair`: Plans UEFI/BIOS GRUB and `initramfs` recovery (`--dry-run` default, `--apply`, `--json`).
- `snapshot`: Plans pinned-suite live ISO snapshots (`zstd`/`xz`).

## Verification

- `cargo fmt --check`
- `cargo clippy --offline --all-targets -- -D warnings`
- `cargo test --offline` (`2/2` AAA integration tests passing)
