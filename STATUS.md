# SigmaOS-mx-tools — Status, Connections & AI Agent Rules

> **Last Inspected:** 2026-12-25 · **License:** `GPL-3.0-or-later` · **Maturity:** `Implemented`

## 1. Current Working Status

- **Description:** SigmaOS live-USB, snapshot, GRUB boot-repair & repo/service utility suite
- **Category / Domain:** `system` (Kernel, Bootloader & Hardware Abstraction)
- **Primary Language:** `Rust` · **Source Files:** 2 (324 non-empty LOC) · **Dedicated Test Files:** 1
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Yes

## 2. Connections

- **Provides:** `mx-tools`, `mx-boot-repair`, `mx-snapshot`, `mx-live-usb-maker`
- **Depends On:** `SigmaOS-live-build`, `SigmaOS-debian-installer`

## 3. AI Agent Rules & Competitor Parity

- Read `.agents/skills/sigmaos-mx-tools-maintenance/SKILL.md` before making changes.
- **Comparable Open-Source OS Benchmarks:** Arch/Linux LTS & hardened kernels, FreeBSD/OpenBSD kernel isolation, Redox/seL4 capability microkernel & Tock capsule patterns, systemd-boot/GRUB/Limine.
- Follow SigmaOS engineering standards: no stubs, SigmaOS identity only, single `main` branch, zero hardcoded secrets, AAA + FIRST tests.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** Add TUI/GTK4 wrapper and live squashfs exclusion config
- **Test evidence:** cargo test --offline (2 AAA integration tests: UEFI/BIOS boot-repair dry-run/apply plan, snapshot floating-suite & path-traversal guards)
- Declared next milestone: Add TUI/GTK4 wrapper and live squashfs exclusion config
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
