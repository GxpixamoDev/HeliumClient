// Client-only inventory reads. Nothing here moves a stack or sends an inventory packet.
use mod_api::*;
use std::collections::BTreeMap;

pub(super) fn label(host: &dyn ClientHost, id: &str) -> String {
    let key = id.replace(':', ".");
    host.translate(&format!("item.{key}"))
        .or_else(|| host.translate(&format!("block.{key}")))
        .unwrap_or_else(|| {
            id.split_once(':')
                .map_or(id, |(_, name)| name)
                .replace('_', " ")
        })
}

pub fn counts(
    host: &dyn ClientHost,
    held: bool,
    totems: bool,
    healing: bool,
    labels: &mut Vec<String>,
) {
    let Some(player) = host.local_player() else {
        return;
    };
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    let selected = held
        .then(|| living.hand_item(host, Hand::Main))
        .flatten()
        .map(|s| s.item());
    let Some(items) = player.inventory(host) else {
        return;
    };
    let offhand = living.hand_item(host, Hand::Off);
    let mut held_count = 0u64;
    let mut totem_count = 0u64;
    let (mut potions, mut soups) = (0u64, 0u64);
    for stack in items.iter().chain(offhand.iter()) {
        if selected == Some(stack.item()) {
            held_count += u64::from(stack.count());
        }
        if totems || healing {
            let n = u64::from(stack.count());
            match stack.item().id(host).as_str() {
                "minecraft:totem_of_undying" if totems => totem_count += n,
                "minecraft:mushroom_stew" if healing => soups += n,
                "minecraft:potion" | "minecraft:splash_potion" | "minecraft:lingering_potion"
                    if healing =>
                {
                    if let Some(components) = stack.components()
                        && let Some(contents) =
                            components.as_nbt().get(&"minecraft:potion_contents".into())
                        && is_healing(contents)
                    {
                        potions += n;
                    }
                }
                _ => {}
            }
        }
    }
    if let Some(item) = selected {
        labels.push(format!("{}  ×{held_count}", label(host, &item.id(host))));
    }
    if healing {
        let label = host
            .translate("helium_companion.healing_count")
            .unwrap_or_default();
        labels.push(format!("{label}  {potions} / {soups}"));
    }
    if totems {
        labels.push(format!("Totems  {totem_count}"));
    }
}

fn is_healing(contents: &Tag) -> bool {
    fn healing_id(tag: &Tag, effect: bool) -> bool {
        let Tag::String(s) = tag else { return false };
        let raw = s.to_string_lossy();
        let name = raw.strip_prefix("minecraft:").unwrap_or(&raw);
        if effect {
            name == "instant_health"
        } else {
            matches!(name, "healing" | "strong_healing")
        }
    }
    healing_id(contents.get("potion").unwrap_or(contents), false)
        || matches!(contents.get("custom_effects"), Some(Tag::List(effects)) if effects.iter().any(
            |effect| effect.get("id").is_some_and(|id| healing_id(id, true))))
}

pub fn tooltip(
    host: &dyn ClientHost,
    event: &mut RenderTooltipGatherComponentsEvent<'_>,
    contents: bool,
    details: bool,
) {
    let stack = event.stack;
    if contents
        && let Some(patch) = stack.components()
        && let Some(Tag::List(slots)) = patch.as_nbt().get(&"minecraft:container".into())
    {
        let mut totals = BTreeMap::<String, u64>::new();
        for slot in slots.iter().take(256) {
            let Some(item) = slot.get("item") else {
                continue;
            };
            let Some(Tag::String(id)) = item.get("id") else {
                continue;
            };
            let count = match item.get("count") {
                Some(Tag::Int(v)) => *v,
                Some(Tag::Byte(v)) => i32::from(*v),
                None => 1,
                _ => continue,
            };
            if count > 0 {
                *totals.entry(id.to_string_lossy()).or_default() += count as u64;
            }
        }
        for (id, n) in totals.iter().take(8) {
            event.elements.push(TooltipElement::Text(
                Text::literal(format!("{} ×{n}", label(host, id))),
                0xffd7c9ff,
            ));
        }
        if totals.len() > 8 {
            event.elements.push(TooltipElement::Text(
                Text::literal(format!("+{} other item types", totals.len() - 8)),
                0xffb8b3c8,
            ));
        }
    }
    if details {
        event.elements.push(TooltipElement::Text(
            Text::literal(stack.item().id(host)),
            0xffaaa3bf,
        ));
        if stack.is_damaged() {
            event.elements.push(TooltipElement::Text(
                Text::literal(format!("Durability used: {}", stack.damage())),
                0xffb8b3c8,
            ));
        }
    }
}
