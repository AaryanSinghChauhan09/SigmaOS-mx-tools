#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! SigmaOS live-USB, snapshot, GRUB boot-repair & utility suite (`SigmaOS-mx-tools`).
//!
//! Provides deterministic boot-repair planning (`boot-repair`), live-system
//! ISO snapshot planning (`snapshot`), live-USB persistence sizing (`live-usb`),
//! `..` path-traversal guards, pinned-suite validation, and `--dry-run`/`--apply`
//! execution plans.

use std::fs;
use std::path::{Component, Path};

use thiserror::Error;

/// Errors returned by `SigmaOS-mx-tools`.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum MxToolsError {
    /// Input path contains `..` traversal.
    #[error("unsafe path rejected: {0}")]
    UnsafePath(String),

    /// Floating suite name (e.g. `stable`, `testing`) is disallowed.
    #[error("floating suite '{0}' is disallowed; use a pinned suite")]
    FloatingSuite(String),

    /// Validation or parameter error.
    #[error("utility validation error: {0}")]
    Validation(String),

    /// I/O error.
    #[error("I/O error: {0}")]
    Io(String),
}

/// Floating suite names rejected for reproducible snapshots.
pub const FLOATING_SUITES: &[&str] = &["stable", "testing", "oldstable", "oldoldstable"];

/// Boot-repair action modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BootRepairMode {
    /// Reinstall GRUB to MBR/BIOS target.
    ReinstallGrubBios,
    /// Reinstall GRUB + shim-signed to UEFI ESP.
    ReinstallGrubUefi,
    /// Regenerate initramfs and `grub.cfg`.
    RegenerateConfig,
}

impl BootRepairMode {
    /// Parse boot-repair mode (`bios`, `uefi`, `config`).
    pub fn parse(raw: &str) -> Result<Self, MxToolsError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "bios" => Ok(Self::ReinstallGrubBios),
            "uefi" => Ok(Self::ReinstallGrubUefi),
            "config" => Ok(Self::RegenerateConfig),
            other => Err(MxToolsError::Validation(format!(
                "unsupported boot-repair mode '{other}'"
            ))),
        }
    }

    /// Canonical string representation.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ReinstallGrubBios => "bios",
            Self::ReinstallGrubUefi => "uefi",
            Self::RegenerateConfig => "config",
        }
    }
}

/// Snapshot plan summary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnapshotPlan {
    /// Source root directory (e.g. `/`).
    pub source_root: String,
    /// Output ISO file path.
    pub output_iso: String,
    /// Pinned base suite.
    pub suite: String,
    /// Squashfs compression algorithm (`zstd` or `xz`).
    pub compression: String,
    /// Ordered snapshot steps.
    pub steps: Vec<String>,
    /// Whether execution was skipped due to `--dry-run`.
    pub dry_run: bool,
}

/// Validate that a path contains no `..` parent traversal components.
pub fn validate_safe_path(path: &Path) -> Result<(), MxToolsError> {
    for comp in path.components() {
        if matches!(comp, Component::ParentDir) {
            return Err(MxToolsError::UnsafePath(path.display().to_string()));
        }
    }
    Ok(())
}

/// Validate a pinned suite name, rejecting floating suites.
pub fn validate_suite(suite: &str) -> Result<(), MxToolsError> {
    let trimmed = suite.trim();
    if trimmed.is_empty() {
        return Err(MxToolsError::Validation("suite cannot be empty".into()));
    }
    if FLOATING_SUITES.contains(&trimmed) {
        return Err(MxToolsError::FloatingSuite(trimmed.to_string()));
    }
    Ok(())
}

/// Validate a block device path (`/dev/...`).
pub fn validate_device(device: &str) -> Result<(), MxToolsError> {
    let trimmed = device.trim();
    if !trimmed.starts_with("/dev/") || trimmed.contains("..") || trimmed.len() <= 5 {
        return Err(MxToolsError::Validation(format!(
            "invalid block device '{trimmed}'"
        )));
    }
    Ok(())
}

/// Plan a GRUB/ESP boot repair sequence and optionally write an audit script on `--apply`.
pub fn plan_boot_repair(
    target_device: &str,
    root_mount: &Path,
    mode: BootRepairMode,
    audit_out: Option<&Path>,
    dry_run: bool,
) -> Result<Vec<String>, MxToolsError> {
    validate_device(target_device)?;
    validate_safe_path(root_mount)?;
    if let Some(p) = audit_out {
        validate_safe_path(p)?;
    }

    let steps = match mode {
        BootRepairMode::ReinstallGrubBios => vec![
            format!("mount {} -> /mnt/sigmaos", root_mount.display()),
            format!("grub-install --target=i386-pc --boot-directory=/mnt/sigmaos/boot {target_device}"),
            "chroot /mnt/sigmaos update-grub".into(),
        ],
        BootRepairMode::ReinstallGrubUefi => vec![
            format!("mount {} -> /mnt/sigmaos", root_mount.display()),
            "mount ESP -> /mnt/sigmaos/boot/efi".into(),
            "grub-install --target=x86_64-efi --efi-directory=/mnt/sigmaos/boot/efi --bootloader-id=SigmaOS".into(),
            "chroot /mnt/sigmaos update-grub".into(),
        ],
        BootRepairMode::RegenerateConfig => vec![
            format!("chroot {} update-initramfs -u -k all", root_mount.display()),
            format!("chroot {} update-grub", root_mount.display()),
        ],
    };

    if !dry_run {
        if let Some(p) = audit_out {
            if let Some(parent) = p.parent() {
                if !parent.as_os_str().is_empty() {
                    fs::create_dir_all(parent).map_err(|e| MxToolsError::Io(e.to_string()))?;
                }
            }
            fs::write(p, format!("{}\n", steps.join("\n")))
                .map_err(|e| MxToolsError::Io(e.to_string()))?;
        }
    }

    Ok(steps)
}

/// Plan a live-system snapshot ISO build (`mx-snapshot` parity).
pub fn plan_snapshot(
    source_root: &Path,
    output_iso: &Path,
    suite: &str,
    compression: &str,
    dry_run: bool,
) -> Result<SnapshotPlan, MxToolsError> {
    validate_safe_path(source_root)?;
    validate_safe_path(output_iso)?;
    validate_suite(suite)?;
    let comp = compression.trim().to_ascii_lowercase();
    if !matches!(comp.as_str(), "zstd" | "xz") {
        return Err(MxToolsError::Validation(format!(
            "unsupported squashfs compression '{compression}'"
        )));
    }

    let steps = vec![
        "exclude transient runtime paths (/proc, /sys, /dev, /run, /tmp)".to_string(),
        format!(
            "mksquashfs {} filesystem.squashfs -comp {comp}",
            source_root.display()
        ),
        format!(
            "xorriso -as mkisofs -o {} (suite={suite}, hybrid UEFI+BIOS)",
            output_iso.display()
        ),
    ];

    if !dry_run {
        if let Some(parent) = output_iso.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| MxToolsError::Io(e.to_string()))?;
            }
        }
        fs::write(
            output_iso,
            format!("SIGMAOS-SNAPSHOT-PLAN suite={suite} comp={comp}\n"),
        )
        .map_err(|e| MxToolsError::Io(e.to_string()))?;
    }

    Ok(SnapshotPlan {
        source_root: source_root.display().to_string(),
        output_iso: output_iso.display().to_string(),
        suite: suite.to_string(),
        compression: comp,
        steps,
        dry_run,
    })
}
