use once_cell::sync::Lazy;
use std::sync::Mutex;

pub mod aimlock;

#[derive(Default)]
pub struct AimlockConfig {
    pub enabled: bool,
    pub key: i32,
    pub smoothness: f32,
    pub curve_type: i32,
}

pub struct UiConfig {
    pub visible: bool,
}
impl Default for UiConfig {
    fn default() -> Self {
        Self {
            visible: true,
        }
    }
}

pub struct Config {
    pub aimlock: AimlockConfig,
    pub ui: UiConfig,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            aimlock: AimlockConfig::default(),
            ui: UiConfig::default(),
        }
    }
}

#[allow(non_upper_case_globals)]
pub static config: Lazy<Mutex<Config>> = Lazy::new(|| {
    Mutex::new(Config::default())
});