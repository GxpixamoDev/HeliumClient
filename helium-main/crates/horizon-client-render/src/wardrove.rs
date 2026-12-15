//! Helium appearance messages. Pixel buffers have fixed dimensions and carry no URLs.
pub const CHANNEL: &str = "helium:wardrove_v1";
pub const SKIN: usize = 64 * 64 * 4;
pub const CAPE: usize = 64 * 32 * 4;
pub fn valid(bytes: &[u8]) -> bool {
    let Some(&flags) = bytes.first() else {
        return false;
    };
    flags > 0
        && flags < 8
        && (flags & 4 == 0 || flags & 1 != 0)
        && bytes.len()
            == 1 + if flags & 1 != 0 { SKIN } else { 0 } + if flags & 2 != 0 { CAPE } else { 0 }
}
pub fn outfit() -> Vec<u8> {
    let skin = crate::skins::offline_skin();
    let cape = crate::skins::offline_cape();
    let mut data = vec![
        u8::from(skin.is_some())
            | (u8::from(cape.is_some()) << 1)
            | (u8::from(skin.is_some_and(|(_, slim)| *slim)) << 2),
    ];
    if let Some((rgba, _)) = skin {
        data.extend_from_slice(rgba);
    }
    if let Some(rgba) = cape {
        data.extend_from_slice(&rgba[..CAPE]);
    }
    data
}
#[cfg(test)]
mod tests {
    #[test]
    fn helium_wardrove_lengths_and_slim_flag() {
        for flags in 0..=8 {
            let mut data = vec![flags];
            if flags & 1 != 0 {
                data.resize(1 + super::SKIN, 0);
            }
            if flags & 2 != 0 {
                data.resize(data.len() + super::CAPE, 0);
            }
            assert_eq!(super::valid(&data), matches!(flags, 1 | 2 | 3 | 5 | 7));
            data.push(0);
            assert!(!super::valid(&data));
        }
    }
}
