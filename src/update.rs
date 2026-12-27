//! Keeping the game up to date. On a computer the new version is put in the place of the
//! program (src/update_desktop.rs). On Android, the phone installs it after asking the
//! player (src/update_android.rs).

#[cfg(not(target_os = "android"))]
#[path = "update_desktop.rs"]
mod system;
#[cfg(target_os = "android")]
#[path = "update_android.rs"]
mod system;

#[cfg(target_os = "android")]
pub use system::{checked, status};
pub use system::{finish, Updater};

#[allow(dead_code)] // no system uses them all
#[derive(Clone, Debug, Default, PartialEq)]
pub enum State {
    #[default]
    Idle,
    Checking,
    Newest,
    /// This version can be downloaded, when the player wants it.
    Available(String),
    Downloading(String),
    /// Android is asking the player whether to install this version.
    Asking(String),
    /// This version is in place, for the next start.
    Ready(String),
    Failed(String),
}

/// "0.6.0" as numbers, which compare as versions do.
fn numbers(version: &str) -> Option<[u32; 3]> {
    let parts: Vec<u32> = version.split('.').map(|n| n.parse().ok()).collect::<Option<_>>()?;
    parts.try_into().ok()
}

/// The Android app of a release, as android.txt in the release describes it.
#[cfg(any(target_os = "android", test))]
#[derive(Clone, Debug, PartialEq)]
pub struct App {
    pub version: String,
    pub size: u64,
    /// SHA-256, in hexadecimal.
    pub checksum: String,
}

/// Reads android.txt, which .github/workflows/build.yml writes. None if it's something else.
#[cfg(any(target_os = "android", test))]
fn read_app(text: &str) -> Option<App> {
    let value = |key: &str| {
        text.lines().filter_map(|l| l.split_once('=')).find(|(k, _)| k.trim() == key).map(|(_, v)| v.trim())
    };
    let version = value("version").filter(|v| numbers(v).is_some())?;
    let checksum = value("sha256").filter(|c| c.len() == 64 && c.bytes().all(|b| b.is_ascii_hexdigit()))?;
    Some(App { version: version.into(), size: value("size")?.parse().ok()?, checksum: checksum.to_lowercase() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_a_release_says_about_android() {
        let sum = "ab".repeat(32);
        let text = format!("version=0.10.0\nsize=4021760\nsha256={sum}\n");
        let app = App { version: "0.10.0".into(), size: 4021760, checksum: sum.clone() };
        assert_eq!(read_app(&text), Some(app));
        for other in ["", "Not Found", "<html lang=en>Sign in</html>", "version=0.10.0\nsize=5\nsha256=12"] {
            assert_eq!(read_app(other), None, "{other}");
        }
        assert_eq!(read_app(&text.replace("0.10.0", "soon")), None);
    }

    #[test]
    fn versions_compare_as_numbers() {
        assert!(numbers("0.10.0") > numbers("0.9.3"));
        assert_eq!(numbers("1.2"), None);
    }
}
