use super::inside;
use crate::model::{Game, LaunchTarget, Store};
use crate::text::decode;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

const FAMILY_ALPHABET: &[u8; 32] = b"0123456789abcdefghjkmnpqrstvwxyz";

fn publisher_hash(publisher: &str) -> String {
    let utf16: Vec<u8> = publisher.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let digest = Sha256::digest(utf16);
    let mut head = [0u8; 8];
    head.copy_from_slice(&digest[..8]);
    let bits = (u64::from_be_bytes(head) as u128) << 1;
    (0..13)
        .rev()
        .map(|index| FAMILY_ALPHABET[((bits >> (index * 5)) & 31) as usize] as char)
        .collect()
}

fn is_app_id(id: &str) -> bool {
    id.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
}

fn library_folders() -> Vec<PathBuf> {
    (b'C'..=b'Z')
        .map(|letter| PathBuf::from(format!("{}:\\", letter as char)))
        .filter_map(|drive| {
            let custom = fs::read(drive.join(".GamingRoot"))
                .ok()
                .filter(|bytes| bytes.len() > 8 && bytes.starts_with(b"RGBX"))
                .and_then(|bytes| {
                    let units: Vec<u16> = bytes[8..]
                        .chunks_exact(2)
                        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
                        .take_while(|unit| *unit != 0)
                        .collect();
                    inside(&drive, &String::from_utf16_lossy(&units))
                });
            Some(custom.unwrap_or_else(|| drive.join("XboxGames"))).filter(|dir| dir.is_dir())
        })
        .collect()
}

fn read_game(folder: &Path) -> Option<Game> {
    let content = folder.join("Content");
    let source = decode(&fs::read(content.join("MicrosoftGame.config")).ok()?).0;
    let document = roxmltree::Document::parse(source.trim_start_matches('\u{feff}')).ok()?;
    let find = |tag: &str| document.descendants().find(|node| node.tag_name().name() == tag);

    let identity = find("Identity")?;
    let package = identity.attribute("Name")?;
    let family = format!("{package}_{}", publisher_hash(identity.attribute("Publisher")?));
    let executable = find("Executable");
    let app = executable.and_then(|node| node.attribute("Id")).unwrap_or("Game");
    if ![package, app].iter().all(|id| is_app_id(id)) {
        return None;
    }
    let name = find("ShellVisuals")
        .and_then(|node| node.attribute("DefaultDisplayName"))
        .filter(|name| !name.starts_with("ms-resource"))
        .map(str::to_string)
        .or_else(|| Some(folder.file_name()?.to_string_lossy().into_owned()))?;

    let uri = LaunchTarget::Uri(format!("shell:AppsFolder\\{family}!{app}"));
    let mut game = Game::new(Store::Xbox, package, name, content.clone(), uri);
    game.exe = executable
        .and_then(|node| node.attribute("Name"))
        .and_then(|exe| inside(&content, exe))
        .filter(|exe| exe.is_file());
    Some(game)
}

pub fn scan() -> Vec<Game> {
    library_folders()
        .into_iter()
        .filter_map(|root| fs::read_dir(root).ok())
        .flat_map(|entries| entries.flatten())
        .filter_map(|entry| read_game(&entry.path()))
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn hashes_the_known_microsoft_publisher() {
        let publisher = "CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US";
        assert_eq!(super::publisher_hash(publisher), "8wekyb3d8bbwe");
    }
}
