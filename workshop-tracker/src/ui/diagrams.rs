//! Supplies the selected exercise's flow to the Pipeline view.

use ratatui::text::Text;

use crate::progress::DAY_COUNT;

const READMES: [&str; DAY_COUNT] = include!(concat!(env!("OUT_DIR"), "/day_readmes.rs"));

// These fit the smallest side panel (26 columns by 7 rows). Keep the same
// labelled arrows as the lesson READMEs when a diagram needs to be shortened.
const LOADED_SLEIGH: &str = "… ──Day 4──▶ loaded sleigh";

const COMPACT_FLOWS: [&[&str]; DAY_COUNT] = [
    &["letter ──Day 1──▶ sign-off", "  ──▶ clean name and town"],
    &[
        "… ──Day 1──▶ name and town",
        "  ──Day 2──▶ Child",
        "              ├──▶ Gift",
        "              └──▶ JSON",
    ],
    &[
        "… ──Day 2──▶ Child + Gift",
        "  ──Day 3──▶ present",
        "  ──▶ sleigh ──▶ dispatch",
    ],
    &[
        "… ──Day 3──▶ present",
        "  ──Day 4──▶ sort presents",
        "     heaviest first",
        "     ├──▶ loaded sleigh",
        "     └──▶ next trip",
    ],
    &[
        LOADED_SLEIGH,
        "  ──Day 5──▶ address?",
        "  ├──▶ missing ──▶ skip",
        "  └──▶ found ──▶ width?",
        "       ──▶ chimney or door",
        "       ──▶ plan (JSON)",
    ],
    &[
        LOADED_SLEIGH,
        "  ──Day 6──▶ book?",
        "  ├──yes──▶ delivery",
        "  └──no──▶ child's letter?",
        "      ├──yes──▶ delivery",
        "      └──no──▶ check list",
        "               + reason",
    ],
    &[
        "… ──Day 6──▶ manifest",
        "  ──Day 7──▶ address error",
        "  ├──▶ bad pattern ──▶ fix",
        "  ├──▶ no address",
        "  │    └──▶ read by hand",
        "  └──▶ multiple addresses",
        "       └──▶ ask family",
    ],
    &[
        "… ──Day 6/7──▶ manifest",
        "  ──Day 8──▶ count by town",
        "  ──▶ town report (JSON)",
        "    chimney / door / check",
    ],
    &[
        "… ──Day 2──▶ Gift",
        "  ──Day 9──▶ Wrappable",
        "  ──▶ wrap or add a bow",
        "  ──▶ tagged gifts",
        "  ──▶ sleigh",
    ],
    &[
        "… ──Day 9──▶ wrapped gifts",
        "  ──Day 10──▶ Sack<T>",
        "  ──▶ weight by gift type",
        "letter ──▶ SignOff<'a>",
        "  ──▶ borrowed name, town",
    ],
    &[
        "… ──Day 10──▶ sign-offs",
        "  ──Day 11──▶ elf threads",
        "  ──▶ lock shared tally",
        "  ──▶ count by town",
        "gifts ──▶ async wrapping",
    ],
    &[
        "form ──Day 12──▶ server",
        "  ──▶ letters",
        "  ──▶ check list",
        "  ──▶ choose ──▶ wrap",
        "  ──▶ load ──▶ manifest",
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
    let (_, rest) = READMES[day].split_once("## The pipeline")?;
    let section = rest.split("\n## ").next()?;
    let (_, fence) = section.split_once("```text")?;
    let (diagram, _) = fence.split_once("```")?;
    Some(diagram.trim_matches(['\r', '\n']))
}
