//! Local player progress. Keep serialized field order compatible with existing saves.
#[derive(Default, Clone)]
pub struct Save {
    pub(crate) read_only: bool,
    pub bank: i32,
    pub open: i32,
    pub wins: i32,
    pub best: i32,
    pub kills: i32,
    pub runs: i32,
    pub chip: usize,
    pub music: usize,
    pub sound: usize,
    pub quiet: bool,
    pub numbers: bool,
    pub show_fps: bool,
    pub daily: i32,
    pub day: i32,
    pub record: [i32; 6],
}
impl Save {
    fn path() -> std::path::PathBuf {
        #[cfg(test)]
        return std::env::temp_dir().join(format!("static-bloom-test-{}.txt", std::process::id()));
        #[cfg(not(test))]
        {
            let p = std::env::var_os("LOCALAPPDATA")
                .map(std::path::PathBuf::from)
                .unwrap_or_default()
                .join("StaticBloom");
            let _ = std::fs::create_dir_all(&p);
            p.join("profile.txt")
        }
    }
    pub fn load() -> Self {
        Self::load_from(&Self::path())
    }
    fn load_from(path: &std::path::Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(text) => Self::from_profile(&text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Self::fresh(),
            Err(_) => Self {
                read_only: true,
                ..Self::fresh()
            },
        }
    }
    fn fresh() -> Self {
        Self {
            open: 71,
            music: 3,
            sound: 4,
            numbers: true,
            ..Default::default()
        }
    }
    fn from_profile(f: &str) -> Self {
        // Never skip a broken field. That would shift all following values
        // and could overwrite a newer or damaged save on the next settings change.
        let parsed = f
            .split_whitespace()
            .map(str::parse::<i32>)
            .collect::<Result<Vec<_>, _>>();
        let mut s = Self::fresh();
        if let Some(v) = parsed.ok().filter(|v| matches!(v.len(), 19 | 20)) {
            s.bank = v[0];
            s.open = v[1] | 71;
            s.wins = v[2];
            s.best = v[3];
            s.kills = v[4];
            s.runs = v[5];
            s.chip = v[6].clamp(0, 5) as usize;
            s.music = v[7].clamp(0, 5) as usize;
            s.sound = v[8].clamp(0, 5) as usize;
            s.quiet = v[9] != 0;
            s.numbers = v[10] != 0;
            s.daily = v[11];
            s.day = v[12];
            s.record.copy_from_slice(&v[13..19]);
            s.show_fps = v.get(19) == Some(&1);
        } else {
            s.read_only = true;
        }
        s
    }
    pub fn write(&self) -> bool {
        self.write_to(&Self::path())
    }
    fn write_to(&self, p: &std::path::Path) -> bool {
        if self.read_only {
            return false;
        }
        let mut v = vec![
            self.bank,
            self.open,
            self.wins,
            self.best,
            self.kills,
            self.runs,
            self.chip as i32,
            self.music as i32,
            self.sound as i32,
            self.quiet as i32,
            self.numbers as i32,
            self.daily,
            self.day,
        ];
        v.extend(self.record);
        v.push(self.show_fps as i32);
        let tmp = p.with_extension(format!("{}.tmp", std::process::id()));
        std::fs::write(
            &tmp,
            v.iter().map(i32::to_string).collect::<Vec<_>>().join(" "),
        )
        .and_then(|_| std::fs::rename(tmp, p))
        .is_ok()
    }
    pub fn has(&self, i: usize) -> bool {
        self.open & (1 << i) != 0
    }
}

#[test]
fn earlier_profiles_keep_progress_with_fps_hidden() {
    let s = Save::from_profile("25 127 3 5500 700 10 2 3 4 0 1 666 10 12 9 4 3 7 5");
    assert_eq!(s.record, [12, 9, 4, 3, 7, 5]);
    assert_eq!((s.bank, s.best, s.chip), (25, 5500, 2));
    assert!(!s.show_fps);
}

#[test]
fn unsupported_profiles_are_preserved() {
    let path =
        std::env::temp_dir().join(format!("static-bloom-invalid-{}.txt", std::process::id()));
    for body in [
        "25 127 3 corrupt 700 10 2 3 4 0 1 666 10 12 9 4 3 7 5 1",
        "25 127 3 5500 700 10 2 3 4 0 1 666 10 12 9 4 3 7 5 1 88",
    ] {
        std::fs::write(&path, body).unwrap();
        let profile = Save::load_from(&path);
        assert!(profile.read_only);
        assert!(!profile.write_to(&path));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), body);
    }
    std::fs::remove_file(&path).unwrap();
}
