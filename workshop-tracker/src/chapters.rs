pub struct Chapter {
    pub title: &'static str,
    pub topic: &'static str,
}

pub const CHAPTERS: [Chapter; 12] = [
    Chapter {
        title: "Dear Santa",
        topic: "Strings: &str and String",
    },
    Chapter {
        title: "Nice, Naughty, and It's Complicated",
        topic: "Structs, enums, and serde",
    },
    Chapter {
        title: "Who Has the Sleigh Key?",
        topic: "Ownership and borrowing",
    },
    Chapter {
        title: "The Great Sort",
        topic: "Vec and iterators",
    },
    Chapter {
        title: "The Missing Chimney",
        topic: "Option and reading files",
    },
    Chapter {
        title: "The Manifest",
        topic: "Result and the ? operator",
    },
    Chapter {
        title: "Bramble Wants a Proper Complaint",
        topic: "Custom errors with thiserror",
    },
    Chapter {
        title: "Counting Chimneys",
        topic: "HashMap and BTreeMap",
    },
    Chapter {
        title: "Everything Must Be Wrapped",
        topic: "Traits and trait objects",
    },
    Chapter {
        title: "The Angle Brackets",
        topic: "Generics and lifetimes",
    },
    Chapter {
        title: "All Elves on Deck",
        topic: "Threads, Arc<Mutex<T>>, and async",
    },
    Chapter {
        title: "Christmas Eve",
        topic: "An axum server and a clap CLI",
    },
];

pub fn chapter_folder(index: usize) -> String {
    format!("day-{:02}", index + 1)
}
