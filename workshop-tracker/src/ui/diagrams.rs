//! Supplies the selected exercise's flow to the Pipeline view.

use ratatui::text::{Line, Text};

use crate::progress::DAY_COUNT;

const READMES: [&str; DAY_COUNT] = include!(concat!(env!("OUT_DIR"), "/day_readmes.rs"));

// The input and the selected step share a line when space allows. With the
// step on its own line, each flow fits a 26-column, 7-row side panel.
struct CompactFlow {
    input: &'static str,
    step: &'static str,
    details: &'static [&'static str],
}

const LOADED_SLEIGH: &str = "… ──Day 4──▶ loaded sleigh";

const COMPACT_FLOWS: [CompactFlow; DAY_COUNT] = [
    CompactFlow {
        input: "letter",
        step: "sign-off",
        details: &["──▶ clean name and town"],
    },
    CompactFlow {
        input: "… ──Day 1──▶ name and town",
        step: "Child",
        details: &["├──▶ Gift", "└──▶ JSON"],
    },
    CompactFlow {
        input: "… ──Day 2──▶ Child + Gift",
        step: "present",
        details: &["──▶ sleigh ──▶ dispatch"],
    },
    CompactFlow {
        input: "… ──Day 3──▶ present",
        step: "sort presents",
        details: &["heaviest first", "├──▶ loaded sleigh", "└──▶ next trip"],
    },
    CompactFlow {
        input: LOADED_SLEIGH,
        step: "address?",
        details: &[
            "├──▶ missing ──▶ skip",
            "└──▶ found ──▶ width?",
            "     ──▶ chimney or door",
            "     ──▶ plan (JSON)",
        ],
    },
    CompactFlow {
        input: LOADED_SLEIGH,
        step: "book?",
        details: &[
            "├──yes──▶ delivery",
            "└──no──▶ child's letter?",
            "    ├──yes──▶ delivery",
            "    └──no──▶ check list",
            "             + reason",
        ],
    },
    CompactFlow {
        input: "… ──Day 6──▶ manifest",
        step: "address error",
        details: &[
            "├──▶ bad pattern ──▶ fix",
            "├──▶ no address",
            "│    └──▶ read by hand",
            "└──▶ multiple addresses",
            "     └──▶ ask family",
        ],
    },
    CompactFlow {
        input: "… ──Day 6/7──▶ manifest",
        step: "count by town",
        details: &["──▶ town report (JSON)", "  chimney / door / check"],
    },
    CompactFlow {
        input: "… ──Day 2──▶ Gift",
        step: "Wrappable",
        details: &["──▶ wrap or add a bow", "──▶ tagged gifts", "──▶ sleigh"],
    },
    CompactFlow {
        input: "… ──Day 9──▶ wrapped gifts",
        step: "Sack<T>",
        details: &[
            "──▶ weight by gift type",
            "letter ──▶ SignOff<'a>",
            "──▶ borrowed name, town",
        ],
    },
    CompactFlow {
        input: "whole letters",
        step: "elf threads",
        details: &[
            "──▶ find town or Unknown",
            "──▶ update shared tally",
            "gifts ──▶ async wrapping",
        ],
    },
    CompactFlow {
        input: "web form",
        step: "server",
        details: &[
            "──▶ letters",
            "──▶ check list",
            "──▶ choose ──▶ wrap",
            "──▶ load ──▶ manifest",
            "Elf CLI ↔ server API",
        ],
    },
];

fn compact(day: usize, width: u16, height: usize) -> Text<'static> {
    let flow = &COMPACT_FLOWS[day];
    let arrow = format!("──Day {}──▶ ", day + 1);
    let prefix = format!("{} {arrow}", flow.input);
    let offset = Line::from(prefix.as_str()).width();
    let fits = |s: &str| offset + Line::from(s).width() <= usize::from(width);

    let mut diagram = Text::default();
    let indent = if fits(flow.step) && flow.details.iter().all(|s| fits(s)) {
        diagram.push_line(format!("{prefix}{}", flow.step));
        offset
    } else {
        diagram.push_line(flow.input);
        diagram.push_line(format!("  {arrow}{}", flow.step));
        2
    };
    if diagram.height() > height {
        return Text::default();
    }
    // Keep the labelled transition on short screens. A partial branch can
    // make it look as if the other outcomes don't exist.
    if diagram.height() + flow.details.len() <= height {
        for detail in flow.details {
            diagram.push_line(format!("{:indent$}{detail}", ""));
        }
    }
    diagram
}

pub(super) fn fitting(day: usize, width: u16, height: usize) -> Text<'static> {
    readme_diagram(day)
        .map(Text::from)
        .filter(|diagram| diagram.width() <= usize::from(width) && diagram.height() <= height)
        .unwrap_or_else(|| compact(day, width, height))
}

pub(super) fn readme_diagram(day: usize) -> Option<&'static str> {
    let (_, rest) = READMES[day].split_once("## The pipeline")?;
    let section = rest.split("\n## ").next()?;
    let (_, fence) = section.split_once("```text")?;
    let (diagram, _) = fence.split_once("```")?;
    Some(diagram.trim_matches(['\r', '\n']))
}
