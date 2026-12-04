//! HeroPortal's own setting: `~/.config/hero/portal.conf`, `warm = true` to
//! keep the backend running with a dialog process already started, so dialogs
//! open faster (a few MB resident). Off by default.

use std::path::PathBuf;

pub fn path() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"))
        .join("hero/portal.conf")
}

pub fn warm_in(text: &str) -> bool {
    text.lines().filter_map(|l| l.split_once('=')).any(|(k, v)| k.trim() == "warm" && matches!(v.trim(), "true" | "yes" | "on" | "1"))
}

pub fn warm() -> bool {
    std::fs::read_to_string(path()).map(|t| warm_in(&t)).unwrap_or(false)
}

pub fn set_warm(on: bool) -> Result<(), String> {
    let p = path();
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    std::fs::write(&p, format!("# HeroPortal: keep a dialog ready so dialogs open faster (a few MB resident)\nwarm = {on}\n")).map_err(|e| format!("{}: {e}", p.display()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads() {
        assert!(super::warm_in("# x\nwarm = true\n"));
        assert!(!super::warm_in("warm = false\n"));
        assert!(!super::warm_in(""));
    }
}
