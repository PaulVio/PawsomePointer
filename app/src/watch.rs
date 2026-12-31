//! Sees whether the file of the present character was changed.
use std::{fs, path::PathBuf, time::SystemTime};

#[derive(Default)]
pub struct Watch { file: Option<PathBuf>, stamp: Option<(SystemTime, u64)> }

impl Watch {
    pub fn new(file: Option<PathBuf>) -> Watch { let mut w = Watch { file, stamp: None }; w.changed(); w }
    /// The file, if it is not as it was the last time. One that is gone has not changed: the character stays.
    pub fn changed(&mut self) -> Option<&PathBuf> {
        let m = fs::metadata(self.file.as_ref()?).ok()?;
        let stamp = Some((m.modified().ok()?, m.len()));
        (std::mem::replace(&mut self.stamp, stamp) != stamp).then_some(self.file.as_ref()).flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_change_is_told_once() {
        let file = std::env::temp_dir().join(format!("paw-watch-{}.toml", std::process::id()));
        fs::write(&file, "one").unwrap();
        let mut w = Watch::new(Some(file.clone()));
        assert!(w.changed().is_none());
        fs::write(&file, "two, longer").unwrap();
        assert_eq!(w.changed(), Some(&file));
        assert!(w.changed().is_none());
        fs::remove_file(&file).unwrap();
        assert!(w.changed().is_none());
        fs::write(&file, "three").unwrap();
        assert_eq!(w.changed(), Some(&file));
        fs::remove_file(&file).unwrap();
        assert!(Watch::new(None).changed().is_none());
    }
}
