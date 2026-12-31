use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, io, path::PathBuf};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Wave {
    #[default]
    Pink,
    White,
    Sine,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub wave: Wave,
    pub db: i32,
    pub hz: u32,
    pub pulse: bool,
    pub adaptive: bool,
    pub interval: u32,
    pub pulse_db: i32,
    pub pulse_hz: u32,
    pub duration_ms: u32,
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            wave: Wave::Pink,
            db: -60,
            hz: 19000,
            pulse: false,
            adaptive: false,
            interval: 120,
            pulse_db: -32,
            pulse_hz: 90,
            duration_ms: 350,
        }
    }
}
impl Profile {
    fn validate(&mut self) {
        self.db = self.db.clamp(-90, -40);
        self.hz = self.hz.clamp(20, 20000);
        self.interval = self.interval.clamp(10, 900);
        self.pulse_db = self.pulse_db.clamp(-70, -20);
        self.pulse_hz = self.pulse_hz.clamp(30, 500);
        self.duration_ms = self.duration_ms.clamp(50, 3000);
    }
}
#[derive(Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub device: String,
    pub name: String,
    pub paused: bool,
    pub profiles: BTreeMap<String, Profile>,
    pub english: bool,
    pub dark: bool,
    pub hidden: bool,
    pub quit_on_close: bool,
    pub retry: u32,
    pub auto_update: bool,
    pub last_update_check: u64,
}
impl Config {
    pub fn profile(&self) -> Profile {
        self.profiles.get(&self.device).cloned().unwrap_or_default()
    }
    pub fn edit(&mut self) -> &mut Profile {
        self.profiles.entry(self.device.clone()).or_default()
    }
    #[cfg(windows)]
    pub fn text<'a>(&self, zh: &'a str, en: &'a str) -> &'a str {
        if self.english {
            en
        } else {
            zh
        }
    }
    pub fn delay(&self) -> u32 {
        match self.retry {
            3 | 5 | 10 | 30 | 60 => self.retry,
            _ => 10,
        }
    }
    fn parse(data: &[u8]) -> Result<Self, serde_json::Error> {
        let raw: serde_json::Value = serde_json::from_slice(data)?;
        let mut c: Self = serde_json::from_value(raw.clone())?;
        if raw.get("profiles").is_none() {
            let p = c.edit();
            if let Some(db) = raw["db"].as_i64() {
                p.db = db.clamp(-90, -40) as i32
            }
            if raw["white"] == true {
                p.wave = Wave::White
            }
        }
        for p in c.profiles.values_mut() {
            p.validate()
        }
        Ok(c)
    }
    pub fn load(path: &PathBuf, english: bool) -> io::Result<Self> {
        match fs::read(path) {
            Ok(data) => Self::parse(&data).map_err(io::Error::other),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self {
                english,
                ..Self::default()
            }),
            Err(e) => Err(e),
        }
    }
    pub fn save(&self, p: &std::path::Path) -> io::Result<()> {
        fs::create_dir_all(p.parent().unwrap())?;
        let tmp = p.with_extension("tmp");
        fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        // A concurrent reader can briefly prevent Windows from replacing the file.
        // Retry only access/sharing errors, keeping the old settings intact.
        #[cfg(windows)]
        for delay in [5, 15, 40] {
            match fs::rename(&tmp, p) {
                Err(e) if matches!(e.raw_os_error(), Some(5 | 32)) => {
                    std::thread::sleep(std::time::Duration::from_millis(delay));
                }
                result => return result,
            }
        }
        fs::rename(tmp, p)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn upgrade() {
        let mut c =
            Config::parse(br#"{"device":"abc","white":true,"db":-50,"paused":true}"#).unwrap();
        assert!(c.paused);
        assert_eq!(c.profile().wave, Wave::White);
        c.device.clear();
        assert_eq!(c.profile().db, -60);
        c.edit().db = -80;
        c.device = "abc".into();
        assert_eq!(c.profile().db, -50);
    }
    #[test]
    fn validate() {
        let c = Config::parse(
            br#"{"profiles":{"":{"pulse_db":0,"db":0,"duration_ms":1,"interval":0}},"retry":0}"#,
        )
        .unwrap();
        let p = c.profile();
        assert_eq!(
            (p.pulse_db, p.db, p.duration_ms, p.interval, c.delay()),
            (-20, -40, 50, 10, 10)
        );
        assert!(Config::parse(b"{").is_err());
    }
    #[test]
    fn persistence() {
        let path = std::env::temp_dir()
            .join(format!("fermata-test-{}", std::process::id()))
            .join("test.json");
        let mut c = Config::load(&path, true).unwrap();
        assert!(c.english);
        c.edit().pulse = true;
        c.save(&path).unwrap();
        c.retry = 30;
        c.save(&path).unwrap();
        let d = Config::load(&path, false).unwrap();
        assert_eq!(d.delay(), 30);
        assert!(d.profile().pulse);
        fs::remove_file(&path).unwrap();
        fs::remove_dir(path.parent().unwrap()).unwrap()
    }
    #[cfg(windows)]
    #[test]
    fn save_while_reader_closes() {
        use std::os::windows::fs::OpenOptionsExt;
        let path = std::env::temp_dir().join(format!("fermata-reader-{}.json", std::process::id()));
        let mut c = Config::default();
        c.save(&path).unwrap();
        let reader = fs::OpenOptions::new()
            .read(true)
            .share_mode(1) // FILE_SHARE_READ, without FILE_SHARE_DELETE
            .open(&path)
            .unwrap();
        let thread = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(10));
            drop(reader);
        });
        c.edit().adaptive = true;
        c.save(&path).unwrap();
        thread.join().unwrap();
        assert!(Config::load(&path, false).unwrap().profile().adaptive);
        fs::remove_file(path).unwrap();
    }
}
