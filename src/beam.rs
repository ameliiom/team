//! A ping on a place stands as a thin beam of light in its pinger's colour, the beacon beam's
//! look (a bright core in a faint glow), short enough not to clutter, fading in its last
//! 3 seconds. Pings on a mob or an animal follow it with the HUD marker only.
use crate::lock;
use crate::ping::{LIFETIME, MARKERS};
use crate::settings as s;
use mod_api::{ClientHost, RenderLevelStage, RenderLevelStageEvent, WorldDepth, WorldQuad};
#[allow(unused_imports)]
use mod_api::prelude::*;

/// How high the beam stands above the pinged spot.
pub const HEIGHT: f64 = 24.0;
/// Half widths of the core and the glow around it.
const CORE: f64 = 0.08;
const GLOW: f64 = 0.2;
/// Ticks the beam takes to fade at the end of the ping's life.
const FADE: u32 = 60;

/// A square column's four sides around `(x, z)` from `y0` to `y1`, each both ways round so it
/// shows from inside and out.
pub fn column([x, y0, z]: [f64; 3], y1: f64, half: f64, argb: u32) -> Vec<WorldQuad> {
    let c = [(x - half, z - half), (x + half, z - half), (x + half, z + half), (x - half, z + half)];
    (0..4)
        .flat_map(|i| {
            let (a, b) = (c[i], c[(i + 1) % 4]);
            let side = [[a.0, y0, a.1], [b.0, y0, b.1], [b.0, y1, b.1], [a.0, y1, a.1]];
            let back = [side[3], side[2], side[1], side[0]];
            [WorldQuad::new(side, argb, WorldDepth::Tested), WorldQuad::new(back, argb, WorldDepth::Tested)]
        })
        .collect()
}

/// The share of full brightness left for a ping `age` ticks old.
pub fn fade(age: u32) -> f32 {
    let left = LIFETIME.saturating_sub(age);
    (left.min(FADE) as f32) / FADE as f32
}

fn with_alpha(alpha: f32, max: u32, rgb: u32) -> u32 {
    ((max as f32 * alpha) as u32) << 24 | (rgb & 0xFF_FFFF)
}

pub fn draw(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    if !matches!(event.stage, RenderLevelStage::AfterTranslucentBlocks) || !s::on(host, s::PINGS) {
        return;
    }
    let Some(camera) = host.camera() else { return };
    let now = crate::now();
    let mut quads = Vec::new();
    for shown in lock(&MARKERS).iter() {
        let m = &shown.marker;
        if m.entity.is_some() || m.dimension != camera.dimension {
            continue;
        }
        let a = fade(now.saturating_sub(shown.since));
        let rgb = crate::hud::colour(&m.owner);
        let base = [m.x, m.y, m.z];
        quads.extend(column(base, m.y + HEIGHT, CORE, with_alpha(a, 0xC0, rgb)));
        quads.extend(column(base, m.y + HEIGHT, GLOW, with_alpha(a, 0x30, rgb)));
    }
    if !quads.is_empty()
        && let Err(e) = event.draw.quads(&quads)
    {
        eprintln!("[team] drawing ping beams: {e:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_column_has_eight_faces_from_its_base_to_its_top() {
        let faces = column([0.5, 64.0, 0.5], 64.0 + HEIGHT, CORE, 0xC0FF_0000);
        assert_eq!(faces.len(), 8);
    }

    #[test]
    fn a_beam_fades_only_at_the_end() {
        assert_eq!(fade(0), 1.0);
        assert_eq!(fade(LIFETIME - FADE), 1.0);
        assert!(fade(LIFETIME - FADE / 2) < 1.0);
        assert_eq!(fade(LIFETIME), 0.0);
    }
}
