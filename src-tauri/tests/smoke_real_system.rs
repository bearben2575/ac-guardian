use ac_guardian_lib::diagnostics::run_full_diagnostics;
use ac_guardian_lib::exporter::export_diagnostic_bundle;
use ac_guardian_lib::models::{AppConfig, PackageIssueKind, SignatureStatus};
use ac_guardian_lib::repair::CooldownTracker;
use tempfile::tempdir;

#[test]
#[ignore = "reads real local ASUS Armoury Crate files on developer machine"]
fn verify_real_system_read_only() {
    let cfg = AppConfig::default();
    let mut cd = CooldownTracker::default();
    let snap = run_full_diagnostics(&cfg, false, &mut cd);

    println!("Health: {:?}", snap.health);
    println!("Elevated: {}", snap.is_elevated);
    println!("Realtime active: {}", snap.realtime_active);
    println!("Log file: {:?} ({} lines read)", snap.log_file_path, snap.log_total_lines_read);
    println!("RLS flag: {:?}", snap.rls_status_flag);
    println!("Safe to restart: {}", snap.safe_to_restart);
    println!("Reboot pending: CBS={}, WU={}", snap.reboot_status.cbs_pending, snap.reboot_status.wu_required);

    println!("\nServices:");
    for s in &snap.services {
        println!("  {} | {} | {} | PID={:?}", s.name, s.status, s.start_type, s.pid);
    }

    println!("\nPackages ({}):", snap.packages.len());
    for p in &snap.packages {
        println!(
            "  {} / {} / {} | {:?} | install.bat={} | uninstall.bat={} | msis={}",
            p.device_folder,
            p.category_folder,
            p.profile_id,
            p.issue_kind,
            p.has_install_bat,
            p.has_uninstall_bat,
            p.msi_files.len()
        );
        for m in &p.msi_files {
            println!(
                "    MSI: {} v{:?} ({:?}) sig={:?} subject={:?}",
                m.file_name,
                m.product_version,
                m.product_code,
                m.signature.status,
                m.signature.subject
            );
        }
    }

    println!("\nCache sync entries ({}):", snap.cache_sync.len());
    for c in &snap.cache_sync {
        println!(
            "  {} | {} ({}) | INI {}/{} | Reg={:?} | desync={}",
            c.section, c.model, c.profile_id, c.ini_local_version, c.ini_server_version, c.registry_version, c.cache_desynced
        );
    }

    assert!(!snap.realtime_active, "default mode must be manual");
    let pkg_74269 = snap.packages.iter().find(|p| p.profile_id == "74269").expect("74269.zip should be found");
    assert_eq!(pkg_74269.issue_kind, PackageIssueKind::MissingInstallBat);
    assert!(pkg_74269.msi_files.iter().any(|m| m.product_version.as_deref() == Some("2.1.0")));
    assert!(
        pkg_74269.msi_files.iter().any(|m| m.signature.status == SignatureStatus::TrustedAsus),
        "expected ASUSTeK signature on AniMeVisionFont_MB.msi"
    );

    let dir = tempdir().unwrap();
    let out = dir.path().join("bundle.zip");
    export_diagnostic_bundle(&snap, &out).expect("sanitized export should succeed");
    assert!(out.exists());
    println!("\nExported sanitized bundle verified ({} bytes)", std::fs::metadata(&out).unwrap().len());
}
