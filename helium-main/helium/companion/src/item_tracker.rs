//! Snapshot totals across carried stacks so sorting the hotbar or equipping armor is silent.
use crate::items;
use mod_api::*;
use std::collections::{BTreeMap, VecDeque};

#[derive(Default)]
pub struct ItemTracker {
    previous: Option<BTreeMap<String, i64>>,
    changes: VecDeque<(u64, String, i64)>,
}

impl ItemTracker {
    pub fn sample(&mut self, host: &dyn ClientHost, now: u64, labels: &mut Vec<String>) {
        let Some(player) = host.local_player() else {
            *self = Self::default();
            return;
        };
        let Some(inventory) = player.inventory(host) else {
            return;
        };
        let Some(living) = host.living(player.entity()) else {
            return;
        };
        let equipment = [
            EquipmentSlot::Head,
            EquipmentSlot::Chest,
            EquipmentSlot::Legs,
            EquipmentSlot::Feet,
            EquipmentSlot::OffHand,
        ];
        let mut totals = BTreeMap::new();
        for stack in inventory.into_iter().chain(
            equipment
                .into_iter()
                .filter_map(|s| living.equipment(host, s)),
        ) {
            *totals.entry(stack.item().id(host)).or_default() += i64::from(stack.count());
        }
        let lifetime = (1000.
            * host
                .setting_f64("item_tracker_duration")
                .unwrap_or(5.)
                .clamp(0.1, 30.)) as u64;
        self.record(totals, now, lifetime);
        for (_, id, count) in &self.changes {
            labels.push(format!("{count:+}  {}", items::label(host, id)));
        }
    }

    fn record(&mut self, current: BTreeMap<String, i64>, now: u64, lifetime: u64) {
        self.changes
            .retain(|(at, _, _)| now.saturating_sub(*at) < lifetime);
        if let Some(previous) = &self.previous {
            let removed = previous.keys().filter(|id| !current.contains_key(*id));
            for id in current.keys().chain(removed) {
                let delta = current.get(id).unwrap_or(&0) - previous.get(id).unwrap_or(&0);
                if delta != 0 {
                    if self.changes.len() == 5 {
                        self.changes.pop_front();
                    }
                    self.changes.push_back((now, id.clone(), delta));
                }
            }
        }
        self.previous = Some(current);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn baseline_and_identical_totals_are_silent_then_report_gains_losses_and_expiry() {
        let mut tracker = ItemTracker::default();
        let first = BTreeMap::from([("stone".into(), 3)]);
        tracker.record(first.clone(), 0, 5000);
        tracker.record(first, 100, 5000);
        assert!(tracker.changes.is_empty());
        let next = BTreeMap::from([("torch".into(), 4)]);
        tracker.record(next.clone(), 200, 5000);
        assert_eq!(
            tracker
                .changes
                .iter()
                .map(|(_, _, n)| *n)
                .collect::<Vec<_>>(),
            [4, -3]
        );
        tracker.record(next, 5200, 5000);
        assert!(tracker.changes.is_empty());
    }
}
