use super::{Error, Result, MAX_ZIP};
use rawzip::{CompressionMethod, ZipArchive};

const MAX_EXE: u64 = 16 << 20;
const NAME: &[u8] = b"Fermata.exe";

// Read just one root entry. No archive path ever becomes a filesystem path.
pub(super) fn executable(zip: &[u8]) -> Result<Vec<u8>> {
    if zip.len() > MAX_ZIP {
        return Err(Error::Unpack);
    }
    let archive = ZipArchive::from_slice(zip).map_err(|_| Error::Unpack)?;
    let mut entries = archive.entries();
    let mut candidate = None;
    let mut count = 0;
    while let Some(entry) = entries.next_entry().map_err(|_| Error::Unpack)? {
        count += 1;
        if count > 256 {
            return Err(Error::Unpack);
        }
        if entry.file_path().as_bytes() == NAME {
            if candidate.is_some() || entry.is_dir() || entry.flags().is_encrypted() {
                return Err(Error::Unpack);
            }
            candidate = Some(entry);
        }
    }
    if count != archive.entries_hint() {
        return Err(Error::Unpack);
    }
    let entry = candidate.ok_or(Error::Unpack)?;
    let size = entry.uncompressed_size_hint();
    if !(2..=MAX_EXE).contains(&size) {
        return Err(Error::Unpack);
    }
    let local = archive
        .get_entry(entry.wayfinder())
        .map_err(|_| Error::Unpack)?;
    let header = local.local_header();
    if header.file_path().as_bytes() != NAME
        || header.flags().is_encrypted()
        || header.compression_method() != entry.compression_method()
    {
        return Err(Error::Unpack);
    }
    let data = local.data();
    let exe = match entry.compression_method() {
        CompressionMethod::STORE if data.len() == size as usize => data.to_vec(),
        CompressionMethod::DEFLATE => {
            // A forged size cannot make the decoder grow the output buffer.
            let mut out = vec![0; size as usize];
            let written = miniz_oxide::inflate::decompress_slice_iter_to_slice(
                &mut out,
                std::iter::once(data),
                false,
                false,
            )
            .map_err(|_| Error::Unpack)?;
            if written != out.len() {
                return Err(Error::Unpack);
            }
            out
        }
        _ => return Err(Error::Unpack),
    };
    if !exe.starts_with(b"MZ") || rawzip::crc32(&exe) != entry.crc32() {
        return Err(Error::Unpack);
    }
    Ok(exe)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn package(names: &[&str], bytes: &[u8]) -> Vec<u8> {
        let mut writer = rawzip::ZipArchiveWriter::new(Vec::new());
        for name in names {
            let (mut file, config) = writer
                .new_file(*name)
                .compression_method(CompressionMethod::STORE)
                .start()
                .unwrap();
            let mut data = config.wrap(&mut file);
            data.write_all(bytes).unwrap();
            let (_, descriptor) = data.finish().unwrap();
            file.finish(descriptor).unwrap();
        }
        writer.finish().unwrap()
    }

    #[test]
    fn only_one_root_executable() {
        let data = b"MZpayload";
        let name = "Fermata.exe";
        let zip = package(&["README", name], data);
        assert_eq!(executable(&zip).unwrap(), data);
        for names in [&[name, name][..], &["dir/Fermata.exe"], &["README"]] {
            assert_eq!(executable(&package(names, data)), Err(Error::Unpack));
        }
        assert_eq!(executable(&package(&[name], b"wrong")), Err(Error::Unpack));
        assert_eq!(executable(&zip[..zip.len() - 12]), Err(Error::Unpack));
    }

    #[test]
    fn rejects_corruption_and_forged_headers() {
        let zip = package(&["Fermata.exe"], b"MZpayload");
        let central = zip.windows(4).position(|w| w == b"PK\x01\x02").unwrap();
        for offset in [6, 8, 30, central + 16, central + 24, central + 27] {
            let mut invalid = zip.clone();
            invalid[offset] ^= 1;
            assert_eq!(executable(&invalid), Err(Error::Unpack));
        }
    }
}
