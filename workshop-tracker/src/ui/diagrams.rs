//! Supplies the selected exercise's flow to the Pipeline view.

use ratatui::text::Text;

use crate::progress::DAY_COUNT;

const READMES: [&str; DAY_COUNT] = [
    include_str!("../../../day-01/README.md"),
    include_str!("../../../day-02/README.md"),
    include_str!("../../../day-03/README.md"),
    include_str!("../../../day-04/README.md"),
    include_str!("../../../day-05/README.md"),
    include_str!("../../../day-06/README.md"),
    include_str!("../../../day-07/README.md"),
    include_str!("../../../day-08/README.md"),
    include_str!("../../../day-09/README.md"),
    include_str!("../../../day-10/README.md"),
    include_str!("../../../day-11/README.md"),
    include_str!("../../../day-12/README.md"),
];

// Compact versions keep the lesson's inputs, outputs and decisions on screen
// when its diagram is too wide. For Days 1, 7, and 9–11 they follow the prose.
const COMPACT_FLOWS: [&str; DAY_COUNT] = [
    "Letter → sign-off\n  → clean name and town",
    "Letter → name and town\n  → Child\n     ├─▶ Gift\n     └─▶ JSON",
    "Letter → name and town\n  → Child + Gift → present\n  → sleigh → dispatched",
    "Letter → name and town\n  → Child + Gift → present\n  → sort heaviest first\n     ├─▶ loaded sleigh\n     └─▶ next trip",
    "Loaded sleigh → address?\n  ├─▶ missing → skip\n  └─▶ found → check width\n       → chimney or door\n       → plan (JSON)",
    "Loaded sleigh → book?\n  ├─▶ yes → delivery\n  └─▶ no → child's letter?\n      ├─▶ yes → delivery\n      └─▶ no → check list\n               + reason",
    "Address error → reason\n  ├─▶ bad pattern → fix\n  ├─▶ none → read by hand\n  └─▶ many → ask family",
    "Manifest → count by town\n  → town report (JSON)\n    chimney / door / check",
    "Gift → Wrappable\n  → wrap or add a bow\n  → tagged gifts → sleigh",
    "Wrapped gifts → Sack<T>\n  → weight by gift type\nLetter → borrowed sign-off",
    "Letters → elf threads\n  → lock shared tally\n  → count letters by town",
    "Browser form → server\n  → letters → check list\n  → choose → wrap → load\n  → manifest\nElf CLI ↔ server API",
];

pub(super) fn compact(day: usize) -> Text<'static> {
    Text::from(COMPACT_FLOWS[day])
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
