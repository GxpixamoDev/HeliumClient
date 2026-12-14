//! Optional readouts based on the sidebar that a Hypixel server has already sent.
use super::{Game, hud_layout::GuiDraw, hud_overlays};

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    BedWars,
    SkyBlock,
    Other,
}

fn mode(address: &str, title: &str) -> Option<Mode> {
    let host = address
        .split(':')
        .next()?
        .trim_end_matches('.')
        .to_ascii_lowercase();
    if host != "hypixel.net" && !host.ends_with(".hypixel.net") {
        return None;
    }
    let title = title.trim().to_ascii_lowercase();
    Some(
        if title.starts_with("bed wars") || title.starts_with("bedwars") {
            Mode::BedWars
        } else if title.starts_with("skyblock") {
            Mode::SkyBlock
        } else {
            Mode::Other
        },
    )
}

impl Game<'_> {
    fn hypixel_sidebar(&self) -> Option<(Mode, &super::sb::Objective)> {
        self.remote.as_ref().filter(|r| r.external_server)?;
        let obj = self.sidebar_objective()?;
        Some((
            mode(
                self.server_address()?,
                &obj.display_text().resolve_legacy().plain(),
            )?,
            obj,
        ))
    }

    pub(in crate::game) fn hypixel_stats(&self, labels: &mut Vec<String>) {
        let Some((_mode, objective)) = self.hypixel_sidebar() else {
            return;
        };
        let board = &self.score.board;
        for entry in hud_overlays::visible_sidebar_entries(board, objective) {
            let name = board.players_team(&entry.owner).map_or_else(
                || entry.owner_name(),
                |t| t.formatted_name(entry.owner_name()),
            );
            let line = name.resolve_legacy().plain();
            if let Some((key, value)) = line.split_once(':') {
                let key = key.trim();
                if [
                    "kills",
                    "final kills",
                    "beds broken",
                    "coins",
                    "purse",
                    "bits",
                    "copper",
                    "motes",
                    "wins",
                    "winstreak",
                    "assists",
                    "souls",
                    "level",
                    "gems",
                ]
                .iter()
                .any(|s| key.eq_ignore_ascii_case(s))
                    && !value.trim().is_empty()
                {
                    labels.push(format!("{key}  {}", value.trim()));
                }
            }
        }
    }

    pub(in crate::game) fn hypixel_vitals(&self, draws: &mut Vec<GuiDraw>) {
        let p = &self.settings.extras;
        if !p.bedwars_vitals && !p.skyblock_vitals {
            return;
        }
        let Some((mode, _)) = self.hypixel_sidebar() else {
            return;
        };
        draws.retain(|draw| {
            let GuiDraw::Sprite { sprite, .. } = draw else {
                return true;
            };
            match mode {
                Mode::BedWars if p.bedwars_vitals => {
                    !(sprite.starts_with("hud/food_") || sprite.starts_with("hud/armor_"))
                }
                Mode::SkyBlock if p.skyblock_vitals => !sprite.starts_with("hud/heart/"),
                _ => true,
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn helium_hypixel_recognizes_the_actual_server_and_active_scoreboard() {
        assert!(mode("mc.hypixel.net:25565", " BED WARS ").is_some_and(|m| m == Mode::BedWars));
        assert!(mode("hypixel.net.", "SKYBLOCK CO-OP").is_some_and(|m| m == Mode::SkyBlock));
        assert!(mode("fakehypixel.net", "BED WARS").is_none());
        assert!(mode("mc.hypixel.net", "LOBBY").is_some_and(|m| m == Mode::Other));
    }
}
