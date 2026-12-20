use crate::models::{MsiMetadata, PackageFinding, PackageIssueKind};
use crate::scanner::{msi_info, signature};
use chrono::{DateTime, Local};
use std::collections::HashSet;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use zip::ZipArchive;

pub fn default_rls_download_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let pf = std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".to_string());
    let pd = std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".to_string());
    dirs.push(PathBuf::from(pf).join("ASUS").join("RLSDownload"));
    dirs.push(PathBuf::from(pd).join("ASUS").join("RLSDownload"));
    dirs
}

fn dir_size_bytes(path: &Path) -> u64 {
    let Ok(meta) = fs::metadata(path) else {
        return 0;
    };
    if meta.is_file() {
        return meta.len();
    }
    let mut total = 0u64;
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            total = total.saturating_add(dir_size_bytes(&entry.path()));
        }
    }
    total
}

fn collect_msi_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_msi_files(&p, out);
        } else if p
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("msi"))
        {
            out.push(p);
        }
    }
}

fn collect_bat_names(dir: &Path, has_install: &mut bool, has_uninstall: &mut bool) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_bat_names(&p, has_install, has_uninstall);
        } else if let Some(name) = p.file_name().and_then(|s| s.to_str()) {
            let lower = name.to_ascii_lowercase();
            if lower == "install.bat" {
                *has_install = true;
            } else if lower == "uninstall.bat" {
                *has_uninstall = true;
            }
        }
    }
}

fn inspect_zip_entries(zip_path: &Path) -> Result<Vec<String>, String> {
    let file = File::open(zip_path).map_err(|e| format!("Failed to open zip: {e}"))?;
    let mut archive = ZipArchive::new(file).map_err(|e| format!("Invalid zip archive: {e}"))?;
    let mut entries = Vec::with_capacity(archive.len());
    for i in 0..archive.len() {
        if let Ok(entry) = archive.by_index(i) {
            let name = entry.name().to_string();
            if !name.ends_with('/') {
                entries.push(name);
            }
        }
    }
    Ok(entries)
}

fn inspect_package_dir(
    root: &Path,
    pkg_dir: &Path,
    ignored_ids: &HashSet<String>,
) -> Option<PackageFinding> {
    let Ok(entries_rd) = fs::read_dir(pkg_dir) else {
        return None;
    };
    let mut zip_files = Vec::new();
    let mut temp_dir: Option<PathBuf> = None;

    for entry in entries_rd.flatten() {
        let p = entry.path();
        if p.is_file()
            && p.extension()
                .and_then(|s| s.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("zip"))
        {
            zip_files.push(p);
        } else if p.is_dir()
            && p.file_name()
                .and_then(|s| s.to_str())
                .is_some_and(|n| n.eq_ignore_ascii_case("Temp"))
        {
            temp_dir = Some(p);
        }
    }

    if zip_files.is_empty() && temp_dir.is_none() {
        return None;
    }

    let rel = pkg_dir.strip_prefix(root).unwrap_or(pkg_dir);
    let parts: Vec<String> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_string())
        .collect();
    let device_folder = parts.first().cloned().unwrap_or_else(|| "Unknown".to_string());
    let profile_id = parts.last().cloned().unwrap_or_else(|| "Unknown".to_string());
    let category_folder = if parts.len() >= 3 {
        parts[1..parts.len() - 1].join("/")
    } else {
        String::new()
    };

    let zip_path = zip_files.first().cloned();
    let mut zip_entries = Vec::new();
    let mut zip_corrupt = false;
    let mut corrupt_reason = String::new();
    let mut has_install_in_zip = false;
    let mut has_uninstall_in_zip = false;
    let mut has_msi_in_zip = false;

    if let Some(zp) = &zip_path {
        match inspect_zip_entries(zp) {
            Ok(list) => {
                for name in &list {
                    let file_name = name
                        .rsplit(['/', '\\'])
                        .next()
                        .unwrap_or(name.as_str())
                        .to_ascii_lowercase();
                    if file_name == "install.bat" {
                        has_install_in_zip = true;
                    } else if file_name == "uninstall.bat" {
                        has_uninstall_in_zip = true;
                    } else if file_name.ends_with(".msi") {
                        has_msi_in_zip = true;
                    }
                }
                zip_entries = list;
            }
            Err(err) => {
                zip_corrupt = true;
                corrupt_reason = err;
            }
        }
    }

    let mut has_install_in_temp = false;
    let mut has_uninstall_in_temp = false;
    let mut msi_paths = Vec::new();
    if let Some(td) = &temp_dir {
        collect_bat_names(td, &mut has_install_in_temp, &mut has_uninstall_in_temp);
        collect_msi_files(td, &mut msi_paths);
    }

    let has_install_bat = has_install_in_zip || has_install_in_temp;
    let has_uninstall_bat = has_uninstall_in_zip || has_uninstall_in_temp;
    let has_any_msi = has_msi_in_zip || !msi_paths.is_empty();

    let mut msi_files: Vec<MsiMetadata> = Vec::new();
    for mp in msi_paths {
        let mut meta = msi_info::read_msi_metadata(&mp);
        meta.signature = signature::verify_authenticode(&mp);
        msi_files.push(meta);
    }

    let (issue_kind, summary) = if ignored_ids.contains(&profile_id) {
        (PackageIssueKind::Ignored, "Ignored by user".to_string())
    } else if zip_corrupt {
        (PackageIssueKind::CorruptArchive, corrupt_reason)
    } else if has_uninstall_bat && has_any_msi && !has_install_bat {
        (
            PackageIssueKind::MissingInstallBat,
            "Contains uninstall.bat and .msi but is missing install.bat".to_string(),
        )
    } else if has_install_in_zip && temp_dir.is_some() && !has_install_in_temp {
        (
            PackageIssueKind::IncompleteExtract,
            "Zip contains install.bat but Temp directory is missing it".to_string(),
        )
    } else {
        (PackageIssueKind::Healthy, "OK".to_string())
    };

    let modified_at = fs::metadata(pkg_dir)
        .and_then(|m| m.modified())
        .ok()
        .map(|t| {
            let dt: DateTime<Local> = t.into();
            dt.format("%Y-%m-%d %H:%M:%S").to_string()
        });

    Some(PackageFinding {
        id: format!("{device_folder}/{category_folder}/{profile_id}"),
        device_folder,
        category_folder,
        profile_id,
        zip_path: zip_path.map(|p| p.display().to_string()),
        extracted_dir: temp_dir.map(|p| p.display().to_string()),
        size_bytes: dir_size_bytes(pkg_dir),
        modified_at,
        entries: zip_entries,
        has_install_bat,
        has_uninstall_bat,
        msi_files,
        issue_kind,
        summary,
    })
}

fn walk_for_packages(
    root: &Path,
    cur: &Path,
    depth: usize,
    ignored_ids: &HashSet<String>,
    out: &mut Vec<PackageFinding>,
) {
    if depth > 5 {
        return;
    }
    if depth >= 1 {
        if let Some(finding) = inspect_package_dir(root, cur, ignored_ids) {
            out.push(finding);
            return;
        }
    }
    let Ok(entries) = fs::read_dir(cur) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            let skip = p
                .file_name()
                .and_then(|s| s.to_str())
                .is_some_and(|n| n.eq_ignore_ascii_case("Temp"));
            if !skip {
                walk_for_packages(root, &p, depth + 1, ignored_ids, out);
            }
        }
    }
}

pub fn scan_rls_packages(roots: &[PathBuf], ignored_profile_ids: &[String]) -> Vec<PackageFinding> {
    let ignored: HashSet<String> = ignored_profile_ids.iter().cloned().collect();
    let mut results = Vec::new();
    for root in roots {
        if root.exists() && root.is_dir() {
            walk_for_packages(root, root, 0, &ignored, &mut results);
        }
    }
    // Sort issues first, then newest/largest.
    results.sort_by(|a, b| {
        let rank = |k: PackageIssueKind| match k {
            PackageIssueKind::MissingInstallBat => 0,
            PackageIssueKind::CorruptArchive => 1,
            PackageIssueKind::IncompleteExtract => 2,
            PackageIssueKind::Healthy => 3,
            PackageIssueKind::Ignored => 4,
        };
        rank(a.issue_kind)
            .cmp(&rank(b.issue_kind))
            .then_with(|| b.modified_at.cmp(&a.modified_at))
    });
    results
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::tempdir;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    fn make_zip(path: &Path, files: &[(&str, &str)]) {
        let f = File::create(path).unwrap();
        let mut zw = ZipWriter::new(f);
        let opts = SimpleFileOptions::default();
        for (name, body) in files {
            zw.start_file(*name, opts).unwrap();
            zw.write_all(body.as_bytes()).unwrap();
        }
        zw.finish().unwrap();
    }

    #[test]
    fn detects_missing_install_bat_and_healthy_zip() {
        let dir = tempdir().unwrap();
        let bad_dir = dir.path().join("ALL MB").join("8_Font").join("74269");
        fs::create_dir_all(&bad_dir).unwrap();
        make_zip(
            &bad_dir.join("74269.zip"),
            &[
                ("AniMeVisionFont_MB/AniMeVisionFont_MB.msi", "fake-msi"),
                ("AniMeVisionFont_MB/uninstall.bat", "@echo off\n"),
            ],
        );

        let ok_dir = dir.path().join("ALL MB").join("8_Font").join("46093");
        fs::create_dir_all(&ok_dir).unwrap();
        make_zip(
            &ok_dir.join("46093.zip"),
            &[
                ("AniMeVisionFont_MB/AniMeVisionFont_MB.msi", "fake-msi"),
                ("AniMeVisionFont_MB/install.bat", "@echo off\n"),
                ("AniMeVisionFont_MB/uninstall.bat", "@echo off\n"),
            ],
        );

        let findings = scan_rls_packages(&[dir.path().to_path_buf()], &[]);
        assert_eq!(findings.len(), 2);
        assert_eq!(findings[0].profile_id, "74269");
        assert_eq!(findings[0].issue_kind, PackageIssueKind::MissingInstallBat);
        assert_eq!(findings[1].profile_id, "46093");
        assert_eq!(findings[1].issue_kind, PackageIssueKind::Healthy);
    }

    #[test]
    fn respects_ignored_profile_ids() {
        let dir = tempdir().unwrap();
        let bad_dir = dir.path().join("ALL MB").join("8_Font").join("74269");
        fs::create_dir_all(&bad_dir).unwrap();
        make_zip(
            &bad_dir.join("74269.zip"),
            &[
                ("pkg/a.msi", "x"),
                ("pkg/uninstall.bat", "x"),
            ],
        );

        let findings = scan_rls_packages(&[dir.path().to_path_buf()], &["74269".to_string()]);
        assert_eq!(findings[0].issue_kind, PackageIssueKind::Ignored);
    }
}
