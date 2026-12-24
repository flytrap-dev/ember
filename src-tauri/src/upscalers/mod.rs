pub mod catalog;
pub mod library;
pub mod models;
pub mod neural;
pub mod swap;

use sha1::{Digest, Sha1};
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

pub struct Family {
    pub file_name: &'static str,
    pub label: &'static str,
    pub vendor: &'static str,
    pub signer: &'static str,
}

const fn family(
    file_name: &'static str,
    label: &'static str,
    vendor: &'static str,
    signer: &'static str,
) -> Family {
    Family { file_name, label, vendor, signer }
}

pub const FAMILIES: &[Family] = &[
    family("nvngx_dlss.dll", "DLSS Super Resolution", "nvidia", "NVIDIA Corporation"),
    family("nvngx_dlssd.dll", "DLSS Ray Reconstruction", "nvidia", "NVIDIA Corporation"),
    family("nvngx_dlssg.dll", "DLSS Frame Generation", "nvidia", "NVIDIA Corporation"),
    family("amd_fidelityfx_upscaler_dx12.dll", "FSR Upscaler", "amd", "Advanced Micro Devices"),
    family("amd_fidelityfx_framegeneration_dx12.dll", "FSR Frame Generation", "amd", "Advanced Micro Devices"),
    family("amd_fidelityfx_loader_dx12.dll", "FSR Loader", "amd", "Advanced Micro Devices"),
    family("amd_fidelityfx_dx12.dll", "FSR 3.1 (DX12)", "amd", "Advanced Micro Devices"),
    family("amd_fidelityfx_vk.dll", "FSR 3.1 (Vulkan)", "amd", "Advanced Micro Devices"),
    family("libxess.dll", "XeSS Super Resolution", "intel", "Intel Corporation"),
    family("libxess_dx11.dll", "XeSS (DX11)", "intel", "Intel Corporation"),
    family("libxess_fg.dll", "XeSS Frame Generation", "intel", "Intel Corporation"),
    family("libxell.dll", "Xe Low Latency", "intel", "Intel Corporation"),
];

pub fn family_for(file_name: &str) -> Option<&'static Family> {
    FAMILIES.iter().find(|family| family.file_name.eq_ignore_ascii_case(file_name))
}

pub fn family_rank(file_name: &str) -> usize {
    FAMILIES
        .iter()
        .position(|family| family.file_name.eq_ignore_ascii_case(file_name))
        .unwrap_or(FAMILIES.len())
}

pub fn blob_hash(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha1::new();
    hasher.update(format!("blob {}\0", file.metadata()?.len()));
    let mut buffer = vec![0u8; 1 << 20];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect())
}

pub fn format_version(version: [u16; 4]) -> String {
    version.map(|part| part.to_string()).join(".")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_git_blob_hashes() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a");
        std::fs::write(&file, "hello\n").unwrap();
        assert_eq!(blob_hash(&file).unwrap(), "ce013625030ba8dba906f756967f9e9ca394464a");
    }
}
