//! Options > Mods > Team > Config: what shows, where the cards go, how big markers are.
use crate::kit::hud::{Corner, GAME};
use crate::kit::setting::{Number, Toggle};
use mod_api::{ClientHost, SettingSpec};

pub const PINGS: Toggle = Toggle::on("show_pings");
pub const CARDS: Toggle = Toggle::on("show_cards");
pub const ARROWS: Toggle = Toggle::on("show_arrows");
pub const SOUND: Toggle = Toggle::on("ping_sound");
/// A sound and a red edge arrow when a friend is in trouble.
pub const ALERT: Toggle = Toggle::on("hurt_alert");
const TOGGLES: [Toggle; 5] = [PINGS, CARDS, ARROWS, SOUND, ALERT];
const CORNER: &str = "cards_corner";
const MARKER_SIZE: Number = Number { key: "marker_size", min: 0.5, max: 2.0, step: 0.1, default: 1.0 };

pub fn specs() -> Vec<SettingSpec> {
    let mut specs: Vec<SettingSpec> = TOGGLES.iter().map(|t| t.spec(crate::MOD_ID)).collect();
    specs.push(SettingSpec::choice(
        CORNER,
        "team.config.cards_corner",
        ["game", "other"].map(|c| format!("team.config.cards_corner.{c}")),
        // The game's corner by default (below its effect icons and toasts), in every language:
        // the other top corner is the minimap's (Map).
        0,
    ));
    specs.push(MARKER_SIZE.spec(crate::MOD_ID));
    specs
}

/// Whether a toggle is on (on when the setting can't be read).
pub fn on(host: &dyn ClientHost, key: Toggle) -> bool {
    key.read_client(host)
}

/// Where the cards sit: the game's corner (top right, below its icons and toasts), or the other
/// top corner. Physical corners, the same in every language, so the minimap keeps the other.
pub fn corner(host: &dyn ClientHost) -> Corner {
    match host.setting_choice(CORNER) {
        Some(1) => Corner { right: false, top: true },
        _ => GAME,
    }
}

pub fn marker_size(host: &dyn ClientHost) -> f32 {
    MARKER_SIZE.read_client(host) as f32
}
