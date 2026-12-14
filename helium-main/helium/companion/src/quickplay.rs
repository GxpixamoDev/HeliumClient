//! One selection sends exactly one documented Hypixel queue command.
use mod_api::client::widgets::{Button, Outcome, WidgetId, Widgets};
use mod_api::{ClientHost, DrawContext, Text};

const QUEUES: &[(&str, &str)] = &[
    ("bedwars_solo", "bedwars_eight_one"),
    ("bedwars_doubles", "bedwars_eight_two"),
    ("bedwars_threes", "bedwars_four_three"),
    ("bedwars_fours", "bedwars_four_four"),
    ("buildbattle_solo", "build_battle_solo_normal"),
    ("buildbattle_teams", "build_battle_teams_normal"),
];

pub struct Quickplay {
    pub widgets: Widgets,
    buttons: Vec<WidgetId>,
    area: [f32; 4],
}

impl Quickplay {
    pub fn new(width: f32, height: f32) -> Self {
        let w = (width - 12.).clamp(100., 320.);
        let x = (width - w) / 2.;
        let y = (height / 2. - 54.).max(2.);
        let mut widgets = Widgets::new();
        let buttons = QUEUES
            .iter()
            .enumerate()
            .map(|(i, (key, _))| {
                let bx = x + 4. + (i % 2) as f32 * (w / 2.);
                widgets.add_button(Button::new(
                    [bx, y + 23. + (i / 2) as f32 * 22., w / 2. - 8., 20.],
                    Text::translate(format!("helium_companion.{key}"), vec![]),
                ))
            })
            .collect();
        Self {
            widgets,
            buttons,
            area: [x, y, w, 92.],
        }
    }
    pub fn selected(&self, outcome: Outcome) -> Option<&'static str> {
        self.buttons
            .iter()
            .position(|&id| outcome == Outcome::Pressed(id))
            .map(|i| QUEUES[i].1)
    }
    pub fn draw(&mut self, host: &dyn ClientHost, draw: &mut dyn DrawContext, mouse: [f32; 2]) {
        draw.fill(self.area, 0xf01a1723);
        let title = host
            .translate("helium_companion.quickplay")
            .unwrap_or_default();
        draw.text(
            &title,
            [self.area[0] + 6., self.area[1] + 8.],
            0xffe0d4ff,
            true,
        );
        let _ = self.widgets.draw(draw, host, mouse);
    }
}

pub fn on_hypixel(host: &dyn ClientHost) -> bool {
    host.client_session()
        .client_server()
        .and_then(|s| s.address)
        .is_some_and(|addr| hypixel_address(&addr))
}

fn hypixel_address(address: &str) -> bool {
    let name = address
        .split(':')
        .next()
        .unwrap_or("")
        .trim_end_matches('.')
        .to_ascii_lowercase();
    name == "hypixel.net" || name.ends_with(".hypixel.net")
}

pub fn join(host: &mut dyn ClientHost, queue: &str) -> Result<(), &'static str> {
    if !on_hypixel(host) {
        return Err("helium_companion.only_hypixel");
    }
    if !QUEUES.iter().any(|(_, q)| *q == queue) {
        return Err("helium_companion.quick_failed");
    }
    host.send_chat(&format!("/play {queue}"))
        .map_err(|_| "helium_companion.quick_failed")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checks_the_hostname_boundary() {
        assert!(hypixel_address("MC.HYPIXEL.NET.:25565"));
        assert!(hypixel_address("hypixel.net"));
        assert!(!hypixel_address("hypixel.net.example.org"));
        assert!(!hypixel_address("fakehypixel.net"));
    }
}
