//! Day 5: The Missing Chimney
//!
//! Find where each child lives, check the chimney, and plan every delivery.
//!
//! Before you start, add the csv crate (see the Day 5 README):
//!
//! ```text
//! cargo add -p day-05 csv
//! ```
//!
//! Then replace each `todo!()` with your own code, and run:
//!
//! ```text
//! cargo test -p day-05
//! ```
//!
//! The data lives in two files in the `data/` folder. Open them and have a look!

use serde::{Deserialize, Serialize};

/// The kinds of gift the Workshop makes. The same as Day 4.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum GiftKind {
    Teddy,
    Socks,
    Book,
}

/// One gift: what kind it is, how heavy it is, and now how wide it is too.
#[derive(Debug, Clone, PartialEq)]
pub struct Gift {
    pub kind: GiftKind,
    pub weight_kg: u32,
    pub width_cm: u32,
}

impl Gift {
    /// Make a gift. (Already written for you.)
    pub fn new(kind: GiftKind, weight_kg: u32, width_cm: u32) -> Gift {
        Gift {
            kind,
            weight_kg,
            width_cm,
        }
    }
}

/// How a child has behaved this year. The same as Day 2.
#[derive(Debug, Clone, PartialEq)]
pub enum Behaviour {
    Nice,
    Naughty,
    Complicated { reason: String },
}

/// One child on the list. The same as Day 2.
#[derive(Debug, Clone, PartialEq)]
pub struct Child {
    pub name: String,
    pub town: String,
    pub behaviour: Behaviour,
}

/// One wrapped present, and the child it's for. The same as Day 3.
#[derive(Debug, Clone, PartialEq)]
pub struct Present {
    pub child: Child,
    pub gift: Gift,
}

impl Present {
    /// Wrap a gift for a child. (Already written for you.)
    pub fn new(child: Child, gift: Gift) -> Present {
        Present { child, gift }
    }

    /// How heavy this present is, in kilograms. (Already written for you:
    /// it's the one you wrote on Day 4.)
    pub fn weight(&self) -> u32 {
        self.gift.weight_kg
    }

    /// How wide this present is, in centimetres: the width of its gift.
    pub fn width(&self) -> u32 {
        self.gift.width_cm
    }
}

/// One row of `data/santa_reference_book_of_addresses.csv`.
///
/// TODO: the csv crate needs to be able to fill this in from a row of the
/// file. What does it need?
#[derive(Deserialize, Debug, Clone, PartialEq)]
pub struct AddressEntry {
    pub name: String,
    pub town: String,
    pub address: String,
}

/// One row of `data/chimney_record.csv`.
///
/// Some homes have no chimney, so their width is left empty in the file.
/// That's why `chimney_width_cm` is an `Option<u32>`: an empty field
/// becomes `None`.
///
/// TODO: the same as `AddressEntry`.
#[derive(Deserialize, Debug, Clone, PartialEq)]
pub struct ChimneyEntry {
    pub address: String,
    pub chimney_width_cm: Option<u32>,
}

/// How a present gets into a home.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum Route {
    Chimney,
    FrontDoor,
}

/// One planned delivery: which gift goes to which child, at which address,
/// and how it gets in.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Delivery {
    pub child: String,
    pub gift: GiftKind,
    pub address: String,
    pub route: Route,
}

/// Read the reference book of addresses from the text of a CSV file.
///
/// The first line of the file is a header (`name,town,address`), and
/// every line after that is one `AddressEntry`.
///
/// Look at the csv crate's docs to find out how. Use `.expect("...")` if
/// something gives you back a `Result`. We'll handle errors properly on Day 6.
pub fn load_addresses(data: &str) -> Vec<AddressEntry> {
    let mut addresses: Vec<AddressEntry> = Vec::new();
    let mut address_reader = csv::Reader::from_reader(data.as_bytes());

    for result in address_reader.deserialize() {
        let record: AddressEntry = result.expect("Error parsing");
        addresses.push(record);
    }
    addresses
}

/// Read the chimney record from the text of a CSV file.
///
/// The header is `address,chimney_width_cm`, and every line after that is
/// one `ChimneyEntry`.
pub fn load_chimneys(data: &str) -> Vec<ChimneyEntry> {
    let mut chimnies: Vec<ChimneyEntry> = Vec::new();
    let mut chimney_reader = csv::Reader::from_reader(data.as_bytes());

    for result in chimney_reader.deserialize() {
        let record: ChimneyEntry = result.expect("Error parsing");
        chimnies.push(record);
    }
    chimnies
}

/// Find a child's address in the reference book.
///
/// The name **and** the town must both match: there's more than one Sam!
/// If there's no match, return `None`.
pub fn find_address(book: &[AddressEntry], name: &str, town: &str) -> Option<String> {
    let mut address_match = None;
    for address_candidate in book {
        if (address_candidate.name == name.to_string())
            && (address_candidate.town == town.to_string())
        {
            address_match = Some(address_candidate.address.clone())
        }
    }

    address_match
}

/// How wide is the chimney at this address?
///
/// There are two ways to get `None`:
///
/// - the address isn't in the chimney record at all, or
/// - it is, but its `chimney_width_cm` is `None` because it has no chimney.
pub fn chimney_width(records: &[ChimneyEntry], address: &str) -> Option<u32> {
    let mut chimney_match = None;
    for chimney_candidate in records {
        if chimney_candidate.address == address.to_string() {
            chimney_match = chimney_candidate.chimney_width_cm
        }
    }

    chimney_match
}

/// Can this present go down the chimney?
///
/// - If there's a chimney, and the present is no wider than it: `Route::Chimney`.
/// - Otherwise (no chimney, or the present is too wide): `Route::FrontDoor`.
pub fn route(present: &Present, chimney_width: Option<u32>) -> Route {
    match chimney_width {
        Some(chimney_width_amount) => {
            if present.gift.width_cm > chimney_width_amount {
                Route::FrontDoor
            } else {
                Route::Chimney
            }
        }
        _ => Route::FrontDoor,
    }
}

/// Plan the delivery of one present. If the child has no address, Santa
/// can't deliver it, so return `None`.
pub fn plan_delivery(
    present: &Present,
    book: &[AddressEntry],
    records: &[ChimneyEntry],
) -> Option<Delivery> {
    let mut planned_delivery = None;
    let present_address = find_address(book, &present.child.name, &present.child.town);
    if present_address.is_some() {
        let address_chimney = chimney_width(records, &present_address.clone()?);
        let delivery_route = route(present, address_chimney);
        planned_delivery = Some(Delivery {
            gift: present.gift.kind.clone(),
            child: present.child.name.clone(),
            address: present_address?,
            route: delivery_route,
        })
    }

    planned_delivery
}

/// Plan every delivery, and save the plan as JSON.
///
/// Presents that can't be delivered (no address) are left out.
pub fn delivery_plan_json(
    presents: &[Present],
    book: &[AddressEntry],
    records: &[ChimneyEntry],
) -> String {
    let mut full_delivery_plan: Vec<Delivery> = Vec::new();

    for present in presents {
        let delivery_plan = plan_delivery(present, book, records);
        match delivery_plan {
            Some(planned_delivery) => full_delivery_plan.push(planned_delivery),
            _ => continue,
        }
    }

    serde_json::to_string(&full_delivery_plan).expect("json parsing failed")
}
