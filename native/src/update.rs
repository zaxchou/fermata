mod archive;
// The only update channel is the public, stable release for this repository.
// Derive URLs locally. Never run commands or follow asset URLs from JSON.
use serde_json::Value;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::*;

pub const CURRENT: &str = env!("CARGO_PKG_VERSION");
pub const DAY: u64 = 86_400;
pub const MAX_ZIP: usize = 8 << 20;
pub type Version = [u16; 3];

pub fn delay(now: u64, last: u64) -> u32 {
    // Let sign-in settle. Do not postpone checks forever if the clock moved back.
    let remaining = if last == 0 || last > now {
        0
    } else {
        DAY.saturating_sub(now - last)
    };
    remaining.max(45) as u32 * 1000
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(not(windows), allow(dead_code))]
pub enum Error {
    Network,
    Invalid,
    Integrity,
    Unpack,
    Install,
    Restore,
}
type Result<T> = std::result::Result<T, Error>;

fn version(text: &str) -> Option<Version> {
    let mut parts = text.split('.');
    let mut result = [0; 3];
    for value in &mut result {
        let part = parts.next()?;
        if (part.len() > 1 && part.starts_with('0')) || !part.bytes().all(|x| x.is_ascii_digit()) {
            return None;
        }
        *value = part.parse().ok()?;
    }
    parts.next().is_none().then_some(result)
}

#[derive(Debug)]
pub struct Release {
    pub number: String,
    version: Version,
    url: String,
    size: usize,
    digest: String,
}

fn latest(json: &[u8], current: &str) -> Result<Option<Release>> {
    let doc: Value = serde_json::from_slice(json).map_err(|_| Error::Invalid)?;
    if doc["draft"] != false || doc["prerelease"] != false {
        return Err(Error::Invalid);
    }
    let number = doc["tag_name"]
        .as_str()
        .and_then(|v| v.strip_prefix('v'))
        .ok_or(Error::Invalid)?;
    let next = version(number).ok_or(Error::Invalid)?;
    if next <= version(current).ok_or(Error::Invalid)? {
        return Ok(None);
    }
    let file = format!("Fermata-{number}-win-x64.zip");
    let url = format!("https://github.com/zaxchou/fermata/releases/download/v{number}/{file}");
    let mut matches = doc["assets"]
        .as_array()
        .ok_or(Error::Invalid)?
        .iter()
        .filter(|a| a["name"] == file);
    let asset = matches.next().ok_or(Error::Invalid)?;
    if matches.next().is_some()
        || asset["state"] != "uploaded"
        || asset["browser_download_url"] != url
    {
        return Err(Error::Invalid);
    }
    let size = asset["size"]
        .as_u64()
        .filter(|n| (1..=MAX_ZIP as u64).contains(n))
        .ok_or(Error::Invalid)?;
    let digest = asset["digest"]
        .as_str()
        .and_then(|s| s.strip_prefix("sha256:"))
        .filter(|s| s.len() == 64 && s.bytes().all(|x| x.is_ascii_hexdigit()))
        .ok_or(Error::Integrity)?;
    Ok(Some(Release {
        number: number.into(),
        version: next,
        url,
        size: size as usize,
        digest: digest.to_ascii_lowercase(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn fixture() -> Value {
        json!({"draft":false, "prerelease":false,"tag_name":"v2.10.0","assets":[{
            "state":"uploaded","name":"Fermata-2.10.0-win-x64.zip","size":321,
            "browser_download_url":"https://github.com/zaxchou/fermata/releases/download/v2.10.0/Fermata-2.10.0-win-x64.zip",
            "digest":format!("sha256:{}", "ab".repeat(32))
        }]})
    }
    #[test]
    fn stable_numeric_versions_only() {
        assert!(version(CURRENT).is_some());
        let json = fixture().to_string();
        let r = latest(json.as_bytes(), "2.9.99").unwrap().unwrap();
        assert_eq!(r.version, [2, 10, 0]);
        assert_eq!(r.number, "2.10.0");
        assert_eq!(r.size, 321);
        assert!(r.url.ends_with("-win-x64.zip"));
        assert_eq!(r.digest, "ab".repeat(32));
        for s in ["2.10.0", "2.10.1", "3.0.0"] {
            assert!(latest(json.as_bytes(), s).unwrap().is_none());
        }
        for bad in [
            "",
            "2.1",
            "2.01.0",
            "2.+1.0",
            "2.1.0.0",
            "2.1.0-rc1",
            "2.1.0/evil",
            "65536.1.0",
        ] {
            assert!(version(bad).is_none());
        }
    }

    #[test]
    fn refuse_untrusted_or_incomplete_assets() {
        let check = |v: Value| assert!(latest(v.to_string().as_bytes(), "2.0.0").is_err());
        for key in ["draft", "prerelease"] {
            let mut v = fixture();
            v[key] = json!(true);
            check(v);
        }
        for (key, value) in [
            ("digest", Value::Null),
            ("digest", json!("sha256:xyz")),
            ("size", json!(0)),
            ("size", json!(MAX_ZIP + 1)),
            ("state", json!("new")),
            ("name", json!("source.zip")),
            ("browser_download_url", json!("https://example.org/file")),
        ] {
            let mut v = fixture();
            v["assets"][0][key] = value;
            check(v);
        }
        let mut v = fixture();
        let second = v["assets"][0].clone();
        v["assets"].as_array_mut().unwrap().push(second);
        check(v);
    }

    #[test]
    fn schedule_survives_restart_and_clock_change() {
        assert_eq!(delay(1_000_000, 0), 45000);
        assert_eq!(delay(1_000_000, 999_940), 86_340_000);
        assert_eq!(delay(1_000_000, 1_000_001), 45000);
        assert_eq!(delay(1_000_000, 1), 45000);
    }
}
