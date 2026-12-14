//! Connect WorldEdit selection events to the native world overlay.
use super::Game;
use horizon_client::world_geometry::WorldGeometry;
use horizon_client_render::worldedit_cui::CHANNEL;

impl Game<'_> {
    pub(in crate::game) fn draw_worldedit_selection(&mut self, draw: &mut WorldGeometry) {
        let enabled = self.settings.extras.worldedit_cui;
        let Some(remote) = self.remote.as_mut().filter(|r| r.external_server) else {
            return;
        };
        if remote.cui_announced != enabled {
            use horizon_protocol::packets::{configuration::CustomPayload, play::Serverbound};
            let send = |channel: &str, data: &[u8]| {
                remote
                    .session
                    .send(Serverbound::CustomPayload(CustomPayload {
                        channel: channel.into(),
                        data: data.to_vec(),
                    }))
            };
            if enabled {
                send("minecraft:register", CHANNEL.as_bytes());
                send(CHANNEL, b"v|4");
            } else {
                send("minecraft:unregister", CHANNEL.as_bytes());
                remote.cui = Default::default();
            }
            remote.cui_announced = enabled;
        }
        if enabled {
            let _ = draw.lines(remote.cui.lines());
        }
    }
}
