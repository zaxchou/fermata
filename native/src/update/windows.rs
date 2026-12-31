use super::*;
use std::{
    ffi::OsString,
    fs,
    io::{Read, Write},
    os::windows::{
        ffi::{OsStrExt, OsStringExt},
        fs::OpenOptionsExt,
        process::CommandExt,
    },
    path::{Path, PathBuf},
    process::{Command, Stdio},
    ptr::{null, null_mut},
    thread,
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, FreeLibrary, HMODULE},
    Security::Cryptography::*,
    Storage::FileSystem::*,
    System::{
        LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32},
        SystemInformation::GetSystemDirectoryW,
        Threading::*,
    },
};

const API: &str = "https://api.github.com/repos/zaxchou/fermata/releases/latest";
const MAX_EXE: usize = 16 << 20;

pub enum Outcome {
    Current,
    Available(Release),
    Ready(Release, Vec<u8>),
}
pub type Job = thread::JoinHandle<Result<Outcome>>;

// Use the OS copies, never an executable from PATH or the working directory.
// No HTTP client, archive library, or helper process remains loaded at idle.
fn system_tool(name: &str) -> Option<Command> {
    let mut dir = [0u16; 512];
    let n = unsafe { GetSystemDirectoryW(dir.as_mut_ptr(), dir.len() as _) } as usize;
    if n == 0 || n >= dir.len() {
        return None;
    }
    let path = PathBuf::from(OsString::from_wide(&dir[..n]));
    let mut command = Command::new(path.join(name));
    command
        .current_dir(path)
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    Some(command)
}

fn run(mut command: Command, limit: usize) -> Option<Vec<u8>> {
    let mut child = command.spawn().ok()?;
    let mut bytes = Vec::new();
    let read = child
        .stdout
        .take()
        .unwrap()
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes);
    if read.is_err() || bytes.len() > limit {
        let _ = child.kill();
    }
    let status = child.wait().ok()?;
    (read.is_ok() && status.success() && !bytes.is_empty() && bytes.len() <= limit).then_some(bytes)
}

fn fetch(url: &str, limit: usize) -> Result<Vec<u8>> {
    let mut curl = system_tool("curl.exe").ok_or(Error::Network)?;
    curl.args([
        "-q",
        "--fail",
        "--silent",
        "--location",
        "--max-redirs",
        "4",
        "--proto",
        "=https",
        "--proto-redir",
        "=https",
        "--connect-timeout",
        "10",
        "--max-time",
        "60",
        "--user-agent",
        concat!("Fermata/", env!("CARGO_PKG_VERSION")),
        url,
    ]);
    run(curl, limit).ok_or(Error::Network)
}

// Loading bcrypt and version at process startup increases the tray working set.
// Resolve only system DLLs, and release our reference after each operation.
struct Library(HMODULE);

impl Library {
    fn load(name: &str) -> Option<Self> {
        let dll = unsafe {
            LoadLibraryExW(
                wide(Path::new(name)).as_ptr(),
                null_mut(),
                LOAD_LIBRARY_SEARCH_SYSTEM32,
            )
        };
        if dll.is_null() {
            None
        } else {
            Some(Self(dll))
        }
    }

    // SAFETY: T must match the exported Win32 ABI and must not outlive this module.
    unsafe fn symbol<T: Copy>(&self, name: &std::ffi::CStr) -> Option<T> {
        let f = GetProcAddress(self.0, name.as_ptr().cast())?;
        Some(std::mem::transmute_copy(&f))
    }
}
impl Drop for Library {
    fn drop(&mut self) {
        unsafe {
            FreeLibrary(self.0);
        }
    }
}

fn sha256(bytes: &[u8]) -> Result<String> {
    let mut digest = [0; 32];
    unsafe {
        let lib = Library::load("bcrypt.dll").ok_or(Error::Integrity)?;
        type Open =
            unsafe extern "system" fn(*mut BCRYPT_ALG_HANDLE, *const u16, *const u16, u32) -> i32;
        type Hash = unsafe extern "system" fn(
            BCRYPT_ALG_HANDLE,
            *const u8,
            u32,
            *const u8,
            u32,
            *mut u8,
            u32,
        ) -> i32;
        type Close = unsafe extern "system" fn(BCRYPT_ALG_HANDLE, u32) -> i32;
        let open: Open = lib
            .symbol(c"BCryptOpenAlgorithmProvider")
            .ok_or(Error::Integrity)?;
        let hash: Hash = lib.symbol(c"BCryptHash").ok_or(Error::Integrity)?;
        let close: Close = lib
            .symbol(c"BCryptCloseAlgorithmProvider")
            .ok_or(Error::Integrity)?;
        let mut alg = null_mut();
        if open(&mut alg, BCRYPT_SHA256_ALGORITHM, null(), 0) != 0 {
            return Err(Error::Integrity);
        }
        let status = hash(
            alg,
            null(),
            0,
            bytes.as_ptr(),
            bytes.len() as _,
            digest.as_mut_ptr(),
            32,
        );
        close(alg, 0);
        if status != 0 {
            return Err(Error::Integrity);
        }
    }
    Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
}

fn unpack(release: &Release, mut zip: Vec<u8>) -> Result<Vec<u8>> {
    if zip.len() != release.size {
        return Err(Error::Integrity);
    }
    // Windows inbox tar cannot reliably locate ZIP entries on a non-seekable
    // pipe. Pass a file path, but keep extraction on bounded stdout.
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("Fermata-{}-{stamp}.zip", std::process::id()));
    let file = fs::File::create_new(&path).map_err(|_| Error::Unpack)?;
    let result = (|| {
        let mut file = file;
        file.write_all(&zip).map_err(|_| Error::Unpack)?;
        drop(file);
        // Deny writes and deletion from verification through tar's exit.
        let locked = fs::File::options()
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .open(&path)
            .map_err(|_| Error::Unpack)?;
        zip.clear();
        (&locked)
            .take(release.size as u64 + 1)
            .read_to_end(&mut zip)
            .map_err(|_| Error::Unpack)?;
        if zip.len() != release.size || sha256(&zip)? != release.digest {
            return Err(Error::Integrity);
        }
        drop(zip);
        let mut tar = system_tool("tar.exe").ok_or(Error::Unpack)?;
        tar.arg("-xOf").arg(&path).arg("Fermata.exe");
        run(tar, MAX_EXE)
            .filter(|v| v.starts_with(b"MZ"))
            .ok_or(Error::Unpack)
    })();
    let _ = fs::remove_file(path);
    result
}

pub fn start(download: Option<Release>) -> std::io::Result<Job> {
    thread::Builder::new().spawn(move || {
        if let Some(release) = download {
            let zip = fetch(&release.url, release.size)?;
            let bytes = unpack(&release, zip)?;
            Ok(Outcome::Ready(release, bytes))
        } else {
            let doc = fetch(API, 512 * 1024)?;
            Ok(latest(&doc, CURRENT)?.map_or(Outcome::Current, Outcome::Available))
        }
    })
}

fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain([0]).collect()
}

fn has_version(path: &Path, [major, minor, patch]: Version) -> bool {
    let path = wide(path);
    unsafe {
        use std::ffi::c_void;
        type Size = unsafe extern "system" fn(*const u16, *mut u32) -> u32;
        type Get = unsafe extern "system" fn(*const u16, u32, u32, *mut c_void) -> i32;
        type Query =
            unsafe extern "system" fn(*const c_void, *const u16, *mut *mut c_void, *mut u32) -> i32;
        let Some(lib) = Library::load("version.dll") else {
            return false;
        };
        let Some(size) = lib.symbol::<Size>(c"GetFileVersionInfoSizeW") else {
            return false;
        };
        let Some(get) = lib.symbol::<Get>(c"GetFileVersionInfoW") else {
            return false;
        };
        let Some(query) = lib.symbol::<Query>(c"VerQueryValueW") else {
            return false;
        };
        let n = size(path.as_ptr(), null_mut());
        if n == 0 || n > 1 << 20 {
            return false;
        }
        let mut data = vec![0u8; n as usize];
        let mut block = null_mut();
        let mut len = 0;
        if get(path.as_ptr(), 0, n, data.as_mut_ptr().cast()) == 0
            || query(
                data.as_ptr().cast(),
                windows_sys::core::w!("\\"),
                &mut block,
                &mut len,
            ) == 0
            || block.is_null()
            || len < std::mem::size_of::<VS_FIXEDFILEINFO>() as u32
        {
            return false;
        }
        let info = block.cast::<VS_FIXEDFILEINFO>().read_unaligned();
        info.dwSignature == 0xfeef04bd
            && info.dwFileType == VFT_APP as u32
            && info.dwFileVersionMS == (u32::from(major) << 16 | u32::from(minor))
            && info.dwFileVersionLS == u32::from(patch) << 16
    }
}

// MoveFileW refuses to overwrite a user's file, including a prior backup.
fn move_file(from: &Path, to: &Path) -> bool {
    unsafe { MoveFileW(wide(from).as_ptr(), wide(to).as_ptr()) != 0 }
}

fn replace(
    exe: &Path,
    bytes: &[u8],
    expected: Version,
    launch: impl FnOnce() -> bool,
) -> Result<()> {
    let sibling = |suffix: &str| {
        let mut name = exe.as_os_str().to_owned();
        name.push(suffix);
        PathBuf::from(name)
    };
    let staged = sibling(&format!(".{}.new.exe", std::process::id()));
    let backup = sibling(&format!(".v{CURRENT}.bak"));
    let mut file = fs::File::create_new(&staged).map_err(|_| Error::Install)?;
    let saved = file.write_all(bytes).and_then(|_| file.sync_all()).is_ok();
    drop(file);
    let result = (|| {
        if !saved {
            return Err(Error::Install);
        }
        if !has_version(&staged, expected) {
            return Err(Error::Integrity);
        }
        if !move_file(exe, &backup) {
            return Err(Error::Install);
        }
        if move_file(&staged, exe) {
            if launch() {
                return Ok(());
            }
            if !move_file(exe, &staged) {
                return Err(Error::Restore);
            }
        }
        if !move_file(&backup, exe) {
            return Err(Error::Restore);
        }
        Err(Error::Install)
    })();
    if result.is_err() {
        let _ = fs::remove_file(staged);
    }
    result
}

pub fn install(release: &Release, bytes: &[u8], hidden: bool) -> Result<()> {
    let exe = std::env::current_exe().map_err(|_| Error::Install)?;
    replace(&exe, bytes, release.version, || {
        Command::new(&exe)
            .arg(format!("--updated-from={}", std::process::id()))
            .arg(if hidden { "--minimized" } else { "--show" })
            .spawn()
            .is_ok()
    })
}

// Wait before acquiring the single-instance mutex. Never terminate the old process.
pub fn wait_for_previous() {
    if let Some(pid) = std::env::args_os().skip(1).find_map(|s| {
        s.to_str()?
            .strip_prefix("--updated-from=")?
            .parse::<u32>()
            .ok()
    }) {
        unsafe {
            let handle = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
            if !handle.is_null() {
                WaitForSingleObject(handle, 15000);
                CloseHandle(handle);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn digest_and_corruption() {
        let hash = sha256(b"abc").unwrap();
        assert_eq!(
            hash,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let r = Release {
            number: String::new(),
            version: [1, 0, 0],
            url: String::new(),
            size: 3,
            digest: hash,
        };
        assert_eq!(unpack(&r, b"abd".to_vec()), Err(Error::Integrity));
        assert_eq!(unpack(&r, b"ab".to_vec()), Err(Error::Integrity));
    }
    #[test]
    #[ignore = "requires the Windows inbox tar.exe and a release build"]
    fn release_archive_round_trip() {
        let dir = std::env::temp_dir().join(format!("Fermata zip {}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let exe = dir.join("Fermata.exe");
        fs::copy("target/release/fermata.exe", &exe).unwrap();
        assert!(has_version(&exe, version(CURRENT).unwrap()));
        fs::write(dir.join("Quickstart.txt"), "Test").unwrap();
        assert!(system_tool("tar.exe")
            .unwrap()
            .current_dir(&dir)
            .args(["-acf", "release.zip", "Fermata.exe", "Quickstart.txt"])
            .status()
            .unwrap()
            .success());
        let bytes = fs::read(dir.join("release.zip")).unwrap();
        let r = Release {
            number: CURRENT.into(),
            version: version(CURRENT).unwrap(),
            url: String::new(),
            size: bytes.len(),
            digest: sha256(&bytes).unwrap(),
        };
        assert_eq!(unpack(&r, bytes).unwrap(), fs::read(exe).unwrap());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn verify_swap_rollback_and_backup() {
        let dir = std::env::temp_dir().join(format!("Fermata 更新 {}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("Player.exe");
        let backup = dir.join(format!("Player.exe.v{CURRENT}.bak"));
        fs::write(&path, b"old").unwrap();
        let exe = fs::read(std::env::current_exe().unwrap()).unwrap();
        let expected = version(CURRENT).unwrap();
        assert_eq!(
            replace(&path, &exe, [0, 0, 1], || panic!()),
            Err(Error::Integrity)
        );
        assert_eq!(
            replace(&path, &exe, expected, || false),
            Err(Error::Install)
        );
        assert_eq!(fs::read(&path).unwrap(), b"old");
        assert!(!backup.exists());
        replace(&path, &exe, expected, || true).unwrap();
        assert_eq!(fs::read(&path).unwrap(), exe);
        assert_eq!(fs::read(&backup).unwrap(), b"old");
        assert_eq!(
            replace(&path, &exe, expected, || panic!()),
            Err(Error::Install)
        );
        assert_eq!(fs::read(&backup).unwrap(), b"old");
        fs::remove_dir_all(dir).unwrap();
    }
}
