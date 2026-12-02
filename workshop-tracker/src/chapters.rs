use std::ops::RangeInclusive;

pub struct Chapter {
    pub title: &'static str,
    pub topic: &'static str,
    pub caption: &'static str,
    pub art: &'static [&'static str],
    pub story: &'static str,
}

pub const CHAPTERS: [Chapter; 12] = [
    Chapter {
        title: "Dear Santa",
        topic: "Strings: &str and String",
        caption: "Cocoa and letters",
        art: &[
            r"    (  )",
            r"  .-------.    .--------.",
            r"  | cocoa |)   |\      /|",
            r"  '-------'    |  \__/  |",
            r"      ~~~      '--------'",
        ],
        story: "Cocoa ruins the Big Book. Juniper puts Pip to work tidying Santa's letters.",
    },
    Chapter {
        title: "Nice, Naughty, and It's Complicated",
        topic: "Structs, enums, and serde",
        caption: "The third column",
        art: &[
            r".--------------------.",
            r"| NICE | NAUGHTY     |",
            r"|------+-------------|",
            r"|  IT'S COMPLICATED  |",
            r"'--------------------'",
        ],
        story: "Juniper shows Pip the third column of Bramble's List. It's Complicated.",
    },
    Chapter {
        title: "Who Has the Sleigh Key?",
        topic: "Ownership and borrowing",
        caption: "The borrowed key",
        art: &[
            r"  .----.",
            r" / .--. \",
            r" | |  | |",
            r" \ '--' /======._",
            r"  '----'       |_|",
        ],
        story: "Bramble lent out the sleigh key in 1987. Juniper teaches Pip about borrowing.",
    },
    Chapter {
        title: "The Great Sort",
        topic: "Vec and iterators",
        caption: "Clementine's 100 kg limit",
        art: &[
            r"     +---+   +-----+",
            r"     | + |   |  +  |",
            r"   __+---+===+-----+_",
            r"  /      100 kg      \_",
            r"  '-------------------'",
            r"    \________________)",
        ],
        story: "Clementine can take 100 kilos. Pip tries loading the heaviest presents first.",
    },
    Chapter {
        title: "The Missing Chimney",
        topic: "Option and reading files",
        caption: "Chimney or doorstep?",
        art: &[
            r"     ___[]_",
            r"    /____/ \",
            r"   /____/___\",
            r"   | []  _  |",
            r"   |____|_|_|  <---",
        ],
        story: "Pip finds gaps in the chimney records. If a chimney won't do, use the front door.",
    },
    Chapter {
        title: "The Manifest",
        topic: "Result and the ? operator",
        caption: "Three missing names",
        art: &[
            r".----------------.",
            r"|    MANIFEST    |",
            r"| ? Maya         |",
            r"| ? Theo         |",
            r"| ? Lucy         |",
            r"'----------------'",
        ],
        story: "Maya, Theo, and Lucy are missing from the manifest. Pip looks in their letters.",
    },
    Chapter {
        title: "Bramble Wants a Proper Complaint",
        topic: "Custom errors with thiserror",
        caption: "A proper complaint",
        art: &[
            r".-----------------.",
            r"| ! ADDRESS       |",
            r"|   NONE OR TWO?  |",
            r"|   WHAT NEXT?    |",
            r"'----.------------'",
            r"     \>",
        ],
        story: "Bramble wants each address error to say what went wrong and what to do next.",
    },
    Chapter {
        title: "Counting Chimneys",
        topic: "HashMap and BTreeMap",
        caption: "Town by town",
        art: &[
            r"  /\          /\",
            r" /__\        /__\",
            r" |[]|        |[]|",
            r" '--'        '--'",
            r"    o--------->o",
        ],
        story: "Juniper needs chimney and front-door counts by town. Pip starts looking up names.",
    },
    Chapter {
        title: "Everything Must Be Wrapped",
        topic: "Traits and trait objects",
        caption: "A kite and a bike",
        art: &[
            r"   /\             _",
            r"  <  >         __/",
            r"   \/        _/__/___",
            r"   ~\       (O)---(O)",
            r"    ~~",
        ],
        story: "Maya wants a kite. Theo wants a bike. Bramble insists every gift be wrapped.",
    },
    Chapter {
        title: "The Angle Brackets",
        topic: "Generics and lifetimes",
        caption: "Sacks and bookmarks",
        art: &[
            r"   \  /        \ /",
            r"   '--'        '-'",
            r"   /  \       /   \",
            r"  (BOOK)     ( < > )",
            r"   '--'       '---'",
        ],
        story: "Bramble sorts gifts into sacks. Juniper shows Pip how to bookmark the letters.",
    },
    Chapter {
        title: "All Elves on Deck",
        topic: "Threads, Arc<Mutex<T>>, and async",
        caption: "One piece of chalk",
        art: &[
            r".-----------------.",
            r"| LEEDS  ||||/ |  |",
            r"| BURY   |||      |",
            r"'-----------------'",
            r"       [===]",
        ],
        story: "Elves share the letter tally. Juniper gives them one piece of chalk to take turns.",
    },
    Chapter {
        title: "Christmas Eve",
        topic: "An axum server and a clap CLI",
        caption: "Midnight departure",
        art: &[
            r"    .------.     *",
            r"   /   12   \",
            r"  |    ^     |",
            r"  |    |     |    __/",
            r"   \________/  __/___)",
            r"        *       '---'",
        ],
        story: "Pip builds a web page for letters and a tool for the elves. Clementine leaves at midnight.",
    },
];

pub struct StoryAct {
    pub days: RangeInclusive<usize>,
    pub title: &'static str,
}

pub const STORY_ARC: [StoryAct; 4] = [
    StoryAct {
        days: 1..=3,
        title: "Rebuild the book",
    },
    StoryAct {
        days: 4..=8,
        title: "Plan deliveries",
    },
    StoryAct {
        days: 9..=11,
        title: "Ready the sleigh",
    },
    StoryAct {
        days: 12..=12,
        title: "Christmas Eve",
    },
];

pub fn chapter_folder(index: usize) -> String {
    format!("day-{:02}", index + 1)
}
