//! Front view of the selected player's layered Minecraft skin on Home.
use super::*;
use gpui::RenderImage;
use sha1::{Digest, Sha1};
use std::{
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

#[derive(Default)]
pub(crate) struct Doll {
    checked: Option<(Instant, String, u32)>,
    source: Option<(PathBuf, bool)>,
    image: Option<Arc<RenderImage>>,
}
fn starter() -> Vec<[u8; 4]> {
    let mut pixels = vec![[0; 4]; 16 * 32];
    for y in 0..32 {
        for x in 0..16 {
            if (y < 8 || y >= 20) && !(4..12).contains(&x) {
                continue;
            }
            let c = match (x, y) {
                (_, 0..=2) => [42, 48, 66],
                (5 | 10, 4) => [32, 82, 98],
                (_, 3..=7) => [186, 135, 108],
                (6 | 9, 10..=15) | (7..=8, 12) => [122, 238, 228],
                (_, 8..=19) => [36, 88, 112],
                (_, 20..=28) => [42, 51, 72],
                _ => [91, 111, 130],
            };
            pixels[y * 16 + x] = [c[0], c[1], c[2], 255];
        }
    }
    pixels
}

fn project(path: &std::path::Path, slim: bool) -> Option<Vec<[u8; 4]>> {
    let image = image::ImageReader::open(path)
        .ok()?
        .with_guessed_format()
        .ok()?;
    let (w, h) = image.into_dimensions().ok()?;
    if w != 64 || ![32, 64].contains(&h) {
        return None;
    }
    let skin = image::open(path).ok()?.to_rgba8();
    Some(front(&skin, slim))
}

pub(super) fn front(skin: &image::RgbaImage, slim: bool) -> Vec<[u8; 4]> {
    let h = skin.height();
    let arms = if slim && h == 64 { 3 } else { 4 };
    let mut doll = image::RgbaImage::new(16, 32);
    let mut face = |u, v, w, h, x, y, mirror| {
        let mut part = image::imageops::crop_imm(skin, u, v, w, h).to_image();
        if mirror {
            image::imageops::flip_horizontal_in_place(&mut part);
        }
        image::imageops::overlay(&mut doll, &part, x, y);
    };
    face(8, 8, 8, 8, 4, 0, false);
    face(20, 20, 8, 12, 4, 8, false);
    face(44, 20, arms, 12, 4 - i64::from(arms), 8, false);
    face(4, 20, 4, 12, 4, 20, false);
    if h == 32 {
        face(44, 20, arms, 12, 12, 8, true);
        face(4, 20, 4, 12, 8, 20, true);
    } else {
        face(36, 52, arms, 12, 12, 8, false);
        face(20, 52, 4, 12, 8, 20, false);
        face(20, 36, 8, 12, 4, 8, false);
        face(44, 36, arms, 12, 4 - i64::from(arms), 8, false);
        face(52, 52, arms, 12, 12, 8, false);
        face(4, 36, 4, 12, 4, 20, false);
        face(4, 52, 4, 12, 8, 20, false);
    }
    if h == 64 || (32..64).any(|x| (0..32).any(|y| skin.get_pixel(x, y)[3] < 128)) {
        face(40, 8, 8, 8, 4, 0, false);
    }
    doll.pixels().map(|p| p.0).collect()
}
impl Launcher {
    pub(crate) fn player_doll(&mut self) -> Div {
        let account = self.accounts.playing();
        let id = account.map_or("local", |a| a.uuid.as_str()).to_owned();
        let scale = self.scale;
        let due = self.doll.checked.as_ref().is_none_or(|(t, key, s)| {
            key != &id || *s != scale.to_bits() || t.elapsed() > Duration::from_secs(2)
        });
        if due {
            let cache = backend::data_dir().join("profile-heads");
            let stored = account.and_then(|a| a.skin.clone()).or_else(|| {
                let url = std::fs::read_to_string(cache.join(format!("{id}.skin-url"))).ok()?;
                Some((url.trim().to_owned(), "classic".to_owned()))
            });
            let path = account::helium_skin::look_path(&id, "skin")
                .map(|(p, m)| (p, m == "slim"))
                .or_else(|| {
                    stored
                        .map(|(url, m)| {
                            (
                                cache.join(format!("{:x}.png", Sha1::digest(url.as_bytes()))),
                                m == "slim",
                            )
                        })
                        .filter(|(p, _)| p.is_file())
                })
                .or_else(|| {
                    horizon_launcher::heads::default_skin_file(&self.game_resources(), &id)
                        .filter(|(p, _)| p.is_file())
                });
            let resized = self
                .doll
                .checked
                .as_ref()
                .is_none_or(|(_, _, s)| *s != scale.to_bits());
            if resized || self.doll.image.is_none() || path != self.doll.source {
                let pixels = path
                    .as_ref()
                    .and_then(|(p, slim)| project(p, *slim))
                    .unwrap_or_else(starter);
                self.doll.image = Some(art::bake(&pixels, 16, 32, 4., scale));
                self.doll.source = path;
            }
            self.doll.checked = Some((Instant::now(), id, scale.to_bits()));
        }
        div().flex_none().w(px(64.)).h(px(128.)).children(
            self.doll
                .image
                .clone()
                .map(|image| gpui::img(image).size_full()),
        )
    }
}
