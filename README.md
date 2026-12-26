# SigmaOS-mx-tools

SigmaOS live-USB, snapshot & boot-repair utility suite (`sigmaos-mx-tools`).

## Capabilities

- **Boot Repair (`boot-repair`):** Generates deterministic UEFI (`shim-signed` + `grub-install`), BIOS, and `update-grub`/`update-initramfs` repair sequences.
- **System Snapshot (`snapshot`):** Plans pinned-suite live ISO snapshots (`zstd` / `xz` squashfs + hybrid UEFI/BIOS `xorriso`) with `--dry-run` default, `--apply`, and `--json`.

## Verification

```sh
cargo fmt --check
cargo clippy --offline --all-targets -- -D warnings
cargo test --offline
```

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Depends on

- [SigmaOS-live-build](https://github.com/AaryanSinghChauhan09/SigmaOS-live-build) — declared dependency
- [SigmaOS-debian-installer](https://github.com/AaryanSinghChauhan09/SigmaOS-debian-installer) — declared dependency
