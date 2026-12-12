//! Supplies the selected exercise's flow to the Pipeline view.

use ratatui::text::Text;

use crate::progress::DAY_COUNT;

const READMES: [&str; DAY_COUNT] = include!(concat!(env!("OUT_DIR"), "/day_readmes.rs"));

// Compact versions keep the lesson's inputs, outputs and decisions on screen
// when its diagram is too wide. For Days 1, 7, and 9–11 they follow the prose.
const LETTER_TO_NAME_AND_TOWN: &str = "Letter → name and town";
const CHILD_AND_GIFT_TO_PRESENT: &str = "  → Child + Gift → present";

const COMPACT_FLOWS: [&[&str]; DAY_COUNT] = [
    &["Letter → sign-off", "  → clean name and town"],
    &[
        LETTER_TO_NAME_AND_TOWN,
        "  → Child",
        "     ├─▶ Gift",
        "     └─▶ JSON",
    ],
    &[
        LETTER_TO_NAME_AND_TOWN,
        CHILD_AND_GIFT_TO_PRESENT,
        "  → sleigh → dispatched",
    ],
    &[
        LETTER_TO_NAME_AND_TOWN,
        CHILD_AND_GIFT_TO_PRESENT,
        "  → sort heaviest first",
        "     ├─▶ loaded sleigh",
        "     └─▶ next trip",
    ],
    &[
        "Loaded sleigh → address?",
        "  ├─▶ missing → skip",
        "  └─▶ found → check width",
        "       → chimney or door",
        "       → plan (JSON)",
    ],
    &[
        "Loaded sleigh → book?",
        "  ├─▶ yes → delivery",
        "  └─▶ no → child's letter?",
        "      ├─▶ yes → delivery",
        "      └─▶ no → check list",
        "               + reason",
    ],
    &[
        "Address error → reason",
        "  ├─▶ bad pattern → fix",
        "  ├─▶ none → read by hand",
        "  └─▶ many → ask family",
    ],
    &[
        "Manifest → count by town",
        "  → town report (JSON)",
        "    chimney / door / check",
    ],
    &[
        "Gift → Wrappable",
        "  → wrap or add a bow",
        "  → tagged gifts → sleigh",
    ],
    &[
        "Wrapped gifts → Sack<T>",
        "  → weight by gift type",
        "Letter → borrowed sign-off",
    ],
    &[
        "Letters → elf threads",
        "  → lock shared tally",
        "  → count letters by town",
    ],
    &[
        "Browser form → server",
        "  → letters → check list",
        "  → choose → wrap → load",
        "  → manifest",
        "Elf CLI ↔ server API",
    ],
];

pub(super) fn compact(day: usize) -> Text<'static> {
    COMPACT_FLOWS[day].iter().copied().collect()
}

pub(super) fn fitting(day: usize, width: u16, height: usize) -> Text<'static> {
    readme_diagram(day)
        .map(Text::from)
        .filter(|diagram| diagram.width() <= usize::from(width) && diagram.height() <= height)
        .unwrap_or_else(|| compact(day))
}

fn readme_diagram(day: usize) -> Option<&'static str> {
    let heading = if day + 1 == DAY_COUNT {
        "## Today is different"
    } else {
        "## The pipeline"
    };
    let (_, rest) = READMES[day].split_once(heading)?;
    let section = rest.split("\n## ").next()?;
    let (_, fence) = section.split_once("```text")?;
    let (diagram, _) = fence.split_once("```")?;
    Some(diagram.trim_matches(['\r', '\n']))
}
