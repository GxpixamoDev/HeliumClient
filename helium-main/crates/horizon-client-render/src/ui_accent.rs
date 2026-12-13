//! The in-game interface accent, stored per profile in the extras settings.
use std::cell::Cell;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UiAccent {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Indigo,
    #[default]
    Violet,
}

impl UiAccent {
    pub(crate) const ALL: [Self; 7] = [
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Blue,
        Self::Indigo,
        Self::Violet,
    ];

    pub(crate) fn id(self) -> &'static str {
        match self {
            Self::Red => "red",
            Self::Orange => "orange",
            Self::Yellow => "yellow",
            Self::Green => "green",
            Self::Blue => "blue",
            Self::Indigo => "indigo",
            Self::Violet => "violet",
        }
    }
    pub(crate) fn parse(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|preset| preset.id() == id)
    }
    pub(crate) fn at(position: f32) -> Self {
        Self::ALL[(position.clamp(0., 1.) * 6.).round() as usize]
    }
    pub(crate) fn position(self) -> f32 {
        self as usize as f32 / 6.
    }
    pub fn rgb(self) -> u32 {
        match self {
            Self::Red => 0xff757b,
            Self::Orange => 0xffa052,
            Self::Yellow => 0xffda58,
            Self::Green => 0x65df93,
            Self::Blue => 0x60b4ff,
            Self::Indigo => 0x9296ff,
            Self::Violet => 0xc393ff,
        }
    }
    pub fn activate(self) {
        ACTIVE.set(self);
    }
}
thread_local! {
    static ACTIVE: Cell<UiAccent> = const { Cell::new(UiAccent::Violet) };
}
pub fn current() -> UiAccent {
    ACTIVE.get()
}
