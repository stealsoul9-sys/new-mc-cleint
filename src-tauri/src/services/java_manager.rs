use crate::models::resource::JavaInstallation;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct JavaManager;

impl JavaManager {
    /// Detects installed Java runtimes on Windows, macOS, and Linux.
    pub fn detect_installations() -> Vec<JavaInstallation> {
        let mut candidates: Vec<PathBuf> = Vec::new();
        let mut seen = HashSet::new();
        let mut results = Vec::new();

        // Check JAVA_HOME
        if let Ok(java_home) = std::env::var("JAVA_HOME") {
            let bin = if cfg!(windows) {
                PathBuf::from(java_home).join("bin").join("java.exe")
            } else {
                PathBuf::from(java_home).join("bin").join("java")
            };
            candidates.push(bin);
        }

        // Check PATH binary
        candidates.push(PathBuf::from(if cfg!(windows) { "java.exe" } else { "java" }));

        #[cfg(windows)]
        {
            for root in [
                r"C:\Program Files\Eclipse Adoptium",
                r"C:\Program Files\Java",
                r"C:\Program Files\Microsoft",
                r"C:\Program Files\Zulu",
                r"C:\Program Files\BellSoft",
            ] {
                if let Ok(entries) = std::fs::read_dir(root) {
                    for entry in entries.flatten() {
                        candidates.push(entry.path().join("bin").join("java.exe"));
                    }
                }
            }
        }

        #[cfg(not(windows))]
        {
            for root in ["/usr/lib/jvm", "/Library/Java/JavaVirtualMachines"] {
                if let Ok(entries) = std::fs::read_dir(root) {
                    for entry in entries.flatten() {
                        candidates.push(entry.path().join("bin").join("java"));
                        candidates.push(entry.path().join("Contents/Home/bin/java"));
                    }
                }
            }
        }

        for candidate in candidates {
            if let Some(info) = Self::inspect_java(&candidate) {
                if seen.insert(info.path.clone()) {
                    results.push(info);
                }
            }
        }

        results.sort_by(|a, b| b.major.cmp(&a.major));
        results
    }

    pub fn inspect_java(path: &Path) -> Option<JavaInstallation> {
        let output = Command::new(path).arg("-version").output().ok()?;
        let text = format!(
            "{}\n{}",
            String::from_utf8_lossy(&output.stderr),
            String::from_utf8_lossy(&output.stdout)
        );
        let version = Self::parse_version_string(&text)?;
        let major = Self::parse_major(&version);
        let canonical = std::fs::canonicalize(path)
            .unwrap_or_else(|_| path.to_path_buf())
            .to_string_lossy()
            .to_string();
        Some(JavaInstallation {
            path: canonical,
            version,
            major,
        })
    }

    fn parse_version_string(output: &str) -> Option<String> {
        for line in output.lines() {
            if let Some(start) = line.find('"') {
                if let Some(end) = line[start + 1..].find('"') {
                    return Some(line[start + 1..start + 1 + end].to_string());
                }
            }
        }
        None
    }

    fn parse_major(version: &str) -> u32 {
        let parts: Vec<&str> = version.split('.').collect();
        if let Some(first) = parts.first() {
            if *first == "1" {
                return parts.get(1).and_then(|s| s.parse().ok()).unwrap_or(8);
            }
            return first.parse().unwrap_or(0);
        }
        0
    }
}
