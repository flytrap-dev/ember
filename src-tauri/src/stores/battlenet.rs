use super::registry;
use crate::model::{Game, LaunchTarget, Store};
use std::path::PathBuf;

fn product_code(uid: &str) -> Option<&'static str> {
    let code = match uid {
        "wow" => "WoW",
        "wow_classic" => "WoWC",
        "diablo3" => "D3",
        "fenris" => "Fen",
        "osi" => "OSI",
        "anbs" => "ANBS",
        "hs_beta" => "WTCG",
        "heroes" => "Hero",
        "prometheus" => "Pro",
        "s1" => "S1",
        "s2" => "S2",
        "w3" => "W3",
        _ => return None,
    };
    Some(code)
}

fn uid(uninstall: &str) -> Option<&str> {
    let tail = uninstall.split("--uid=").nth(1)?;
    tail.split([' ', '"']).next().filter(|uid| !uid.is_empty())
}

pub fn scan() -> Vec<Game> {
    let entries = registry::uninstall_entries();
    let client: Option<PathBuf> = entries
        .iter()
        .find(|(name, _)| name == "Battle.net")
        .and_then(|(_, key)| registry::path(key, "InstallLocation"))
        .map(|dir| dir.join("Battle.net.exe"))
        .filter(|exe| exe.is_file());

    entries
        .iter()
        .filter_map(|(_, key)| {
            let uninstall = registry::text(key, "UninstallString")?;
            if !uninstall.contains("Blizzard Uninstaller") {
                return None;
            }
            let uid = uid(&uninstall)?;
            let launch = match (&client, product_code(uid)) {
                (Some(program), Some(code)) => LaunchTarget::Command {
                    program: program.clone(),
                    before_args: format!("--exec=\"launch {code}\""),
                },
                _ => LaunchTarget::Direct { default_args: String::new() },
            };
            let sends_args = matches!(launch, LaunchTarget::Direct { .. });
            let name = registry::text(key, "DisplayName")?;
            let install_dir = registry::path(key, "InstallLocation")?;
            let mut game = Game::new(Store::Battlenet, uid, name, install_dir, launch);
            game.store_accepts_args = sends_args;
            Some(game)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_uid_from_uninstall_string() {
        let source = r#""C:\ProgramData\Battle.net\Agent\Blizzard Uninstaller.exe" --lang=enUS --uid=prometheus --displayname="Overwatch""#;
        assert_eq!(super::uid(source), Some("prometheus"));
        assert_eq!(super::uid("nothing"), None);
    }
}
