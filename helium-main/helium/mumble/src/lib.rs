//! Mumble Link positional audio for desktop players who enable it in Multiplayer settings.
#![forbid(unsafe_code)]
use horizon_platform::{
    hooks::{self, Activity, AudioScene, Hooks, Play},
    pages::{Act, Page, Place, Row},
    settings::Store,
};
use std::sync::atomic::{AtomicBool, Ordering};

pub struct Mumble;
pub static MUMBLE: Mumble = Mumble;
static ENABLED: AtomicBool = AtomicBool::new(false);
const KEY: &str = "mumbleLink";
const DESKTOP: bool = cfg!(any(target_os = "linux", target_os = "macos", windows));

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
mod desktop {
    use super::AudioScene;
    use mumble_link::{Position, SharedLink};
    use sha2::{Digest, Sha256};
    use std::cell::RefCell;
    use std::time::{Duration, Instant};

    struct Link {
        shared: SharedLink,
        server: String,
        dimension: String,
        sent: Option<Instant>,
    }
    thread_local! {static LINK: RefCell<Option<Link>> = const {RefCell::new(None)};}

    fn pose([x, y, z]: [f64; 3], yaw: f32, pitch: f32) -> Position {
        let (sy, cy) = yaw.to_radians().sin_cos();
        let (sp, cp) = pitch.to_radians().sin_cos();
        Position {
            position: [-x as f32, y as f32, z as f32],
            front: [sy * cp, -sp, cy * cp],
            top: [sy * sp, cp, cy * sp],
        }
    }
    pub fn update(scene: Option<&AudioScene<'_>>) {
        LINK.with_borrow_mut(|slot| {
            let Some(scene) = scene else {
                *slot = None;
                return;
            };
            let link = slot.get_or_insert_with(|| Link {
                shared: SharedLink::new("Helium Client", "Minecraft positional voice"),
                server: String::new(),
                dimension: String::new(),
                sent: None,
            });
            let now = Instant::now();
            if link.server != scene.server || link.dimension != scene.dimension {
                scene.server.clone_into(&mut link.server);
                scene.dimension.clone_into(&mut link.dimension);
                // Peers in the same server and dimension share a context without exposing its address.
                let mut hash = Sha256::new();
                hash.update(scene.server.to_ascii_lowercase());
                hash.update([0]);
                hash.update(scene.dimension);
                link.shared.set_context(&hash.finalize());
            } else if link
                .sent
                .is_some_and(|last| now.duration_since(last) < Duration::from_millis(20))
            {
                return;
            }
            link.shared.update(
                pose(scene.avatar, scene.aim[0], scene.aim[1]),
                pose(scene.camera, scene.look[0], scene.look[1]),
            );
            link.sent = Some(now);
        });
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn looks_right_when_minecraft_yaw_turns_positive() {
            let p = pose([1., 2., 3.], 90., 0.);
            assert_eq!(p.position, [-1., 2., 3.]);
            assert!(p.front[0] > 0.999 && p.front[2].abs() < 0.001);
            assert_eq!(p.top[1], 1.);
            let down = pose([0.; 3], 0., 90.);
            assert!(down.front[1] < -0.999 && down.top[2] > 0.999);
        }
    }
}
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
mod desktop {
    pub fn update(_: Option<&super::AudioScene<'_>>) {}
}

fn set(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
    if !on {
        desktop::update(None);
    }
}

impl Hooks for Mumble {
    fn positional_audio(&self, scene: Option<&AudioScene<'_>>) {
        if ENABLED.load(Ordering::Relaxed) {
            desktop::update(scene);
        }
    }
    fn activity(&self, activity: Activity) {
        if !matches!(
            activity,
            Activity::World {
                play: Play::Multiplayer,
                ..
            }
        ) {
            desktop::update(None);
        }
    }
    fn shutdown(&self) {
        desktop::update(None);
    }
}
impl Store for Mumble {
    fn file(&self) -> &'static str {
        "horizon-extras.txt"
    }
    fn owns(&self, key: &str) -> bool {
        key == KEY
    }
    fn load(&self, _: &str, value: &str) {
        if hooks::seat() == 0
            && let Ok(on) = value.parse::<bool>()
        {
            set(on);
        }
    }
    fn save(&self, line: &mut dyn FnMut(&str, &str)) {
        if hooks::seat() == 0 {
            line(
                KEY,
                if ENABLED.load(Ordering::Relaxed) {
                    "true"
                } else {
                    "false"
                },
            );
        }
    }
    fn is_default(&self) -> bool {
        !ENABLED.load(Ordering::Relaxed) || hooks::seat() != 0
    }
}
impl Page for Mumble {
    fn id(&self) -> &'static str {
        "helium.mumble"
    }
    fn title(&self) -> &'static str {
        "horizon.extras.header.multiplayer"
    }
    fn place(&self) -> Place {
        Place::Extras
    }
    fn rows(&self, rows: &mut Vec<Row>) {
        if DESKTOP && hooks::seat() == 0 {
            rows.push(Row::Toggle {
                label: "helium.extras.mumble",
                on: ENABLED.load(Ordering::Relaxed),
            });
        }
    }
    fn act(&self, row: usize, act: Act) {
        if row == 0 && hooks::seat() == 0 && matches!(act, Act::Press | Act::PressBack) {
            set(!ENABLED.load(Ordering::Relaxed));
        }
    }
}
