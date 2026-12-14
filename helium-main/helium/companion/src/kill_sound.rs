//! Identify the killer from the server's translatable death announcement, before localization.
use mod_api::text::TextContent;
use mod_api::*;

fn identity(text: &Text) -> Option<u128> {
    if let Some(TextHover::Entity { kind, id, .. }) = &text.style.hover {
        return (kind == "minecraft:player" || kind == "player")
            .then_some((u128::from(id[0]) << 64) | u128::from(id[1]));
    }
    text.children.iter().find_map(identity)
}

fn credited_to(message: &Text, player: u128) -> bool {
    let TextContent::Translatable { key, arguments, .. } = &message.content else {
        return false;
    };
    if !(key.starts_with("death.attack.")
        || key.starts_with("death.fell.assist")
        || key.starts_with("death.fell.finish"))
    {
        return false;
    }
    let [victim, attacker, ..] = arguments.as_slice() else {
        return false;
    };
    identity(victim).is_some_and(|id| id != player) && identity(attacker) == Some(player)
}

#[derive(Default)]
pub struct CombatStats {
    pub kills: u32,
    pub deaths: u32,
    pub streak: u32,
}

impl CombatStats {
    pub fn record(&mut self, event: &Text, local: u128) -> bool {
        if credited_to(event, local) {
            self.kills = self.kills.saturating_add(1);
            self.streak = self.streak.saturating_add(1);
            return true;
        }
        if let TextContent::Translatable { key, arguments, .. } = &event.content
            && (key.starts_with("death.attack.") || key.starts_with("death.fell."))
            && arguments.first().and_then(identity) == Some(local)
        {
            self.deaths = self.deaths.saturating_add(1);
            self.streak = 0;
        }
        false
    }
}

pub fn play(host: &dyn ClientHost) {
    let sound = match host.setting_choice("kill_sound_tone").unwrap_or(0) {
        1 => "minecraft:block.note_block.bell",
        2 => "minecraft:entity.experience_orb.pickup",
        _ => "minecraft:entity.arrow.hit_player",
    };
    let volume = host
        .setting_f64("kill_sound_volume")
        .unwrap_or(0.7)
        .clamp(0., 1.) as f32;
    let _ = host.play_local_sound(&SoundPlay::ui(sound).with_volume(volume), 0);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn player(id: u64) -> Text {
        let mut name = Text::literal("Name");
        name.style.hover = Some(TextHover::Entity {
            kind: "minecraft:player".into(),
            id: [0, id],
            name: None,
        });
        name
    }
    #[test]
    fn requires_distinct_player_victim_and_local_attacker_in_a_death_translation() {
        let death = Text::translate(
            "death.attack.arrow.item",
            vec![player(2), player(1), Text::literal("Bow")],
        );
        assert!(credited_to(&death, 1));
        assert!(!credited_to(&death, 2));
        assert!(!credited_to(
            &Text::translate("chat.type.text", vec![player(2), player(1)]),
            1
        ));
        assert!(!credited_to(
            &Text::translate("death.attack.player", vec![player(1), player(1)]),
            1
        ));
    }
}
