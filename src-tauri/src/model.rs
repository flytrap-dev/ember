use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Store {
    Steam,
    Epic,
    Gog,
    Ubisoft,
    Ea,
    Xbox,
    Riot,
    Battlenet,
    Rockstar,
    Manual,
}

impl Store {
    pub fn slug(self) -> &'static str {
        match self {
            Store::Steam => "steam",
            Store::Epic => "epic",
            Store::Gog => "gog",
            Store::Ubisoft => "ubisoft",
            Store::Ea => "ea",
            Store::Xbox => "xbox",
            Store::Riot => "riot",
            Store::Battlenet => "battlenet",
            Store::Rockstar => "rockstar",
            Store::Manual => "manual",
        }
    }
}

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum Engine {
    Unreal,
    Source2,
    Unity,
    #[default]
    Other,
}

#[derive(Clone, Debug)]
pub enum LaunchTarget {
    Command { program: PathBuf, before_args: String },
    Uri(String),
    Direct { default_args: String },
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    pub id: String,
    pub store: Store,
    pub app_id: String,
    pub name: String,
    pub install_dir: PathBuf,
    pub exe: Option<PathBuf>,
    pub size_bytes: Option<u64>,
    pub last_played: Option<u64>,
    pub playtime_minutes: Option<u64>,
    pub needs_update: bool,
    pub anti_cheat: Option<String>,
    pub engine: Engine,
    pub store_accepts_args: bool,
    #[serde(skip)]
    pub launch: LaunchTarget,
    #[serde(skip)]
    pub icon: Option<PathBuf>,
    #[serde(skip)]
    pub renderer: Option<PathBuf>,
}

impl Game {
    pub fn new(
        store: Store,
        app_id: impl Into<String>,
        name: impl Into<String>,
        install_dir: impl Into<PathBuf>,
        launch: LaunchTarget,
    ) -> Self {
        let app_id = app_id.into();
        Game {
            id: format!("{}:{}", store.slug(), app_id),
            store,
            app_id,
            name: name.into(),
            install_dir: install_dir.into(),
            exe: None,
            size_bytes: None,
            last_played: None,
            playtime_minutes: None,
            needs_update: false,
            anti_cheat: None,
            engine: Engine::Other,
            store_accepts_args: !matches!(launch, LaunchTarget::Uri(_)),
            launch,
            icon: None,
            renderer: None,
        }
    }
}
