//! Appearance discovery for multiplayer servers without Helium's native channel.
//! One bounded worker per connection. Locally saved textures expire from the directory.
use crate::{auth, wardrove};
use std::{
    collections::HashMap,
    hash::{Hash, Hasher},
    io::Read,
    sync::{Arc, mpsc},
    time::{Duration, Instant},
};
type Look = (u64, Arc<Vec<u8>>);
type ResultBatch = Result<(Vec<(u128, Look)>, bool), ()>;
struct Request {
    ids: Vec<u128>,
    result: mpsc::Receiver<ResultBatch>,
}
#[derive(Default)]
pub struct Directory {
    request: Option<Request>,
    after: Option<Instant>,
    publish_after: Option<Instant>,
    cursor: usize,
    pub looks: HashMap<u128, Look>,
}
fn origin() -> Option<String> {
    let value = std::env::var("HELIUM_NETWORK_ORIGIN")
        .unwrap_or_else(|_| "https://network.client.playhelium.click".into());
    let url = url::Url::parse(&value).ok()?;
    if url.username() != ""
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || !(url.scheme() == "https"
            || (url.scheme() == "http"
                && matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"))))
    {
        return None;
    }
    Some(value.trim_end_matches('/').into())
}
pub fn keyed(bytes: Vec<u8>) -> Look {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    bytes.hash(&mut h);
    (h.finish(), Arc::new(bytes))
}
fn read(response: ureq::Response, limit: usize) -> Result<Vec<u8>, ()> {
    let mut output = Vec::new();
    response
        .into_reader()
        .take(limit as u64 + 1)
        .read_to_end(&mut output)
        .map_err(|_| ())?;
    if output.len() > limit {
        return Err(());
    }
    Ok(output)
}
fn transfer(ids: &[u128], session: Option<Arc<auth::AuthSession>>) -> ResultBatch {
    let origin = origin().ok_or(())?;
    let agent = ureq::AgentBuilder::new()
        .redirects(0)
        .timeout(Duration::from_secs(6))
        .build();
    let mut published = false;
    if let Some(account) = session {
        let bytes = wardrove::outfit();
        if wardrove::valid(&bytes) {
            let response = agent
                .post(&format!("{origin}/wardrove/challenge"))
                .call()
                .map_err(|_| ())?;
            let challenge = String::from_utf8(read(response, 38)?).map_err(|_| ())?;
            if !challenge
                .strip_prefix("helook")
                .is_some_and(|s| s.len() == 32 && s.bytes().all(|c| c.is_ascii_hexdigit()))
            {
                return Err(());
            }
            if auth::join_server(&account, &challenge).is_ok() {
                published = agent
                    .put(&format!("{origin}/wardrove/look"))
                    .set("X-Helium-Player", &account.name)
                    .set("X-Helium-Challenge", &challenge)
                    .send_bytes(&bytes)
                    .is_ok();
            }
        }
    }
    let mut looks = Vec::new();
    if !ids.is_empty() {
        let list = ids
            .iter()
            .map(|id| format!("{id:032x}"))
            .collect::<Vec<_>>()
            .join(",");
        let buf = read(
            agent
                .get(&format!("{origin}/wardrove/nearby/{list}"))
                .call()
                .map_err(|_| ())?,
            ids.len() * (19 + wardrove::SKIN + wardrove::CAPE),
        )?;
        let mut rest = &buf[..];
        while !rest.is_empty() {
            let (hdr, tail) = rest.split_at_checked(18).ok_or(())?;
            let id = u128::from_be_bytes(hdr[..16].try_into().unwrap());
            let (data, remaining) = tail
                .split_at_checked(u16::from_be_bytes([hdr[16], hdr[17]]) as usize)
                .ok_or(())?;
            if !ids.contains(&id)
                || looks.iter().any(|(seen, _)| *seen == id)
                || !wardrove::valid(data)
            {
                return Err(());
            }
            looks.push((id, keyed(data.to_vec())));
            rest = remaining;
        }
    }
    Ok((looks, published))
}
impl Directory {
    pub fn tick(
        &mut self,
        nearby: impl Iterator<Item = u128>,
        own: u128,
        session: Option<Arc<auth::AuthSession>>,
    ) {
        let now = Instant::now();
        if let Some(req) = &self.request {
            match req.result.try_recv() {
                Ok(Ok((looks, published))) => {
                    for id in &req.ids {
                        self.looks.remove(id);
                    }
                    self.looks.extend(looks);
                    if published {
                        self.publish_after = Some(now + Duration::from_secs(90));
                    }
                }
                Err(mpsc::TryRecvError::Empty) => return,
                _ => {
                    self.looks.clear();
                    self.after = Some(now + Duration::from_secs(60));
                }
            }
            self.request = None;
        }
        if self.after.is_some_and(|time| time > now) {
            return;
        }
        self.after = Some(now + Duration::from_secs(15));
        let mut ids: Vec<_> = nearby.filter(|id| *id != own).collect();
        ids.sort_unstable();
        ids.dedup();
        self.looks.retain(|id, _| ids.binary_search(id).is_ok());
        if !ids.is_empty() {
            let start = self.cursor % ids.len();
            ids.rotate_left(start);
            self.cursor = start + 16;
            ids.truncate(16);
        }
        let publish = session.filter(|_| {
            self.publish_after.is_none_or(|t| t <= now)
                && (crate::skins::offline_skin().is_some()
                    || crate::skins::offline_cape().is_some())
        });
        if ids.is_empty() && publish.is_none() {
            return;
        }
        let (tx, result) = mpsc::channel();
        let requested = ids.clone();
        if std::thread::Builder::new()
            .name("Helium appearances".into())
            .spawn(move || {
                let _ = tx.send(transfer(&requested, publish));
            })
            .is_ok()
        {
            self.request = Some(Request { ids, result });
        }
    }
}
