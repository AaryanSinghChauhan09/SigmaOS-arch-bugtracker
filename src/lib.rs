// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS arch-bugtracker - Arch bug tracking and issue management.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BugSeverity {
    Critical,
    High,
    Medium,
    Low,
    Trivial,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BugStatus {
    Open,
    Confirmed,
    InProgress,
    Resolved,
    Closed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bug {
    pub id: String,
    pub title: String,
    pub description: String,
    pub severity: BugSeverity,
    pub status: BugStatus,
    pub package: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BugTracker {
    pub bugs: BTreeMap<String, Bug>,
}

impl BugTracker {
    pub fn new() -> Self {
        Self {
            bugs: BTreeMap::new(),
        }
    }

    pub fn add_bug(&mut self, bug: Bug) {
        self.bugs.insert(bug.id.clone(), bug);
    }

    pub fn remove_bug(&mut self, id: &str) -> Option<Bug> {
        self.bugs.remove(id)
    }

    pub fn get_bug(&self, id: &str) -> Option<&Bug> {
        self.bugs.get(id)
    }

    pub fn list_by_package(&self, package: &str) -> Vec<&Bug> {
        self.bugs
            .values()
            .filter(|b| b.package == package)
            .collect()
    }

    pub fn list_by_severity(&self, severity: BugSeverity) -> Vec<&Bug> {
        self.bugs
            .values()
            .filter(|b| b.severity == severity)
            .collect()
    }

    pub fn state_path() -> PathBuf {
        if let Ok(p) = std::env::var("SIGMAOS_ARCH_BUGTRACKER_FILE") {
            return PathBuf::from(p);
        }
        let base = std::env::var("XDG_STATE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                let mut p = std::env::var("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|_| PathBuf::from("/tmp"));
                p.push(".local/state");
                p
            });
        base.join("sigmaos/arch-bugtracker.json")
    }

    pub fn save_to(&self, path: &PathBuf) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        // Atomic write via sibling temp file + rename; owner-only mode —
        // bug tracker state must not be world-writable state.
        let mut tmp = path.clone().into_os_string();
        tmp.push(".tmp");
        let tmp = PathBuf::from(tmp);
        std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))
                .map_err(|e| e.to_string())?;
        }
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }

    pub fn load_from(path: &PathBuf) -> Result<Self, String> {
        if !path.exists() {
            return Ok(Self::new());
        }
        let json = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str(&json).map_err(|e| e.to_string())
    }
}

impl Default for BugTracker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_tracker() {
        let tracker = BugTracker::new();
        assert_eq!(tracker.bugs.len(), 0);
    }

    #[test]
    fn test_add_bug() {
        let mut tracker = BugTracker::new();
        let bug = Bug {
            id: "BUG-1".to_string(),
            title: "Test".to_string(),
            description: "Test bug".to_string(),
            severity: BugSeverity::Medium,
            status: BugStatus::Open,
            package: "test-pkg".to_string(),
            created_at: chrono::Utc::now().to_rfc3339(),
            updated_at: chrono::Utc::now().to_rfc3339(),
        };
        tracker.add_bug(bug);
        assert_eq!(tracker.bugs.len(), 1);
    }

    #[test]
    fn test_list_by_package() {
        let mut tracker = BugTracker::new();
        let bug = Bug {
            id: "BUG-1".to_string(),
            title: "Test".to_string(),
            description: "Test bug".to_string(),
            severity: BugSeverity::Medium,
            status: BugStatus::Open,
            package: "test-pkg".to_string(),
            created_at: chrono::Utc::now().to_rfc3339(),
            updated_at: chrono::Utc::now().to_rfc3339(),
        };
        tracker.add_bug(bug);
        let results = tracker.list_by_package("test-pkg");
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_persistence() {
        let mut tracker = BugTracker::new();
        let bug = Bug {
            id: "BUG-1".to_string(),
            title: "Test".to_string(),
            description: "Test bug".to_string(),
            severity: BugSeverity::Medium,
            status: BugStatus::Open,
            package: "test-pkg".to_string(),
            created_at: chrono::Utc::now().to_rfc3339(),
            updated_at: chrono::Utc::now().to_rfc3339(),
        };
        tracker.add_bug(bug);
        let path = PathBuf::from("/tmp/test-arch-bugtracker.json");
        tracker.save_to(&path).unwrap();
        let tracker2 = BugTracker::load_from(&path).unwrap();
        assert_eq!(tracker2.bugs.len(), 1);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn test_remove_bug() {
        let mut tracker = BugTracker::new();
        let bug = Bug {
            id: "BUG-1".to_string(),
            title: "Test".to_string(),
            description: "Test bug".to_string(),
            severity: BugSeverity::Medium,
            status: BugStatus::Open,
            package: "test-pkg".to_string(),
            created_at: chrono::Utc::now().to_rfc3339(),
            updated_at: chrono::Utc::now().to_rfc3339(),
        };
        tracker.add_bug(bug);
        let removed = tracker.remove_bug("BUG-1");
        assert!(removed.is_some());
        assert_eq!(tracker.bugs.len(), 0);
    }

    #[test]
    fn test_get_bug() {
        let mut tracker = BugTracker::new();
        let bug = Bug {
            id: "BUG-1".to_string(),
            title: "Test".to_string(),
            description: "Test bug".to_string(),
            severity: BugSeverity::Medium,
            status: BugStatus::Open,
            package: "test-pkg".to_string(),
            created_at: chrono::Utc::now().to_rfc3339(),
            updated_at: chrono::Utc::now().to_rfc3339(),
        };
        tracker.add_bug(bug);
        let retrieved = tracker.get_bug("BUG-1");
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().title, "Test");
    }

    #[test]
    fn test_get_nonexistent_bug() {
        let tracker = BugTracker::new();
        let retrieved = tracker.get_bug("NONEXISTENT");
        assert!(retrieved.is_none());
    }

    #[test]
    fn test_list_by_severity() {
        let mut tracker = BugTracker::new();
        let bug1 = Bug {
            id: "BUG-1".to_string(),
            title: "Critical Bug".to_string(),
            description: "Test bug".to_string(),
            severity: BugSeverity::Critical,
            status: BugStatus::Open,
            package: "pkg1".to_string(),
            created_at: chrono::Utc::now().to_rfc3339(),
            updated_at: chrono::Utc::now().to_rfc3339(),
        };
        let bug2 = Bug {
            id: "BUG-2".to_string(),
            title: "Medium Bug".to_string(),
            description: "Test bug".to_string(),
            severity: BugSeverity::Medium,
            status: BugStatus::Open,
            package: "pkg2".to_string(),
            created_at: chrono::Utc::now().to_rfc3339(),
            updated_at: chrono::Utc::now().to_rfc3339(),
        };
        tracker.add_bug(bug1);
        tracker.add_bug(bug2);
        let critical = tracker.list_by_severity(BugSeverity::Critical);
        assert_eq!(critical.len(), 1);
        let medium = tracker.list_by_severity(BugSeverity::Medium);
        assert_eq!(medium.len(), 1);
    }

    #[test]
    fn test_bug_severity_enum() {
        let severities = [
            BugSeverity::Critical,
            BugSeverity::High,
            BugSeverity::Medium,
            BugSeverity::Low,
            BugSeverity::Trivial,
        ];
        assert_eq!(severities.len(), 5);
    }

    #[test]
    fn test_bug_status_enum() {
        let statuses = [
            BugStatus::Open,
            BugStatus::Confirmed,
            BugStatus::InProgress,
            BugStatus::Resolved,
            BugStatus::Closed,
        ];
        assert_eq!(statuses.len(), 5);
    }

    #[test]
    fn test_state_path_default() {
        let path = BugTracker::state_path();
        assert!(path.to_string_lossy().contains("sigmaos"));
        assert!(path.to_string_lossy().contains("arch-bugtracker.json"));
    }

    #[test]
    fn test_multiple_bugs() {
        let mut tracker = BugTracker::new();
        for i in 0..10 {
            let bug = Bug {
                id: format!("BUG-{}", i),
                title: format!("Bug {}", i),
                description: "Test bug".to_string(),
                severity: BugSeverity::Medium,
                status: BugStatus::Open,
                package: "test-pkg".to_string(),
                created_at: chrono::Utc::now().to_rfc3339(),
                updated_at: chrono::Utc::now().to_rfc3339(),
            };
            tracker.add_bug(bug);
        }
        assert_eq!(tracker.bugs.len(), 10);
    }
}
