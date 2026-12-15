//! The window's root: what is behind the launcher (the sunset scene or a theme's painted sky,
//! Hypr Neon's rain, the dimming away from Home) and the launcher over it, as two sibling views.
//! A view's frame dirties the views it sits in, so a drifting sky inside the launcher drew the
//! whole launcher again on every sky frame. As siblings, a sky frame draws the sky and this thin
//! root; the launcher is drawn from its last frame (GPUI Fast retains views).
use crate::{rain, scene, sky, Launcher};
use gpui::{div, prelude::*, Context, Entity, Hsla, IntoElement, Render, Window};

/// What is behind the launcher, as its last frame asked for.
#[derive(Clone, Copy, PartialEq)]
pub struct Back {
    /// Behind everything, where the sky leaves gaps.
    pub side: Hsla,
    /// The sunset scene (the glass look's own) rather than a theme's sky.
    pub sunset: bool,
    pub rains: bool,
    /// The sunset dimmed behind the work, away from Home.
    pub dim: bool,
    pub blur: f32,
    pub tint: Option<u32>,
}

pub struct Backdrop {
    back: Option<Back>,
    frost: Option<(usize, usize, u32, u32, Option<u32>)>,
    sky: Entity<sky::SkyView>,
    rain: Entity<rain::Rain>,
}

impl Backdrop {
    pub fn new(sky: Entity<sky::SkyView>, rain: Entity<rain::Rain>) -> Self {
        Self {
            back: None,
            frost: None,
            sky,
            rain,
        }
    }

    /// Called from the launcher's frame: draws again only when something changed.
    pub fn set(&mut self, back: Back, cx: &mut Context<Self>) {
        if self.back != Some(back) {
            self.back = Some(back);
            cx.notify();
        }
    }
}

pub(crate) fn observatory() -> impl IntoElement {
    static IMAGE: std::sync::LazyLock<std::sync::Arc<gpui::Image>> =
        std::sync::LazyLock::new(|| {
            std::sync::Arc::new(gpui::Image::from_bytes(
                gpui::ImageFormat::Jpeg,
                include_bytes!("../../helium/brand/observatory.jpg").to_vec(),
            ))
        });
    gpui::img(IMAGE.clone())
        .size_full()
        .object_fit(gpui::ObjectFit::Cover)
}

impl Render for Backdrop {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let mut back = div().absolute().top_0().left_0().size_full();
        let Some(b) = self.back else {
            return back;
        };
        back = back.bg(b.side);
        back = if b.sunset {
            let viewport = window.viewport_size();
            let (width, height) = (
                f32::from(viewport.width).max(1.),
                f32::from(viewport.height).max(1.),
            );
            let unit = (width.max(height) / 180.).max(4.);
            let (cols, rows) = (
                (width / unit).ceil() as usize,
                (height / unit).ceil() as usize,
            );
            let key = (cols, rows, unit.to_bits(), b.blur.to_bits(), b.tint);
            if self.frost != Some(key) {
                static SAMPLE: std::sync::LazyLock<image::RgbImage> =
                    std::sync::LazyLock::new(|| {
                        image::load_from_memory(include_bytes!(
                            "../../helium/brand/observatory.jpg"
                        ))
                        .expect("bundled artwork")
                        .thumbnail(256, 256)
                        .to_rgb8()
                    });
                let (sw, sh) = (SAMPLE.width() as f32, SAMPLE.height() as f32);
                let scale = (width / sw).max(height / sh);
                let mut rgb = Vec::with_capacity(rows * cols);
                for y in 0..rows {
                    for x in 0..cols {
                        let u = ((x as f32 + 0.5) * unit - width / 2.) / scale + sw / 2.;
                        let v = ((y as f32 + 0.5) * unit - height / 2.) / scale + sh / 2.;
                        rgb.push(
                            SAMPLE
                                .get_pixel(u.clamp(0., sw - 1.) as u32, v.clamp(0., sh - 1.) as u32)
                                .0
                                .map(|c| f64::from(c) / 255.),
                        );
                    }
                }
                crate::glass::put_backdrop(
                    scene::Backdrop::from_texels(
                        &rgb,
                        cols,
                        rows,
                        f64::from(unit),
                        f64::from(b.blur),
                        true,
                    ),
                    b.tint,
                );
                self.frost = Some(key);
            }
            back.child(observatory())
        } else {
            self.frost = None;
            back.child(self.sky.clone())
        };
        back.when(b.rains, |d| d.child(self.rain.clone()))
            .when(b.dim, |d| {
                d.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .bg(gpui::black().opacity(0.38)),
                )
            })
    }
}

pub struct Shell {
    backdrop: Entity<Backdrop>,
    launcher: Entity<Launcher>,
}

impl Shell {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let launcher = cx.new(|cx| Launcher::new(window, cx));
        let backdrop = launcher.read(cx).backdrop.clone();
        Self { backdrop, launcher }
    }
}

impl Render for Shell {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .relative()
            .size_full()
            .child(self.backdrop.clone())
            .child(self.launcher.clone())
    }
}
