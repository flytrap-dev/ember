use crate::config::{read_json, write_json};
use crate::http;
use crate::inspect::normalize;
use crate::model::{Game, Store};
use crate::stores::steam;
use crate::winsys;
use base64::Engine as _;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use walkdir::WalkDir;

const DETAILS_MAX_AGE: Duration = Duration::from_secs(14 * 24 * 3600);
const SCREENSHOT_COUNT: usize = 4;
const IMAGE_TYPES: [&str; 4] = ["jpg", "jpeg", "png", "webp"];

#[derive(Serialize, Default, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Art {
    cover: Option<PathBuf>,
    hero: Option<PathBuf>,
    logo: Option<PathBuf>,
    header: Option<PathBuf>,
    icon: Option<PathBuf>,
    description: Option<String>,
    developer: Option<String>,
    genres: Vec<String>,
    screenshots: Vec<PathBuf>,
}

#[derive(Serialize, Deserialize, Default)]
struct Details {
    steam_id: Option<String>,
    description: Option<String>,
    developer: Option<String>,
    genres: Vec<String>,
    screenshot_urls: Vec<String>,
}

#[derive(Deserialize)]
struct EpicItem {
    #[serde(default)]
    id: String,
    #[serde(default)]
    title: String,
    #[serde(default, rename = "keyImages")]
    images: Vec<EpicImage>,
}

#[derive(Deserialize)]
struct EpicImage {
    #[serde(rename = "type")]
    kind: String,
    url: String,
}

pub fn folder_for(root: &Path, game_id: &str) -> PathBuf {
    let safe: String = game_id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' })
        .collect();
    root.join(safe)
}

fn existing_image(folder: &Path, stem: &str) -> Option<PathBuf> {
    IMAGE_TYPES
        .iter()
        .map(|extension| folder.join(format!("{stem}.{extension}")))
        .find(|file| file.is_file())
}

fn image_extension(bytes: &[u8]) -> Option<&'static str> {
    match bytes {
        [0xff, 0xd8, 0xff, ..] => Some("jpg"),
        [0x89, b'P', b'N', b'G', ..] => Some("png"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("webp"),
        _ => None,
    }
}

fn download_image(url: &str, folder: &Path, stem: &str) -> Option<PathBuf> {
    if let Some(cached) = existing_image(folder, stem) {
        return Some(cached);
    }
    let bytes = http::get_bytes(url).ok()?;
    let file = folder.join(format!("{stem}.{}", image_extension(&bytes)?));
    fs::write(&file, bytes).ok()?;
    Some(file)
}

fn steam_cached(app_id: &str, names: &[&str]) -> Option<PathBuf> {
    let folder = steam::root()?.join("appcache\\librarycache").join(app_id);
    let files: Vec<_> = WalkDir::new(folder).max_depth(2).into_iter().flatten().collect();
    names.iter().find_map(|name| {
        files
            .iter()
            .filter(|entry| entry.file_name().eq_ignore_ascii_case(name))
            .max_by_key(|entry| entry.metadata().ok().and_then(|data| data.modified().ok()))
            .map(|entry| entry.path().to_path_buf())
    })
}

fn steam_remote(app_id: &str, file: &str, folder: &Path, stem: &str) -> Option<PathBuf> {
    let url = format!("https://cdn.cloudflare.steamstatic.com/steam/apps/{app_id}/{file}");
    download_image(&url, folder, stem)
}

fn fill_from_steam(art: &mut Art, app_id: &str, folder: &Path) {
    let find = |cached: &[&str], remote: &str, stem: &str| {
        steam_cached(app_id, cached).or_else(|| steam_remote(app_id, remote, folder, stem))
    };
    if art.cover.is_none() {
        art.cover = find(&["library_600x900.jpg", "library_capsule.jpg"], "library_600x900_2x.jpg", "cover");
    }
    if art.hero.is_none() {
        art.hero = find(&["library_hero.jpg"], "library_hero.jpg", "hero");
        art.logo = find(&["logo.png"], "logo.png", "logo");
    }
    if art.header.is_none() {
        art.header = find(&["header.jpg", "library_header.jpg"], "header.jpg", "header");
    }
}

fn epic_item(game: &Game) -> Option<EpicItem> {
    let file = crate::stores::epic_data_dir().join("Catalog\\catcache.bin");
    let encoded = fs::read(file).ok()?;
    let decoded = base64::engine::general_purpose::STANDARD.decode(encoded.trim_ascii()).ok()?;
    let items: Vec<EpicItem> = serde_json::from_slice(&decoded).ok()?;
    let wanted = normalize(&game.name);
    items
        .into_iter()
        .find(|item| item.id == game.app_id || (!wanted.is_empty() && normalize(&item.title) == wanted))
}

fn fill_from_epic(art: &mut Art, game: &Game, folder: &Path) {
    let Some(item) = epic_item(game) else {
        return;
    };
    let download = |kind: &str, stem: &str| {
        let image = item.images.iter().find(|image| image.kind == kind)?;
        download_image(&image.url, folder, stem)
    };
    art.cover = art.cover.take().or_else(|| download("DieselGameBoxTall", "cover"));
    art.hero = art.hero.take().or_else(|| download("DieselGameBox", "hero"));
    art.logo = art.logo.take().or_else(|| download("DieselGameBoxLogo", "logo"));
}

fn find_steam_id(name: &str) -> Result<Option<String>, String> {
    let url = format!(
        "https://store.steampowered.com/api/storesearch/?term={}&l=english&cc=US",
        http::encode_component(name)
    );
    let found: serde_json::Value = http::get_json(&url)?;
    let wanted = normalize(name);
    Ok(found["items"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|item| item["name"].as_str().is_some_and(|title| normalize(title) == wanted))
        .and_then(|item| item["id"].as_u64())
        .map(|id| id.to_string()))
}

fn plain_text(html: &str) -> String {
    [("&quot;", "\""), ("&#39;", "'"), ("&lt;", "<"), ("&gt;", ">"), ("&reg;", ""), ("&trade;", ""), ("&amp;", "&")]
        .iter()
        .fold(html.to_string(), |text, (entity, plain)| text.replace(entity, plain))
}

fn fetch_details(game: &Game) -> Result<Details, String> {
    let steam_id = match game.store {
        Store::Steam => Some(game.app_id.clone()),
        _ => find_steam_id(&game.name)?,
    };
    let Some(steam_id) = steam_id else {
        return Ok(Details::default());
    };
    let url = format!("https://store.steampowered.com/api/appdetails?appids={steam_id}&l=english");
    let response: serde_json::Value = http::get_json(&url)?;
    let data = &response[&steam_id]["data"];
    let strings = |list: &serde_json::Value, field: &str| -> Vec<String> {
        list.as_array()
            .into_iter()
            .flatten()
            .filter_map(|item| item[field].as_str().map(str::to_string))
            .collect()
    };
    Ok(Details {
        description: data["short_description"].as_str().filter(|text| !text.is_empty()).map(plain_text),
        developer: data["developers"][0].as_str().map(str::to_string),
        genres: strings(&data["genres"], "description"),
        screenshot_urls: strings(&data["screenshots"], "path_full")
            .into_iter()
            .take(SCREENSHOT_COUNT)
            .collect(),
        steam_id: Some(steam_id),
    })
}

fn is_fresh(file: &Path) -> bool {
    fs::metadata(file)
        .and_then(|data| data.modified())
        .ok()
        .and_then(|modified| SystemTime::now().duration_since(modified).ok())
        .is_some_and(|age| age < DETAILS_MAX_AGE)
}

fn load_details(game: &Game, folder: &Path) -> Details {
    let file = folder.join("details.json");
    if is_fresh(&file) {
        if let Some(details) = read_json(&file) {
            return details;
        }
    }
    match fetch_details(game) {
        Ok(details) => {
            let _ = write_json(&file, &details);
            details
        }
        Err(_) => read_json(&file).unwrap_or_default(),
    }
}

fn load_icon(game: &Game, folder: &Path) -> Option<PathBuf> {
    let file = folder.join("icon.png");
    if file.is_file() {
        return Some(file);
    }
    let source = game.icon.as_ref().or(game.exe.as_ref())?;
    winsys::extract_icon(source, &file)?;
    Some(file)
}

pub fn resolve(game: &Game, root: &Path) -> Result<Art, String> {
    let folder = folder_for(root, &game.id);
    fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
    let details = load_details(game, &folder);
    let mut art = Art {
        cover: existing_image(&folder, "custom-cover"),
        hero: existing_image(&folder, "custom-hero"),
        icon: load_icon(game, &folder),
        ..Default::default()
    };
    if game.store != Store::Steam {
        fill_from_epic(&mut art, game, &folder);
    }
    if let Some(steam_id) = &details.steam_id {
        fill_from_steam(&mut art, steam_id, &folder);
    }
    art.screenshots = std::thread::scope(|scope| {
        let workers: Vec<_> = details
            .screenshot_urls
            .iter()
            .enumerate()
            .map(|(index, url)| {
                let folder = &folder;
                scope.spawn(move || download_image(url, folder, &format!("shot-{index}")))
            })
            .collect();
        workers.into_iter().filter_map(|worker| worker.join().ok().flatten()).collect()
    });
    art.description = details.description;
    art.developer = details.developer;
    art.genres = details.genres;
    Ok(art)
}

fn custom_stem(kind: &str) -> Result<&'static str, String> {
    match kind {
        "cover" => Ok("custom-cover"),
        "hero" => Ok("custom-hero"),
        _ => Err("Unknown image slot".into()),
    }
}

pub fn clear_custom(root: &Path, game_id: &str, kind: &str) -> Result<(), String> {
    let stem = custom_stem(kind)?;
    let folder = folder_for(root, game_id);
    while let Some(old) = existing_image(&folder, stem) {
        fs::remove_file(old).map_err(|error| error.to_string())?;
    }
    Ok(())
}

pub fn set_custom(root: &Path, game_id: &str, kind: &str, source: &Path) -> Result<(), String> {
    let stem = custom_stem(kind)?;
    let bytes = fs::read(source).map_err(|error| error.to_string())?;
    let extension = image_extension(&bytes).ok_or("Choose a JPG, PNG or WebP image")?;
    clear_custom(root, game_id, kind)?;
    let folder = folder_for(root, game_id);
    fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
    fs::write(folder.join(format!("{stem}.{extension}")), bytes).map_err(|error| error.to_string())
}
