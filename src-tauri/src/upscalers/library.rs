use super::catalog::{self, Release};
use super::{blob_hash, family_for, family_rank, format_version};
use crate::config::{explain_io, read_json, write_json};
use crate::http;
use crate::winsys::{file_version, trusted_signer, Revocation};
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Imported {
    sha: String,
    file_name: String,
    version: String,
    size: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryEntry {
    pub sha: String,
    pub file_name: String,
    pub label: String,
    pub vendor: String,
    pub version: String,
    pub size: u64,
    pub downloaded: bool,
    pub imported: bool,
}

pub struct Library {
    data_dir: PathBuf,
}

impl Library {
    pub fn new(data_dir: &Path) -> Self {
        Library { data_dir: data_dir.to_path_buf() }
    }

    fn folder(&self) -> PathBuf {
        self.data_dir.join("library")
    }

    fn file(&self, sha: &str) -> PathBuf {
        self.folder().join(format!("{sha}.dll"))
    }

    fn imports_file(&self) -> PathBuf {
        self.data_dir.join("imported.json")
    }

    fn imports(&self) -> Vec<Imported> {
        read_json(&self.imports_file()).unwrap_or_default()
    }

    pub fn entries(&self) -> Vec<LibraryEntry> {
        let imported = self.imports().into_iter().map(|item| {
            (item.file_name, item.version, item.sha, item.size, true)
        });
        let official = catalog::load(&self.data_dir).into_iter().map(|release| {
            let version = release.tag.trim_start_matches('v').to_string();
            (release.file_name().to_string(), version, release.sha, release.size, false)
        });
        let mut entries: Vec<LibraryEntry> = official
            .chain(imported)
            .filter_map(|(file_name, version, sha, size, imported)| {
                let family = family_for(&file_name)?;
                Some(LibraryEntry {
                    downloaded: self.file(&sha).is_file(),
                    label: family.label.into(),
                    vendor: family.vendor.into(),
                    file_name,
                    version,
                    sha,
                    size,
                    imported,
                })
            })
            .collect();
        entries.sort_by_key(|entry| family_rank(&entry.file_name));
        entries
    }

    fn release(&self, sha: &str) -> Result<Release, String> {
        catalog::load(&self.data_dir)
            .into_iter()
            .find(|release| release.sha == sha)
            .ok_or_else(|| "That version is not in the catalogue".into())
    }

    pub fn download(&self, sha: &str, on_progress: impl Fn(u64, u64)) -> Result<(), String> {
        let release = self.release(sha)?;
        let destination = self.file(&release.sha);
        if destination.is_file() {
            return Ok(());
        }
        fs::create_dir_all(self.folder()).map_err(|error| error.to_string())?;
        let partial = destination.with_extension("part");
        let result = fetch(&release, &partial, on_progress)
            .and_then(|_| verify(&partial, release.file_name(), &release.sha, Revocation::Skip))
            .and_then(|_| {
                fs::rename(&partial, &destination).map_err(|error| explain_io(&destination, &error))
            });
        if result.is_err() {
            let _ = fs::remove_file(&partial);
        }
        result
    }

    pub fn import(&self, source: &Path) -> Result<String, String> {
        let file_name = source.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
        let family = family_for(&file_name)
            .ok_or("Choose a DLSS, FSR or XeSS DLL with its original file name")?;
        fs::create_dir_all(self.folder()).map_err(|error| error.to_string())?;
        let sha = blob_hash(source).map_err(|error| explain_io(source, &error))?;
        let destination = self.file(&sha);
        let partial = destination.with_extension("part");
        fs::copy(source, &partial).map_err(|error| explain_io(source, &error))?;
        if let Err(error) = verify(&partial, family.file_name, &sha, Revocation::Check) {
            let _ = fs::remove_file(&partial);
            return Err(error);
        }
        let item = Imported {
            version: file_version(&partial).map(format_version).unwrap_or_else(|| "unknown".into()),
            size: fs::metadata(&partial).map(|data| data.len()).unwrap_or(0),
            file_name: family.file_name.into(),
            sha: sha.clone(),
        };
        fs::rename(&partial, &destination).map_err(|error| explain_io(&destination, &error))?;
        let mut imports = self.imports();
        let in_catalog = self.release(&sha).is_ok();
        if !in_catalog && !imports.iter().any(|known| known.sha == sha) {
            imports.push(item);
            write_json(&self.imports_file(), &imports)?;
        }
        Ok(sha)
    }

    pub fn remove(&self, sha: &str) -> Result<(), String> {
        if !self.entries().iter().any(|entry| entry.sha == sha) {
            return Err("That version is not in the library".into());
        }
        let file = self.file(sha);
        if file.is_file() {
            fs::remove_file(&file).map_err(|error| explain_io(&file, &error))?;
        }
        let mut imports = self.imports();
        imports.retain(|item| item.sha != sha);
        write_json(&self.imports_file(), &imports)
    }

    pub fn verified_file(&self, sha: &str, file_name: &str) -> Result<PathBuf, String> {
        let known = self
            .entries()
            .into_iter()
            .any(|entry| entry.sha == sha && entry.file_name.eq_ignore_ascii_case(file_name));
        if !known {
            return Err(format!("That version does not match {file_name}"));
        }
        let file = self.file(sha);
        if !file.is_file() {
            return Err("Download this version first".into());
        }
        verify(&file, file_name, sha, Revocation::Skip)?;
        Ok(file)
    }
}

fn fetch(release: &Release, partial: &Path, on_progress: impl Fn(u64, u64)) -> Result<(), String> {
    let mut reader = http::stream(&release.url(), release.size + 1)?;
    let mut file = File::create(partial).map_err(|error| explain_io(partial, &error))?;
    let mut buffer = vec![0u8; 256 * 1024];
    let mut received = 0u64;
    loop {
        let read = reader.read(&mut buffer).map_err(|error| format!("Download stopped: {error}"))?;
        if read == 0 {
            break;
        }
        file.write_all(&buffer[..read]).map_err(|error| explain_io(partial, &error))?;
        received += read as u64;
        on_progress(received, release.size);
    }
    Ok(())
}

fn signed_by(signer: &str, expected: &str) -> bool {
    signer.to_lowercase().starts_with(&expected.to_lowercase())
}

fn verify(file: &Path, file_name: &str, sha: &str, revocation: Revocation) -> Result<(), String> {
    let actual = blob_hash(file).map_err(|error| explain_io(file, &error))?;
    if actual != sha {
        return Err(format!("{file_name} failed its integrity check"));
    }
    let family = family_for(file_name).ok_or("Unsupported DLL")?;
    let signer = trusted_signer(file, revocation).ok_or_else(|| match revocation {
        Revocation::Check => format!("{file_name} has no valid signature, or Windows couldn't check it online"),
        Revocation::Skip => format!("{file_name} has no valid signature"),
    })?;
    if !signed_by(&signer, family.signer) {
        return Err(format!("{file_name} is signed by {signer}, expected {}", family.signer));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn similar_company_names_are_not_accepted() {
        assert!(signed_by("NVIDIA Corporation", "NVIDIA Corporation"));
        assert!(signed_by("Advanced Micro Devices, Inc.", "Advanced Micro Devices"));
        assert!(!signed_by("Intelligent Systems Ltd", "Intel Corporation"));
        assert!(!signed_by("Not NVIDIA Corporation", "NVIDIA Corporation"));
    }

    #[test]
    #[ignore = "downloads official DLLs"]
    fn downloads_and_verifies_each_vendor() {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::new(dir.path());
        for file_name in ["libxell.dll", "amd_fidelityfx_loader_dx12.dll", "nvngx_dlssg.dll"] {
            let entry = library.entries().into_iter().find(|entry| entry.file_name == file_name).unwrap();
            library.download(&entry.sha, |_, _| {}).unwrap();
            let file = library.verified_file(&entry.sha, file_name).unwrap();
            println!("{file_name} {} {:?} {:?}", entry.version, file_version(&file), trusted_signer(&file, Revocation::Check));
        }
        let nvidia = library.entries().into_iter().find(|entry| entry.file_name == "nvngx_dlssg.dll").unwrap();
        assert!(library.verified_file(&nvidia.sha, "nvngx_dlss.dll").is_err());

        let fake = dir.path().join("nvngx_dlss.dll");
        fs::write(&fake, "not a real dll").unwrap();
        assert!(library.import(&fake).unwrap_err().contains("signature"));
    }
}
