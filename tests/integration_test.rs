use std::fs;
use std::path::Path;

use sigmaos_mx_tools_lib::{
    plan_boot_repair, plan_snapshot, validate_safe_path, BootRepairMode, MxToolsError,
};

#[test]
fn boot_repair_dry_run_and_apply_write_audit_plan() {
    // Arrange
    let out = std::env::temp_dir().join("sigmaos_mx_boot_repair.sh");
    let _ = fs::remove_file(&out);

    // Act
    let dry = plan_boot_repair(
        "/dev/vda",
        Path::new("/mnt/target"),
        BootRepairMode::ReinstallGrubUefi,
        Some(&out),
        true,
    )
    .expect("dry run succeeds");
    let exists_dry = out.exists();
    let applied = plan_boot_repair(
        "/dev/vda",
        Path::new("/mnt/target"),
        BootRepairMode::ReinstallGrubUefi,
        Some(&out),
        false,
    )
    .expect("apply succeeds");
    let exists_apply = out.exists();
    let _ = fs::remove_file(&out);

    // Assert
    assert_eq!(dry.len(), 4);
    assert!(!exists_dry);
    assert_eq!(applied.len(), 4);
    assert!(exists_apply);
}

#[test]
fn snapshot_rejects_floating_suite_and_traversal() {
    // Arrange
    let bad_path = Path::new("../outside.iso");
    let out_iso = std::env::temp_dir().join("sigmaos_mx_snapshot.iso");

    // Act
    let suite_err =
        plan_snapshot(Path::new("/"), &out_iso, "stable", "zstd", true).expect_err("must fail");
    let trav_err = validate_safe_path(bad_path).expect_err("traversal must fail");

    // Assert
    assert_eq!(suite_err, MxToolsError::FloatingSuite("stable".into()));
    assert!(matches!(trav_err, MxToolsError::UnsafePath(_)));
}
