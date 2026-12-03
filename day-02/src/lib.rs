//! Day 2: Nice, Naughty, and It's Complicated
//!
//! Pip has a name and a town from each letter. Now each child needs a
//! proper record, with Bramble's verdict and a gift to go with it.
//!
//! Before anything else, add your first crates:
//!
//! ```text
//! cargo add serde --features derive
//! cargo add serde_json
//! ```
//!
//! Then replace each `todo!()` with your own code, and run:
//!
//! ```text
//! cargo test -p day-02
//! ```
use serde::{Serialize};

#[derive(Serialize, Debug, Clone, PartialEq)]
pub enum Behaviour {
    Nice,
    Naughty,
    Complicated { reason: String },
}

/// What goes in the sack. Every child gets something!
#[derive(Debug, Clone, PartialEq)]
pub enum Gift {
    Teddy,
    Socks,
    Book,
}

/// One child on the list.
///
/// Young human eligible for a gift based on behavior
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Child {
    pub name: String,
    pub town: String,
    pub behaviour: Behaviour,
}

impl Behaviour {
    /// Describe a behaviour in words, for the new list
    pub fn describe(&self) -> String {
        match self {
            Behaviour::Nice => "nice".to_string(),
            Behaviour::Naughty => "naughty".to_string(),
            Behaviour::Complicated { reason } => format!("complicated: {reason}"),
        }
    }
}

impl Child {
    /// Make a new `Child`.
    ///
    /// `name` and `town` come in as `&str`, but the struct stores `String`s.
    pub fn new(name: &str, town: &str, behaviour: Behaviour) -> Child {
        Child {
            name: name.to_string(),
            town: town.to_string(),
            behaviour: behaviour,
        }
    }

    /// The record from Day 1: `"name: {name}, town: {town}"`.
    pub fn record(&self) -> String {
        let name = &self.name;
        let town = &self.town;
        format!("name: {name}, town: {town}")
    }

    /// Juniper's gift rules:
    ///
    /// - `Nice` gets `Gift::Teddy`
    /// - `Naughty` gets `Gift::Socks`
    /// - `Complicated` (for any reason) gets `Gift::Book`
    ///
    /// Use a `match` on `self.behaviour`.
    pub fn gift(&self) -> Gift {
        match self.behaviour {
            Behaviour::Nice => Gift::Teddy,
            Behaviour::Naughty => Gift::Socks,
            Behaviour::Complicated { reason: _ } => Gift::Book,
        }
    }

    /// Save this child as JSON for the new system, using `serde_json`.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap()
    }
}
