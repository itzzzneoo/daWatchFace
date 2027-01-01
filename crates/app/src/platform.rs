//! Small OS-integration helpers: reveal in folder, open settings, local time.

use std::path::Path;
use std::process::Command;

use chrono::{DateTime, Datelike, Local};

/// Open the OS file manager with `path` selected (Windows) or its folder
/// revealed (macOS/Linux). Falls back to opening the parent folder.
pub fn reveal_in_folder(path: &Path) {
    let target = if path.is_file() || path.is_dir() {
        path.to_path_buf()
    } else {
        path.parent().unwrap_or(path).to_path_buf()
    };

    #[cfg(target_os = "windows")]
    {
        let is_file_like = path.is_file() || path.extension().is_some();
        let mut cmd = Command::new("explorer");
        if is_file_like {
            let mut arg = std::ffi::OsString::from("/select,");
            arg.push(target.as_os_str());
            cmd.arg(arg);
        } else {
            cmd.arg(&target);
        }
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        if cmd.spawn().is_err() {
            let _ = Command::new("explorer")
                .arg(target.parent().unwrap_or(&target))
                .spawn();
        }
    }
    #[cfg(target_os = "macos")]
    {
        if Command::new("open").arg("-R").arg(&target).spawn().is_err() {
            let _ = Command::new("open")
                .arg(target.parent().unwrap_or(&target))
                .spawn();
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let folder = if target.is_dir() {
            target.clone()
        } else {
            target
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or(target.clone())
        };
        if Command::new("xdg-open").arg(&folder).spawn().is_err() {
            let _ = Command::new("gio").arg("open").arg(folder).spawn();
        }
    }
}

/// Open the OS Bluetooth settings page where possible.
pub fn open_bluetooth_settings() {
    #[cfg(target_os = "windows")]
    {
        let mut cmd = Command::new("cmd");
        cmd.args(["/C", "start", "", "ms-settings:bluetooth"]);
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
        let _ = cmd.spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open")
            .arg("x-apple.systempreferences:com.apple.preference.bluetooth")
            .spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        const GNOME: (&str, &[&str]) = ("gnome-control-center", &["bluetooth"]);
        const KDE: (&str, &[&str]) = ("systemsettings", &["kcm_bluetooth"]);
        const KDE5: (&str, &[&str]) = ("systemsettings5", &["kcm_bluetooth"]);
        const BLUEMAN: (&str, &[&str]) = ("blueman-manager", &[]);
        const BLUEBERRY: (&str, &[&str]) = ("blueberry", &[]);

        let desktop = std::env::var("XDG_CURRENT_DESKTOP")
            .unwrap_or_default()
            .to_ascii_lowercase();
        let prefer_kde = desktop.contains("kde") || desktop.contains("plasma");
        let candidates: &[(&str, &[&str])] = if prefer_kde {
            &[KDE, KDE5, BLUEMAN, GNOME, BLUEBERRY]
        } else {
            &[GNOME, KDE, KDE5, BLUEMAN, BLUEBERRY]
        };
        for (program, args) in candidates {
            if Command::new(program).args(*args).spawn().is_ok() {
                break;
            }
        }
    }
}

/// Parse an ISO-8601 UTC timestamp into local time.
pub fn parse_local(iso: &str) -> Option<DateTime<Local>> {
    DateTime::parse_from_rfc3339(iso)
        .ok()
        .map(|d| d.with_timezone(&Local))
}

/// Human-readable local "last modified" label, e.g. "Today, 14:05" or
/// "Dec 23, 09:12".
pub fn format_updated_local(iso: &str) -> String {
    let Some(local) = parse_local(iso) else {
        return iso.to_string();
    };
    let now = Local::now();
    if local.date_naive() == now.date_naive() {
        format!("Today, {}", local.format("%H:%M"))
    } else if local.year() == now.year() {
        format!("{}", local.format("%b %d, %H:%M"))
    } else {
        format!("{}", local.format("%Y-%m-%d %H:%M"))
    }
}

/// `HH:MM` in local time for the Saved indicator.
pub fn format_clock_local(dt: DateTime<Local>) -> String {
    dt.format("%H:%M").to_string()
}

/// Format a byte count as `N.N KB`.
pub fn format_kb(bytes: usize) -> String {
    format!("{:.1} KB", bytes as f64 / 1024.0)
}

/// Parse `#RRGGBB` (or `RRGGBB`) into RGB bytes. Also accepts 3-digit hex.
pub fn parse_hex_rgb(s: &str) -> Option<[u8; 3]> {
    let t = s.trim().trim_start_matches('#');
    match t.len() {
        6 => {
            let r = u8::from_str_radix(&t[0..2], 16).ok()?;
            let g = u8::from_str_radix(&t[2..4], 16).ok()?;
            let b = u8::from_str_radix(&t[4..6], 16).ok()?;
            Some([r, g, b])
        }
        3 => {
            let r = u8::from_str_radix(&t[0..1], 16).ok()?;
            let g = u8::from_str_radix(&t[1..2], 16).ok()?;
            let b = u8::from_str_radix(&t[2..3], 16).ok()?;
            Some([r * 17, g * 17, b * 17])
        }
        _ => None,
    }
}

/// Format RGB bytes as canonical uppercase `#RRGGBB`.
pub fn format_hex_rgb(rgb: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_parsing_round_trips() {
        assert_eq!(parse_hex_rgb("#7BE0B0"), Some([0x7B, 0xE0, 0xB0]));
        assert_eq!(parse_hex_rgb("7be0b0"), Some([0x7B, 0xE0, 0xB0]));
        assert_eq!(parse_hex_rgb("#fff"), Some([255, 255, 255]));
        assert_eq!(parse_hex_rgb("nope"), None);
        assert_eq!(format_hex_rgb([0x0b, 0x1f, 0x17]), "#0B1F17");
    }

    #[test]
    fn iso_time_formats_without_panicking() {
        let s = format_updated_local("2026-12-24T10:42:11Z");
        assert!(!s.is_empty());
        assert_eq!(format_updated_local("garbage"), "garbage");
    }
}
