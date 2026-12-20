use crate::models::HealthState;
use tauri::image::Image;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayTone {
    Healthy,
    Updating,
    Warning,
    Stuck,
}

pub fn tone_for_snapshot(health: &HealthState, broken_count: usize) -> TrayTone {
    match health {
        HealthState::ConfirmedStuck { .. } | HealthState::RecoveryFailed { .. } => TrayTone::Stuck,
        HealthState::SuspectStuck { .. } | HealthState::GuardBlocked { .. } => TrayTone::Warning,
        HealthState::Updating { .. } | HealthState::Recovering => TrayTone::Updating,
        HealthState::Healthy => {
            if broken_count > 0 {
                TrayTone::Warning
            } else {
                TrayTone::Healthy
            }
        }
    }
}

/// Generates a crisp 32x32 RGBA badge icon tinted with the current health state.
pub fn build_tray_icon(tone: TrayTone) -> Image<'static> {
    let size: usize = 32;
    let mut rgba = vec![0u8; size * size * 4];
    let (ar, ag, ab) = match tone {
        TrayTone::Healthy => (0u8, 230u8, 145u8),
        TrayTone::Updating => (0u8, 212u8, 255u8),
        TrayTone::Warning => (255u8, 176u8, 32u8),
        TrayTone::Stuck => (255u8, 46u8, 85u8),
    };

    for y in 0..size {
        for x in 0..size {
            let fx = (x as f32 + 0.5) / size as f32 - 0.5;
            let fy = (y as f32 + 0.5) / size as f32 - 0.5;
            let dist = (fx * fx + fy * fy).sqrt();
            let idx = (y * size + x) * 4;

            if dist <= 0.45 {
                // Dark obsidian core with colored ring & center dot
                let (r, g, b, a) = if !(0.14..0.34).contains(&dist) {
                    (ar, ag, ab, 255)
                } else {
                    (14, 16, 24, 245)
                };
                rgba[idx] = r;
                rgba[idx + 1] = g;
                rgba[idx + 2] = b;
                rgba[idx + 3] = a;
            }
        }
    }

    Image::new_owned(rgba, size as u32, size as u32)
}
