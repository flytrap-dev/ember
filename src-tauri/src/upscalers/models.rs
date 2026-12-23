use crate::winsys::{system_function, wide_array};
use serde::Serialize;
use std::ffi::c_void;
use std::path::Path;
use std::sync::OnceLock;

const TEXT: usize = 2048;
const UNION_BYTES: usize = 4096;
const EXECUTABLE_NOT_FOUND: i32 = -166;
const SETTING_NOT_FOUND: i32 = -160;
const NEEDS_PRIVILEGE: i32 = -137;
const NO_NVIDIA_GPU: i32 = -6;
const CURRENT_PROFILE: u32 = 0;
const PROFILE_SUFFIX: &str = " (Ember)";

type Handle = *mut c_void;
type Status = i32;
type Text = [u16; TEXT];

struct Feature {
    file_name: &'static str,
    preset_setting: u32,
    presets: &'static [u32],
}

const FEATURES: &[Feature] = &[
    Feature { file_name: "nvngx_dlss.dll", preset_setting: 0x10E41DF3, presets: &[10, 11, 12, 13] },
    Feature { file_name: "nvngx_dlssd.dll", preset_setting: 0x10E41DF7, presets: &[4, 5, 6] },
];

#[repr(C)]
struct Value {
    number: u32,
    rest: [u8; UNION_BYTES],
}

#[repr(C)]
struct Setting {
    version: u32,
    name: Text,
    id: u32,
    kind: u32,
    location: u32,
    is_current_predefined: u32,
    is_predefined_valid: u32,
    predefined: Value,
    current: Value,
}

#[repr(C)]
struct Application {
    version: u32,
    is_predefined: u32,
    name: Text,
    friendly_name: Text,
    launcher: Text,
    file_in_folder: Text,
    flags: u32,
    command_line: Text,
}

#[repr(C)]
struct Profile {
    version: u32,
    name: Text,
    gpu_support: u32,
    is_predefined: u32,
    app_count: u32,
    setting_count: u32,
}

const SETTING_VERSION: u32 = size_of::<Setting>() as u32 | 1 << 16;
const APPLICATION_VERSION: u32 = size_of::<Application>() as u32 | 4 << 16;
const PROFILE_VERSION: u32 = size_of::<Profile>() as u32 | 1 << 16;

fn zeroed<T>() -> Box<T> {
    unsafe { Box::<T>::new_zeroed().assume_init() }
}

struct Driver {
    create_session: unsafe extern "C" fn(*mut Handle) -> Status,
    destroy_session: unsafe extern "C" fn(Handle) -> Status,
    load: unsafe extern "C" fn(Handle) -> Status,
    save: unsafe extern "C" fn(Handle) -> Status,
    global_profile: unsafe extern "C" fn(Handle, *mut Handle) -> Status,
    find_app: unsafe extern "C" fn(Handle, *const u16, *mut Handle, *mut Application) -> Status,
    create_profile: unsafe extern "C" fn(Handle, *mut Profile, *mut Handle) -> Status,
    delete_profile: unsafe extern "C" fn(Handle, Handle) -> Status,
    profile_info: unsafe extern "C" fn(Handle, Handle, *mut Profile) -> Status,
    create_app: unsafe extern "C" fn(Handle, Handle, *mut Application) -> Status,
    get: unsafe extern "C" fn(Handle, Handle, u32, *mut Setting) -> Status,
    set: unsafe extern "C" fn(Handle, Handle, *mut Setting) -> Status,
    delete: unsafe extern "C" fn(Handle, Handle, u32) -> Status,
}

fn check(status: Status) -> Result<(), String> {
    match status {
        0 => Ok(()),
        NO_NVIDIA_GPU => Err("No NVIDIA graphics card was found".into()),
        NEEDS_PRIVILEGE => Err("NEEDS_ADMIN: The NVIDIA driver refused the change".into()),
        code => Err(format!("The NVIDIA driver returned error {code}")),
    }
}

impl Driver {
    fn connect() -> Result<Self, String> {
        const MISSING: &str = "No NVIDIA driver was found";
        let query = system_function("nvapi64.dll", c"nvapi_QueryInterface").ok_or(MISSING)?;
        unsafe {
            let query: unsafe extern "C" fn(u32) -> *const c_void = std::mem::transmute(query);
            macro_rules! function {
                ($id:literal) => {{
                    let pointer = query($id);
                    if pointer.is_null() {
                        return Err("This NVIDIA driver is too old to choose a model".into());
                    }
                    std::mem::transmute(pointer)
                }};
            }
            let initialize: unsafe extern "C" fn() -> Status = function!(0x0150e828);
            check(initialize())?;
            Ok(Driver {
                create_session: function!(0x0694d52e),
                destroy_session: function!(0xdad9cff8),
                load: function!(0x375dbd6b),
                save: function!(0xfcbc7e14),
                global_profile: function!(0x617bff9f),
                find_app: function!(0xeee566b2),
                create_profile: function!(0xcc176068),
                delete_profile: function!(0x17093206),
                profile_info: function!(0x61cd6fd6),
                create_app: function!(0x4347a9de),
                get: function!(0x73bf8338),
                set: function!(0x577dd202),
                delete: function!(0xe4a26362),
            })
        }
    }

    fn shared() -> Result<&'static Driver, String> {
        static DRIVER: OnceLock<Result<Driver, String>> = OnceLock::new();
        DRIVER.get_or_init(Driver::connect).as_ref().map_err(Clone::clone)
    }
}

struct Session {
    driver: &'static Driver,
    handle: Handle,
}

impl Drop for Session {
    fn drop(&mut self) {
        unsafe { (self.driver.destroy_session)(self.handle) };
    }
}

impl Session {
    fn open() -> Result<Self, String> {
        let driver = Driver::shared()?;
        let mut handle = std::ptr::null_mut();
        check(unsafe { (driver.create_session)(&mut handle) })?;
        let session = Session { driver, handle };
        check(unsafe { (driver.load)(handle) })?;
        Ok(session)
    }

    fn save(&self) -> Result<(), String> {
        check(unsafe { (self.driver.save)(self.handle) })
    }

    fn global_profile(&self) -> Result<Handle, String> {
        let mut profile = std::ptr::null_mut();
        check(unsafe { (self.driver.global_profile)(self.handle, &mut profile) })?;
        Ok(profile)
    }

    fn profile_for(&self, exe: &Path) -> Result<Option<Handle>, String> {
        let path: Text = wide_array(&exe.to_string_lossy().replace('\\', "/"))?;
        let mut application = zeroed::<Application>();
        application.version = APPLICATION_VERSION;
        let mut profile = std::ptr::null_mut();
        let status = unsafe {
            (self.driver.find_app)(self.handle, path.as_ptr(), &mut profile, &mut *application)
        };
        if status == EXECUTABLE_NOT_FOUND {
            return Ok(None);
        }
        check(status)?;
        Ok(Some(profile))
    }

    fn create_profile(&self, exe: &Path, game_name: &str) -> Result<Handle, String> {
        let mut info = zeroed::<Profile>();
        info.version = PROFILE_VERSION;
        info.name = wide_array(&format!("{game_name}{PROFILE_SUFFIX}"))?;
        let mut profile = std::ptr::null_mut();
        check(unsafe { (self.driver.create_profile)(self.handle, &mut *info, &mut profile) })?;
        let mut application = zeroed::<Application>();
        application.version = APPLICATION_VERSION;
        application.name = wide_array(&exe.to_string_lossy().replace('\\', "/").to_lowercase())?;
        application.friendly_name = wide_array(game_name)?;
        check(unsafe { (self.driver.create_app)(self.handle, profile, &mut *application) })?;
        Ok(profile)
    }

    fn delete_if_unused(&self, profile: Handle) -> Result<(), String> {
        let mut info = zeroed::<Profile>();
        info.version = PROFILE_VERSION;
        check(unsafe { (self.driver.profile_info)(self.handle, profile, &mut *info) })?;
        let length = info.name.iter().position(|unit| *unit == 0).unwrap_or(TEXT);
        let made_by_ember = String::from_utf16_lossy(&info.name[..length]).ends_with(PROFILE_SUFFIX);
        if made_by_ember && info.is_predefined == 0 && info.setting_count == 0 {
            check(unsafe { (self.driver.delete_profile)(self.handle, profile) })?;
        }
        Ok(())
    }

    fn read(&self, profile: Handle, id: u32) -> Result<Option<(u32, u32)>, String> {
        let mut setting = zeroed::<Setting>();
        setting.version = SETTING_VERSION;
        let status = unsafe { (self.driver.get)(self.handle, profile, id, &mut *setting) };
        if status == SETTING_NOT_FOUND {
            return Ok(None);
        }
        check(status)?;
        Ok((setting.current.number != 0).then_some((setting.current.number, setting.location)))
    }

    fn write(&self, profile: Handle, id: u32, value: u32) -> Result<(), String> {
        let mut setting = zeroed::<Setting>();
        setting.version = SETTING_VERSION;
        setting.id = id;
        setting.current.number = value;
        check(unsafe { (self.driver.set)(self.handle, profile, &mut *setting) })
    }

    fn clear(&self, profile: Handle, id: u32) -> Result<(), String> {
        match unsafe { (self.driver.delete)(self.handle, profile, id) } {
            SETTING_NOT_FOUND => Ok(()),
            status => check(status),
        }
    }
}

#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ModelChoice {
    pub file_name: &'static str,
    pub preset: Option<u32>,
    pub global_preset: Option<u32>,
}

pub fn read(exe: &Path) -> Result<Vec<ModelChoice>, String> {
    let session = Session::open()?;
    let global = session.global_profile()?;
    let profile = session.profile_for(exe)?;
    FEATURES
        .iter()
        .map(|feature| {
            let own = match profile {
                Some(profile) => session.read(profile, feature.preset_setting)?,
                None => None,
            };
            Ok(ModelChoice {
                file_name: feature.file_name,
                preset: own.filter(|(_, location)| *location == CURRENT_PROFILE).map(|(value, _)| value),
                global_preset: session.read(global, feature.preset_setting)?.map(|(value, _)| value),
            })
        })
        .collect()
}

pub fn choose(exe: &Path, game_name: &str, file_name: &str, preset: Option<u32>) -> Result<(), String> {
    let feature = FEATURES
        .iter()
        .find(|feature| feature.file_name == file_name)
        .ok_or("This file has no models to choose from")?;
    let session = Session::open()?;
    let existing = session.profile_for(exe)?;
    match (preset, existing) {
        (Some(preset), _) if !feature.presets.contains(&preset) => {
            return Err("That model is not available".into());
        }
        (Some(preset), existing) => {
            let profile = match existing {
                Some(profile) => profile,
                None => session.create_profile(exe, game_name)?,
            };
            session.write(profile, feature.preset_setting, preset)?;
        }
        (None, Some(profile)) => {
            session.clear(profile, feature.preset_setting)?;
            session.delete_if_unused(profile)?;
        }
        (None, None) => return Ok(()),
    }
    session.save()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn structures_match_the_nvidia_headers() {
        assert_eq!(SETTING_VERSION, 0x13020);
        assert_eq!(APPLICATION_VERSION, 0x4500C);
        assert_eq!(PROFILE_VERSION, 0x11014);
    }

    fn presets(exe: &Path) -> Vec<Option<u32>> {
        read(exe).unwrap().into_iter().map(|choice| choice.preset).collect()
    }

    #[test]
    #[ignore = "writes a temporary profile to the NVIDIA driver"]
    fn sets_and_clears_a_model() {
        let exe = Path::new("C:\\EmberTest\\ember-model-test-7f3a.exe");
        let name = "Ember model test";
        let has_profile = || Session::open().unwrap().profile_for(exe).unwrap().is_some();
        assert!(!has_profile());
        choose(exe, name, "nvngx_dlss.dll", Some(13)).unwrap();
        choose(exe, name, "nvngx_dlssd.dll", Some(6)).unwrap();
        assert_eq!(presets(exe), [Some(13), Some(6)]);
        assert!(choose(exe, name, "nvngx_dlss.dll", Some(99)).is_err());
        choose(exe, name, "nvngx_dlss.dll", None).unwrap();
        assert_eq!(presets(exe), [None, Some(6)]);
        choose(exe, name, "nvngx_dlssd.dll", None).unwrap();
        assert!(!has_profile());
    }
}
