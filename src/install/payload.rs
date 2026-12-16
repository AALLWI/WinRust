use std::path::{Path, PathBuf};

#[cfg(any(feature = "dev-payload", test))]
fn developer_payload_for(exe: &Path) -> Option<PathBuf> {
    let dir = exe.parent()?;
    dir.ends_with(r"target\release").then(|| dir.join(r"..\..\payload"))
}

#[cfg(feature = "dev-payload")]
pub(crate) fn payload_override_for(exe: &Path) -> Option<PathBuf> {
    developer_payload_for(exe)
}

#[cfg(not(feature = "dev-payload"))]
pub(crate) fn payload_override_for(_exe: &Path) -> Option<PathBuf> { None }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn developer_payload_is_only_resolved_from_cargo_release_layout() {
        assert_eq!(
            developer_payload_for(Path::new(r"C:\work\WinRust\target\release\plugin-launcher.exe")),
            Some(PathBuf::from(r"C:\work\WinRust\target\release\..\..\payload"))
        );
        assert_eq!(developer_payload_for(Path::new(r"C:\Users\user\Downloads\WinRust.exe")), None);
        assert_eq!(developer_payload_for(Path::new(r"C:\Program Files\WinRust\WinRust.exe")), None);
    }

    #[cfg(not(feature = "dev-payload"))]
    #[test]
    fn packaged_builds_ignore_disk_payloads() {
        assert_eq!(
            payload_override_for(Path::new(r"C:\work\WinRust\target\release\plugin-launcher.exe")),
            None
        );
    }

    #[cfg(feature = "dev-payload")]
    #[test]
    fn developer_build_only_uses_the_cargo_release_layout() {
        assert_eq!(
            payload_override_for(Path::new(r"C:\work\WinRust\target\release\plugin-launcher.exe")),
            Some(PathBuf::from(r"C:\work\WinRust\target\release\..\..\payload"))
        );
        assert_eq!(
            payload_override_for(Path::new(r"C:\Users\user\Downloads\WinRust.exe")),
            None
        );
    }
}
