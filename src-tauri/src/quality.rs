use crate::config::{explain_io, write_atomic};
use crate::inspect::unreal_project;
use crate::model::{Engine, Game, Store};
use crate::stores::steam;
use crate::text::{decode, encode};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const SCALABILITY: &str = "ScalabilityGroups";
const UNREAL_LEVELS: [(&str, &str); 4] = [("0", "Low"), ("1", "Medium"), ("2", "High"), ("3", "Epic")];

struct SettingSpec {
    key: &'static str,
    label: &'static str,
    options: &'static [(&'static str, &'static str)],
    preset_values: Option<[&'static str; 4]>,
}

const PRESETS: [(&str, &str, &str); 4] = [
    ("performance", "Performance", "Highest frame rate"),
    ("balanced", "Balanced", "Good image, steady frames"),
    ("quality", "Quality", "Sharper, heavier on the GPU"),
    ("ultra", "Ultra", "Everything at maximum"),
];

const fn unreal(key: &'static str, label: &'static str, preset: [&'static str; 4]) -> SettingSpec {
    SettingSpec { key, label, options: &UNREAL_LEVELS, preset_values: Some(preset) }
}

const UNREAL_SETTINGS: &[SettingSpec] = &[
    unreal("sg.TextureQuality", "Textures", ["1", "2", "3", "3"]),
    unreal("sg.ShadowQuality", "Shadows", ["0", "1", "2", "3"]),
    unreal("sg.ViewDistanceQuality", "View distance", ["1", "2", "2", "3"]),
    unreal("sg.AntiAliasingQuality", "Anti-aliasing", ["0", "1", "2", "3"]),
    unreal("sg.GlobalIlluminationQuality", "Global illumination", ["0", "1", "2", "3"]),
    unreal("sg.ReflectionQuality", "Reflections", ["0", "1", "2", "3"]),
    unreal("sg.PostProcessQuality", "Post processing", ["0", "1", "2", "3"]),
    unreal("sg.EffectsQuality", "Effects", ["0", "1", "2", "3"]),
    unreal("sg.FoliageQuality", "Foliage", ["0", "1", "2", "3"]),
    unreal("sg.ShadingQuality", "Shading", ["0", "1", "2", "3"]),
    SettingSpec {
        key: "bUseVSync",
        label: "VSync",
        options: &[("False", "Off"), ("True", "On")],
        preset_values: None,
    },
    SettingSpec {
        key: "FrameRateLimit",
        label: "Frame limit",
        options: &[
            ("0.000000", "None"),
            ("60.000000", "60"),
            ("120.000000", "120"),
            ("144.000000", "144"),
            ("240.000000", "240"),
        ],
        preset_values: None,
    },
];

const CS2_SETTINGS: &[SettingSpec] = &[
    SettingSpec {
        key: "setting.msaa_samples",
        label: "Anti-aliasing",
        options: &[("0", "Off"), ("2", "2x"), ("4", "4x"), ("8", "8x")],
        preset_values: Some(["0", "2", "4", "8"]),
    },
    SettingSpec {
        key: "setting.videocfg_shadow_quality",
        label: "Shadows",
        options: &[("0", "Low"), ("1", "Medium"), ("2", "High"), ("3", "Very high")],
        preset_values: Some(["0", "1", "2", "3"]),
    },
    SettingSpec {
        key: "setting.videocfg_texture_detail",
        label: "Textures",
        options: &[("0", "Low"), ("1", "Medium"), ("2", "High")],
        preset_values: Some(["0", "1", "2", "2"]),
    },
    SettingSpec {
        key: "setting.shaderquality",
        label: "Shaders",
        options: &[("0", "Low"), ("1", "High")],
        preset_values: Some(["0", "0", "1", "1"]),
    },
    SettingSpec {
        key: "setting.videocfg_particle_detail",
        label: "Particles",
        options: &[("0", "Low"), ("1", "Medium"), ("2", "High"), ("3", "Very high")],
        preset_values: Some(["0", "1", "2", "3"]),
    },
    SettingSpec {
        key: "setting.videocfg_ao_detail",
        label: "Ambient occlusion",
        options: &[("0", "Off"), ("2", "Medium"), ("3", "High")],
        preset_values: Some(["0", "0", "2", "3"]),
    },
    SettingSpec {
        key: "setting.mat_vsync",
        label: "VSync",
        options: &[("0", "Off"), ("1", "On")],
        preset_values: None,
    },
];

#[derive(Serialize)]
pub struct Choice {
    value: &'static str,
    label: &'static str,
}

#[derive(Serialize)]
pub struct Setting {
    key: &'static str,
    label: &'static str,
    value: Option<String>,
    options: Vec<Choice>,
}

#[derive(Serialize)]
pub struct Preset {
    id: &'static str,
    name: &'static str,
    description: &'static str,
    values: BTreeMap<&'static str, &'static str>,
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct QualityReport {
    supported: bool,
    reason: Option<String>,
    path: Option<PathBuf>,
    settings: Vec<Setting>,
    presets: Vec<Preset>,
    has_backup: bool,
}

struct Profile {
    path: PathBuf,
    engine: Engine,
    specs: &'static [SettingSpec],
}

fn unreal_config(project: &str) -> Option<PathBuf> {
    let root = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join(project).join("Saved\\Config");
    ["Windows", "WindowsNoEditor", "WindowsClient"]
        .iter()
        .map(|platform| root.join(platform).join("GameUserSettings.ini"))
        .filter_map(|file| Some((fs::metadata(&file).ok()?.modified().ok()?, file)))
        .max_by_key(|(modified, _)| *modified)
        .map(|(_, file)| file)
}

fn find_profile(game: &Game) -> Result<Profile, String> {
    if game.store == Store::Riot {
        return Err(format!("{} keeps its graphics settings in your Riot account", game.name));
    }
    match game.engine {
        Engine::Unreal => {
            let path = unreal_project(&game.install_dir)
                .and_then(|project| unreal_config(&project))
                .ok_or("No settings file yet. Start the game once, then come back")?;
            Ok(Profile { path, engine: Engine::Unreal, specs: UNREAL_SETTINGS })
        }
        Engine::Source2 if game.app_id == "730" => {
            let path = steam::cs2_video_config()
                .ok_or("No settings file yet. Start the game once, then come back")?;
            Ok(Profile { path, engine: Engine::Source2, specs: CS2_SETTINGS })
        }
        _ => Err("Presets work with Unreal Engine games and Counter-Strike 2. This game uses its own settings format".into()),
    }
}

fn split_ini_line(line: &str) -> Option<(&str, &str)> {
    let (key, value) = line.trim().split_once('=')?;
    Some((key.trim(), value.trim()))
}

fn split_vdf_line(line: &str) -> Option<(&str, &str)> {
    let mut parts = line.split('"');
    let key = parts.nth(1)?;
    Some((key, parts.nth(1)?))
}

fn read_value(text: &str, engine: Engine, key: &str) -> Option<String> {
    text.lines()
        .filter_map(|line| match engine {
            Engine::Source2 => split_vdf_line(line),
            _ => split_ini_line(line),
        })
        .find(|(name, _)| name.eq_ignore_ascii_case(key))
        .map(|(_, value)| value.to_string())
}

fn line_ending(text: &str) -> &'static str {
    if text.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    }
}

fn set_ini(text: &str, key: &str, value: &str) -> String {
    let ending = line_ending(text);
    let has_key = read_value(text, Engine::Unreal, key).is_some();
    let header = format!("[{SCALABILITY}]");
    let mut output = String::with_capacity(text.len() + 64);
    let mut written = false;
    for line in text.split_inclusive('\n') {
        let matches = split_ini_line(line).is_some_and(|(name, _)| name.eq_ignore_ascii_case(key));
        if matches {
            output.push_str(&format!("{key}={value}{ending}"));
            written = true;
            continue;
        }
        output.push_str(line);
        if !has_key && !written && line.trim().eq_ignore_ascii_case(&header) {
            if !line.ends_with('\n') {
                output.push_str(ending);
            }
            output.push_str(&format!("{key}={value}{ending}"));
            written = true;
        }
    }
    if !written {
        if !output.is_empty() && !output.ends_with('\n') {
            output.push_str(ending);
        }
        output.push_str(&format!("{ending}{header}{ending}{key}={value}{ending}"));
    }
    output
}

fn set_vdf(text: &str, key: &str, value: &str) -> String {
    text.split_inclusive('\n')
        .map(|line| match split_vdf_line(line) {
            Some((name, old)) if name == key => {
                let start = line.rfind(&format!("\"{old}\"")).unwrap_or(0);
                format!("{}\"{value}\"{}", &line[..start], &line[start + old.len() + 2..])
            }
            _ => line.to_string(),
        })
        .collect()
}

fn backup_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".ember-original");
    PathBuf::from(name)
}

fn read_config(path: &Path) -> Result<(String, crate::text::Encoding), String> {
    fs::read(path).map(|bytes| decode(&bytes)).map_err(|error| explain_io(path, &error))
}

pub fn report(game: &Game) -> Result<QualityReport, String> {
    let profile = match find_profile(game) {
        Ok(profile) => profile,
        Err(reason) => return Ok(QualityReport { reason: Some(reason), ..Default::default() }),
    };
    let (text, _) = read_config(&profile.path)?;
    let settings: Vec<Setting> = profile
        .specs
        .iter()
        .map(|spec| (spec, read_value(&text, profile.engine, spec.key)))
        .filter(|(spec, value)| {
            value.is_some() || (spec.preset_values.is_some() && profile.engine == Engine::Unreal)
        })
        .map(|(spec, value)| Setting {
            key: spec.key,
            label: spec.label,
            value,
            options: spec.options.iter().map(|(value, label)| Choice { value, label }).collect(),
        })
        .collect();
    let presets = PRESETS
        .iter()
        .enumerate()
        .map(|(index, (id, name, description))| Preset {
            id,
            name,
            description,
            values: profile
                .specs
                .iter()
                .filter(|spec| settings.iter().any(|setting| setting.key == spec.key))
                .filter_map(|spec| Some((spec.key, spec.preset_values?[index])))
                .collect(),
        })
        .collect();
    Ok(QualityReport {
        supported: true,
        reason: None,
        has_backup: backup_path(&profile.path).is_file(),
        path: Some(profile.path),
        settings,
        presets,
    })
}

fn apply_to_text(
    text: String,
    engine: Engine,
    specs: &[SettingSpec],
    values: &BTreeMap<String, String>,
) -> Result<String, String> {
    values.iter().try_fold(text, |text, (key, value)| {
        let spec = specs
            .iter()
            .find(|spec| spec.key == key)
            .ok_or_else(|| format!("Unknown setting {key}"))?;
        if !spec.options.iter().any(|(allowed, _)| allowed == value) {
            return Err(format!("{value} is not valid for {}", spec.label));
        }
        Ok(match engine {
            Engine::Source2 => set_vdf(&text, key, value),
            _ => set_ini(&text, key, value),
        })
    })
}

pub fn apply(game: &Game, values: &BTreeMap<String, String>) -> Result<(), String> {
    let profile = find_profile(game)?;
    let (text, encoding) = read_config(&profile.path)?;
    let updated = apply_to_text(text, profile.engine, profile.specs, values)?;
    let backup = backup_path(&profile.path);
    if !backup.exists() {
        fs::copy(&profile.path, &backup).map_err(|error| explain_io(&backup, &error))?;
    }
    write_atomic(&profile.path, &encode(&updated, encoding))
}

pub fn restore(game: &Game) -> Result<(), String> {
    let path = find_profile(game)?.path;
    let backup = backup_path(&path);
    if !backup.is_file() {
        return Err("There is no backup to restore".into());
    }
    fs::rename(&backup, &path).map_err(|error| explain_io(&path, &error))
}

#[cfg(test)]
mod tests {
    use super::*;

    const INI: &str = "[/Script/Game]\r\nFrameRateLimit=60.000000\r\nMenuFrameRateLimit=30\r\n\r\n[ScalabilityGroups]\r\nsg.ShadowQuality=3\r\n\r\n[Other]\r\nA=1\r\n";

    #[test]
    fn replaces_only_the_exact_key() {
        let updated = set_ini(INI, "FrameRateLimit", "120.000000");
        assert!(updated.contains("\r\nFrameRateLimit=120.000000\r\nMenuFrameRateLimit=30\r\n"));
        assert_eq!(updated.len(), INI.len() + 1);
    }

    #[test]
    fn adds_missing_keys_inside_the_section() {
        let updated = set_ini(INI, "sg.TextureQuality", "2");
        assert!(updated.contains("[ScalabilityGroups]\r\nsg.TextureQuality=2\r\nsg.ShadowQuality=3\r\n"));
    }

    #[test]
    fn creates_the_section_when_absent() {
        let updated = set_ini("[A]\nb=1", "sg.TextureQuality", "2");
        assert_eq!(updated, "[A]\nb=1\n\n[ScalabilityGroups]\nsg.TextureQuality=2\n");
    }

    #[test]
    fn edits_vdf_values_in_place() {
        let source = "\t\"setting.msaa_samples\"\t\t\"4\"\n\t\"setting.other\"\t\t\"4\"\n";
        let updated = set_vdf(source, "setting.msaa_samples", "8");
        assert_eq!(updated, "\t\"setting.msaa_samples\"\t\t\"8\"\n\t\"setting.other\"\t\t\"4\"\n");
    }

    #[test]
    fn rejects_values_outside_the_allowed_list() {
        let values = BTreeMap::from([("sg.ShadowQuality".to_string(), "3\n[Evil]".to_string())]);
        assert!(apply_to_text(INI.into(), Engine::Unreal, UNREAL_SETTINGS, &values).is_err());
    }

    #[test]
    fn every_preset_value_is_an_allowed_option() {
        for spec in UNREAL_SETTINGS.iter().chain(CS2_SETTINGS) {
            for value in spec.preset_values.into_iter().flatten() {
                assert!(spec.options.iter().any(|(allowed, _)| *allowed == value), "{}", spec.key);
            }
        }
    }
}
