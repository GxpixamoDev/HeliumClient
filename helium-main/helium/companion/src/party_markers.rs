//! Explicit location pings for the current private Helium Party.
use mod_api::{ClientHost, CrosshairTarget, WorldDepth, WorldDrawContext, WorldLine, WorldText};
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct Ping {
    scope: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    position: Option<[i32; 3]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    label: Option<String>,
    clear: bool,
}

#[derive(Deserialize)]
pub struct SharedMarker {
    pub scope: String,
    position: [i32; 3],
    label: String,
    author: String,
}

fn world_id(address: &str, dimension: &str) -> Option<String> {
    let address = address.trim().to_ascii_lowercase();
    let address = address
        .strip_suffix(":25565")
        .unwrap_or(&address)
        .trim_end_matches('.');
    if address.is_empty()
        || address.starts_with("friend:")
        || address.contains(['<', '>', '…'])
        || dimension.is_empty()
    {
        return None;
    }
    // Both clients compare the same stable identifier without putting their server address in the ping.
    let hash = address
        .bytes()
        .chain([0])
        .chain(dimension.bytes())
        .fold(0xcbf29ce484222325u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
        });
    Some(format!("{hash:016x}"))
}

pub fn scope(host: &dyn ClientHost) -> Option<String> {
    let server = host.client_session().client_server()?;
    if server.save_folder.is_some() {
        return None;
    }
    world_id(&server.address?, host.dimension())
}

fn label_ok(s: &str) -> bool {
    !s.is_empty() && s.chars().count() <= 24 && !s.chars().any(|ch| ch.is_control() || ch == '§')
}

impl Ping {
    pub fn new(host: &dyn ClientHost, label: Option<&str>) -> Result<Self, &'static str> {
        let scope = scope(host).ok_or("helium_companion.ping_server")?;
        let Some(label) = label else {
            return Ok(Self {
                scope,
                position: None,
                label: None,
                clear: true,
            });
        };
        let label = label.trim();
        if !label_ok(label) {
            return Err("helium_companion.ping_label");
        }
        let position = match host.crosshair_target() {
            Some(CrosshairTarget::Block { pos, .. }) => [pos.x, pos.y, pos.z],
            Some(CrosshairTarget::Entity { entity, .. }) => entity
                .block_position(host)
                .ok_or("helium_companion.marker_error")?,
            _ => host
                .local_player()
                .and_then(|player| player.entity().block_position(host))
                .ok_or("helium_companion.marker_error")?,
        };
        Ok(Self {
            scope,
            position: Some(position),
            label: Some(label.to_owned()),
            clear: false,
        })
    }
}

impl SharedMarker {
    pub fn draw(&self, draw: &mut dyn WorldDrawContext) {
        if !label_ok(&self.author) || !label_ok(&self.label) {
            return;
        }
        let [x, y, z] = self.position.map(f64::from);
        let base = [x + 0.5, y + 1., z + 0.5];
        let top = [base[0], base[1] + 3., base[2]];
        let color = 0xff63dacf;
        let _ = draw.lines(&[WorldLine::new(base, top, color, 2., WorldDepth::Tested)]);
        let label = format!("{} · {}", self.author, self.label);
        let _ =
            draw.text(&WorldText::new(top, label, color, WorldDepth::Tested).scale_with_distance());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normalizes_default_port_and_scopes_pings_to_one_server_and_dimension() {
        let id = |address, dimension| world_id(address, dimension).unwrap();
        assert_eq!(
            id("EXAMPLE.COM.:25565", "minecraft:overworld"),
            id("example.com", "minecraft:overworld")
        );
        assert_ne!(
            id("example.com:25566", "minecraft:overworld"),
            id("example.com", "minecraft:overworld")
        );
        assert_ne!(
            id("example.com", "minecraft:the_end"),
            id("example.com", "minecraft:overworld")
        );
        assert_eq!(world_id("friend:private", "minecraft:overworld"), None);
    }
}
