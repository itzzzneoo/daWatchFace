//! Small filesystem helpers: atomic writes and hashing.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

use sha2::{Digest, Sha256};

/// Lower-case hex SHA-256 of a byte slice.
pub fn sha256_hex(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    let out = h.finalize();
    let mut s = String::with_capacity(out.len() * 2);
    for b in out.iter() {
        use std::fmt::Write as _;
        let _ = write!(s, "{b:02x}");
    }
    s
}

/// SHA-256 of a file's contents, or an IO error.
pub fn sha256_file(path: &Path) -> io::Result<String> {
    let data = fs::read(path)?;
    Ok(sha256_hex(&data))
}

/// Short form used in toasts: first 4 + "…" + last 4 hex chars, or the whole
/// short hash if it is already short.
pub fn short_hash(hex: &str) -> String {
    if hex.len() <= 12 {
        hex.to_string()
    } else {
        format!("{}…{}", &hex[..4], &hex[hex.len() - 4..])
    }
}

/// Write `bytes` to `path` atomically: create a temp file in the same folder,
/// write + flush + sync, then rename over the destination.
///
/// On Windows, `fs::rename` fails when the destination exists, so the
/// destination is removed first only after the temp file is fully written.
/// If anything fails before the rename, the previous good file is untouched.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let parent = path.parent().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "target path has no parent folder",
        )
    })?;
    if !parent.as_os_str().is_empty() {
        fs::create_dir_all(parent)?;
    }
    let file_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "target has no file name"))?;
    let tmp_path = parent.join(format!(".{file_name}.tmp"));

    // Write the whole temp file first.
    {
        let mut f = File::create(&tmp_path)?;
        f.write_all(bytes)?;
        f.flush()?;
        let _ = f.sync_all();
    }

    // Replace. std::fs::rename replaces existing files on Unix; on Windows it
    // does not, so remove the old file when needed.
    match fs::rename(&tmp_path, path) {
        Ok(()) => Ok(()),
        Err(first_err) => {
            if path.exists() {
                if let Err(e) = fs::remove_file(path) {
                    let _ = fs::remove_file(&tmp_path);
                    return Err(e);
                }
                if let Err(e) = fs::rename(&tmp_path, path) {
                    let _ = fs::remove_file(&tmp_path);
                    return Err(e);
                }
                Ok(())
            } else {
                let _ = fs::remove_file(&tmp_path);
                Err(first_err)
            }
        }
    }
}

/// Recursively copy `src` into `dst` (creating folders as needed).
pub fn copy_dir_all(src: &Path, dst: &Path) -> io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let dest = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_all(&entry.path(), &dest)?;
        } else {
            fs::copy(entry.path(), &dest)?;
        }
    }
    Ok(())
}

/// Sanitise a user-entered file name: replace path separators and reserved
/// characters with `_`, trim trailing dots/spaces, and never allow a path.
/// Returns `fallback` when nothing usable remains.
pub fn sanitise_file_name(name: &str, fallback: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.trim().chars() {
        let bad =
            matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control();
        out.push(if bad { '_' } else { c });
    }
    let trimmed = out.trim_end_matches(['.', ' ']).trim_start();
    if trimmed.is_empty() || trimmed == "." || trimmed == ".." {
        fallback.to_string()
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_known_vector() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn atomic_write_creates_and_replaces() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("nested").join("file.bin");
        write_atomic(&p, b"first").unwrap();
        assert_eq!(fs::read(&p).unwrap(), b"first");
        write_atomic(&p, b"second").unwrap();
        assert_eq!(fs::read(&p).unwrap(), b"second");
        // No temp file left behind.
        let leftovers: Vec<_> = fs::read_dir(p.parent().unwrap())
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "temp files left: {leftovers:?}");
    }

    #[test]
    fn sanitises_file_names() {
        assert_eq!(sanitise_file_name("My face", "x.bin"), "My face");
        assert_eq!(sanitise_file_name("a/b:c*?", "x.bin"), "a_b_c__");
        assert_eq!(sanitise_file_name("..", "x.bin"), "x.bin");
        assert_eq!(sanitise_file_name("name... ", "x.bin"), "name");
        assert_eq!(sanitise_file_name("   ", "x.bin"), "x.bin");
    }

    #[test]
    fn short_hash_formats() {
        assert_eq!(short_hash("abcdef0123456789"), "abcd…6789");
        assert_eq!(short_hash("abc"), "abc");
    }
}
