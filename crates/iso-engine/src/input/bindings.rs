use std::collections::BTreeMap;
use std::marker::PhantomData;

use iso_engine_core::actors::ScreenDirections;
use macroquad::prelude::{KeyCode, is_key_pressed};

use super::button::{BINDABLE_KEYS, Button};

/// The version of the text the bindings are saved as.
const SCHEMA_VERSION: u32 = 1;

/// The buttons of an action: the main one and another.
pub type Slots = [Option<Button>; 2];

/// Something a player can ask for, whatever it is pressed with.
pub trait Action: Copy + PartialEq + 'static {
    /// The ones the player can rebind, in the order a settings screen lists them. Each needs an [`id`](Self::id).
    const LISTED: &'static [Self];

    /// The keys they can be given.
    const KEYS: &'static [KeyCode] = &BINDABLE_KEYS;

    /// The name it is saved under; `None` for one the player cannot rebind.
    fn id(self) -> Option<&'static str>;

    /// Its buttons until the player says otherwise.
    fn defaults(self) -> Slots;
}

/// The bindings as they are saved: for each device, the buttons of each action.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Saved {
    schema_version: u32,
    #[serde(default)]
    keyboard: BTreeMap<String, [Option<String>; 2]>,
}

/// Which buttons ask for which action of a game.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bindings<A> {
    /// The buttons of each listed action, in their order.
    slots: Vec<Slots>,
    actions: PhantomData<A>,
}

impl<A: Action> Default for Bindings<A> {
    fn default() -> Self {
        Self::of(A::LISTED.iter().map(|action| action.defaults()).collect())
    }
}

impl<A: Action> Bindings<A> {
    /// The ones with these buttons.
    const fn of(slots: Vec<Slots>) -> Self {
        Self {
            slots,
            actions: PhantomData,
        }
    }

    /// Where `action` is among the ones the player rebinds.
    fn place_of(action: A) -> Option<usize> {
        A::LISTED.iter().position(|listed| *listed == action)
    }

    /// The button of `key`, if an action can be given it.
    pub fn button_of(key: KeyCode) -> Option<Button> {
        A::KEYS.contains(&key).then_some(Button::Key(key))
    }

    /// Whether some listed action has `button`.
    pub fn holds(&self, button: Button) -> bool {
        self.slots.iter().flatten().flatten().any(|b| *b == button)
    }

    /// The buttons nobody listed has, out of `slots`.
    fn free(&self, slots: Slots) -> Slots {
        slots.map(|button| button.filter(|button| !self.holds(*button)))
    }

    /// The buttons of `action`; one the player cannot rebind keeps its own while no listed one takes them.
    pub fn buttons(&self, action: A) -> Slots {
        match Self::place_of(action) {
            Some(place) => self.slots[place],
            None => self.free(action.defaults()),
        }
    }

    /// Whether any button of `action` passes `test`.
    pub fn any(&self, action: A, test: impl Fn(Button) -> bool) -> bool {
        self.buttons(action).into_iter().flatten().any(test)
    }

    /// Whether the player holds what asks for `action`.
    pub fn down(&self, action: A) -> bool {
        self.any(action, Button::is_down)
    }

    /// Whether the player pressed what asks for `action` this frame.
    pub fn pressed(&self, action: A) -> bool {
        self.any(action, Button::is_pressed)
    }

    /// Whether the player pressed Ctrl and `key` this frame; a Ctrl key that some listed action has does not count.
    pub fn shortcut(&self, key: KeyCode) -> bool {
        is_key_pressed(key) && self.control(Button::is_down)
    }

    /// Whether a Ctrl key no listed action has passes `test`.
    fn control(&self, test: impl Fn(Button) -> bool) -> bool {
        self.free([KeyCode::LeftControl, KeyCode::RightControl].map(|key| Some(Button::Key(key))))
            .into_iter()
            .flatten()
            .any(test)
    }

    /// Where the player walks, with the actions for up, down, left and right.
    pub fn directions(&self, [up, down, left, right]: [A; 4]) -> ScreenDirections {
        ScreenDirections {
            up: self.down(up),
            down: self.down(down),
            left: self.down(left),
            right: self.down(right),
        }
    }

    /// Gives `button` to the `slot` of `action`; whoever had it takes the one that leaves.
    pub fn bind(&mut self, action: A, slot: usize, button: Button) {
        let Some(place) = Self::place_of(action) else {
            return;
        };
        let old = self.slots[place][slot];
        for held in self.slots.iter_mut().flatten() {
            if *held == Some(button) {
                *held = old;
            }
        }
        self.slots[place][slot] = Some(button);
    }

    /// Leaves the `slot` of `action` with no button.
    pub fn clear(&mut self, action: A, slot: usize) {
        if let Some(place) = Self::place_of(action) {
            self.slots[place][slot] = None;
        }
    }

    /// The bindings as a text to save.
    pub fn to_json(&self) -> String {
        let keyboard = A::LISTED
            .iter()
            .zip(&self.slots)
            .filter_map(|(action, slots)| {
                let ids = slots.map(|button| button.map(Button::id));
                Some((action.id()?.to_owned(), ids))
            })
            .collect();
        let saved = Saved {
            schema_version: SCHEMA_VERSION,
            keyboard,
        };
        serde_json::to_string(&saved).unwrap_or_default()
    }

    /// The bindings saved as `text`, if it makes sense; what it lacks opens as by default, if nobody took its buttons.
    pub fn from_json(text: &str) -> Option<Self> {
        let saved: Saved = serde_json::from_str(text).ok()?;
        if saved.schema_version != SCHEMA_VERSION {
            return None;
        }
        let mut read = Self::of(vec![[None; 2]; A::LISTED.len()]);
        let mut lacking = Vec::new();
        for (place, action) in A::LISTED.iter().enumerate() {
            let Some(ids) = action.id().and_then(|id| saved.keyboard.get(id)) else {
                lacking.push(place);
                continue;
            };
            for (slot, id) in ids.iter().enumerate() {
                let button = id.as_deref().and_then(|id| Button::from_id(id, A::KEYS));
                read.slots[place][slot] = button.filter(|button| !read.holds(*button));
            }
        }
        for place in lacking {
            read.slots[place] = read.free(A::LISTED[place].defaults());
        }
        Some(read)
    }
}

#[cfg(test)]
#[path = "bindings.test.rs"]
mod tests;
