# The Workshop Rewrite 🦀🎄

_A 12-day Rust coding challenge from [Women in Rust](https://www.meetup.com/women-in-rust/)._

You can read more about why we made this challenge in the [kick-off post](https://www.carolinemorton.co.uk/blog/workshop-rewrite-12-days-of-rust/).

On the 1st of December, a startled junior elf called Pip knocks a mug of cocoa over the Big Book: the Workshop's 200-year-old delivery ledger. Two centuries of lists are destroyed in a big brown puddle.

Juniper, the Head Elf of Deliveries, decides that the Workshop will rebuild the whole system in Rust, starting today.

The Big Book held everything the Workshop knew. Every letter that arrived at the Workshop was written into it: who it was from, where they lived, and what they wished for. It said who had been nice and who had been naughty, which present each child would get and how it should be wrapped. It said what order the presents went onto the sleigh, so it didn't get too heavy, and whether each house had a chimney wide enough or whether the present would have to go to the front door.

The new system has to do all of that again, one piece at a time: read the letters, check the list, choose and wrap each present, pack the sleigh, and work out how every present gets into every house on Christmas Eve.

Over twelve short days, you'll help them do it. Each day is a chapter of the story and a small Rust exercise that aims to teach a specific Rust concept or skill. You will need to write the code to turn the tests green. Along the way, we hope you'll learn the core ideas of Rust, and get comfortable reading the docs, running `cargo`, and working with GitHub pull requests.

This coding challenge is for everyone:

- if you program in another language and are curious about Rust
- if Rust is your very first language
- if you've been writing Rust for years and want to help others along.

There are two additional aims of this challenge:

- To give you a taste of real development workflows with Rust, including writing tests, using GitHub pull requests, and reviewing code.
- To get to grips with rewriting an existing system in Rust. Often as rust developers we are not working on brand new projects, but rather rewriting existing codebases. This challenge simulates that experience to a small extent.

## The 12 days

This coding challenge is structured over twelve days a.k.a. the twelve days of Rust, with each day focusing on a specific concept or skill. However there is no need to complete them one per day; you can go at your own pace. All the code that you need is provided within each day's folder from the 1st of December.

Here is an overview of the twelve days and the Rust topics they cover:

| Day           | Chapter                             | Rust topic                                   |
| ------------- | ----------------------------------- | -------------------------------------------- |
| [1](day-01/)  | Dear Santa                          | Strings: `&str` and `String`                 |
| [2](day-02/)  | Nice, Naughty, and It's Complicated | Structs, enums, and your first crate (serde) |
| [3](day-03/)  | Who Has the Sleigh Key?             | Ownership and borrowing                      |
| [4](day-04/)  | The Great Sort                      | `Vec` and iterators                          |
| [5](day-05/)  | The Missing Chimney                 | `Option`, and loading data from a file       |
| [6](day-06/)  | The Manifest                        | `Result` and the `?` operator                |
| [7](day-07/)  | Bramble Wants a Proper Complaint    | Custom errors with `thiserror`               |
| [8](day-08/)  | Counting Chimneys                   | `HashMap` and `BTreeMap`                     |
| [9](day-09/)  | Everything Must Be Wrapped          | Traits and trait objects                     |
| [10](day-10/) | The Angle Brackets                  | Generics and (gentle) lifetimes              |
| [11](day-11/) | All Elves on Deck                   | Threads, `Arc<Mutex<T>>`, and a little async |
| [12](day-12/) | Christmas Eve                       | An axum server and a clap command-line tool  |

Every day except Day 12 stands on its own, so you can skip one and pick up the next without getting lost.

## Before you start

1. **Install Rust** with [rustup](https://rustup.rs/). The Rust Book's [installation page](https://doc.rust-lang.org/book/ch01-01-installation.html) walks you through it for every operating system.
2. **Check it worked**, in a new terminal:

   ```sh
   cargo --version
   ```

3. **Set up your editor** (optional, but recommended). Install the [rust-analyzer](https://rust-analyzer.github.io/) extension for VS Code, or use [RustRover](https://www.jetbrains.com/rust/). Either will show errors as you type. When you first open a Rust project, this might take a little while to index all the files, dependencies and point out any errors.

## How to take part

1. **Fork** this repository: use the _Fork_ button at the top of this page. This will create a copy of the repository under your GitHub account, allowing you to make changes without affecting the original project. Your fork will be public, so others can see your work.
2. **Clone** your fork to your computer:

   ```sh
   git clone https://github.com/YOUR-USERNAME/Christmas2026_WiR.git
   cd Christmas2026_WiR
   ```

3. **Make a branch** for the day:

   ```sh
   git checkout -b day-01
   ```

4. **Read the day's README**, for example [`day-01/README.md`](day-01/README.md), and write your code in that day's `src/` folder.
5. **Run the tests** until they're green:

   ```sh
   cargo test # if in the day's folder
   # or from the root, use `cargo test -p day-01`
   ```

6. **Commit and push**:

   ```sh
   git add day-01
   git commit -m "Day 1 solution"
   git push -u origin day-01 # or the branch you created for this day's work
   ```

   It is important to push your changes to your fork before opening a pull request. This ensures that your work is saved remotely and that others can review it.

   If you find the command line to be intimidating, I would recommend using [Fork](https://git-fork.com/). This is a great program that provides a graphical interface for Git, making it easier to visualise your branches, add commits and manage your merges. I use it in my every day development.

7. **Open a pull request into your own fork.** On GitHub, click **Compare & pull request**. GitHub starts by pointing it at _this_ repository, so change it:
   - **base repository:** `YOUR-USERNAME/Christmas2026_WiR`, which is your fork
   - **base:** `main`

   Then create it. Please don't open PRs against this repository.

8. **Share it**: paste the link to your PR in that day's thread in [the challenge Discussions](https://github.com/CarolineMorton/Christmas2026_WiR/discussions), and have a look at what others have done.

## Running the tests

> **Tip:** always add `-p day-NN` when you're in the root folder. Plain `cargo test` from the root runs _every_ day at once, and the days you haven't started will all be red.

Day 1 has a short [introduction to how tests work](day-01/README.md).

Day 12 is different: it's a project, with no tests. This is your opportunity to apply what you've learned in the previous days to a larger, more open-ended challenge and take it in a direction that interests you.

## Workshop progress tracker

Run the tracker from the repository root. If you use `rustup`, it picks the version in [`rust-toolchain.toml`](rust-toolchain.toml).

```sh
cargo run -p workshop-tracker
```

For a workshop fork on GitHub, the tracker uses `git remote get-url origin` to find the repository and `curl` to read its pull requests on startup. The terminal shows `Reading GitHub progress…` while the tracker waits. It uses `GITHUB_TOKEN` first, then an existing GitHub CLI login when available. Public forks also work with anonymous requests.

A merged `day-NN` pull request from that fork into `main` marks the day **Complete**. A day awaiting its first merge shows **In progress** while its pull request is open. Other days show **To do**. The footer shows the GitHub source and points to `--local` for your saved checklist.

### Delivery pipeline

Pipeline lists each day's output and status, with the total completed at the top. The selected day's README path appears beside the list or below it in a narrow terminal. When the side panel is visible, it also shows the test command for the daily exercises. For Day 12, follow the project README.

Use `↑` and `↓` to select a day. Follow the arrow labelled with that day to see what changes. Day 6 records why an address needs checking in the JSON manifest. Day 7 uses `DeliveryError` to tell the elves what to do next. Day 9 picks up the gift from Day 2 and shows how to wrap and tag it.

All 12 lessons have a diagram under **The pipeline** in their README. At 136 columns by 30 rows, every diagram fits in full. Pipeline uses a shorter version when the full diagram is too wide or too tall. If the details still don't fit, it keeps the input and the labelled step. At the minimum size of 30 columns by 10 rows, Pipeline shows the selected stage and its README path.

![Pipeline shows Day 5 complete based on GitHub pull requests, then the terminal runs the Day 5 tests.](workshop-tracker/demo/pipeline.gif)

### Gift opening and dashboard

Each launch starts with gift art from “The Twelve Days of Christmas” and counts down from the starting workshop day to Day 1. Press `Space` or `Enter` to skip to Pipeline.

Press `p` for the dashboard, which shows the selected day's gift and status, plus whether every earlier day is complete. For Day 1, that check shows Yes.

![The tracker opens with the gift countdown. After skipping it, Dashboard shows Day 5 and its five gold rings, and Pipeline jumps between today and the highest completed day.](workshop-tracker/demo/dashboard.gif)

### Controls

| Keys | Action |
| --- | --- |
| `Space` or `Enter` during the opening | Skip to Pipeline |
| `←` / `→`, `↑` / `↓`, or `k` / `j` | Select the previous or next day |
| `Home` / `End` | Jump to the first or last day |
| `d` | Switch between the day the tracker opened on and the highest-numbered day marked Complete |
| `Space` or `Enter` in local mode | Cycle through To do, In progress, and Complete |
| `s` | Toggle snowfall |
| `p` | Switch between the dashboard and the pipeline |
| `q`, `Esc`, or `Ctrl+C` | Quit |

From December 1 through 12, the tracker opens on the day that matches your local date. Outside that window, it opens on the first unfinished day, or Day 12 when all days are complete. With no completed days, `d` keeps the day you're viewing selected.

### Local progress

To use a checklist stored in the checkout, run:

```sh
cargo run -p workshop-tracker -- --local
```

Direct clones of the original workshop repository and checkouts without a GitHub origin use the local checklist by default. If GitHub progress cannot load, the tracker opens the local checklist and shows `GitHub unavailable · Local` in the footer. A wider terminal also shows the reason.

The line above the keyboard shortcuts previews the next status. Press `Space` or `Enter` to make the change. The tracker saves it in `.workshop-progress/` at the repository root and confirms which day and status it saved.

If a save fails, the tracker keeps the current status and shows the reason when it fits on screen.

If another tracker window changes the selected day's status, your next edit shows the latest saved status and previews the next change. Press `Space` or `Enter` again to make that change.

The tracker needs at least 30 columns and 10 rows to show and edit progress. Press `q` to quit from the resize prompt. On a short screen, the pipeline list follows the selection and shows which days are on screen. Snow falls in the side margins when the tracker fills the terminal height. The dashboard uses a one-line gift drawing when the full drawing won't fit.

## Reviewing each other's work

The best part of this challenge is seeing how other people solve the same problem.

In a normal team, a reviewer would read your pull request and then either **approve** it or **request changes** before it is merged. You can do the same here: open the _Files changed_ tab on someone's PR, click **Review changes**, and choose **Approve** or **Request changes**. Because you don't have write access to their fork, your review won't block or allow the merge, but it's good practice for how reviews work in a real team.

When you comment on someone's PR or Discussions post:

- Be specific. "I like how you used `split_whitespace` here" is more useful than "nice".
- Ask questions rather than giving instructions. "Could this borrow instead of clone?" starts a conversation.
- You don't need to be an expert to review. A question like "Why does this need `&mut`?" is a useful comment.
- Be kind. Many people will be not only new to Rust but potentially new to programming altogether.

## Solutions

There are no official solutions. Instead, everyone shares their pull request in that day's thread in [the challenge Discussions](https://github.com/CarolineMorton/Christmas2026_WiR/discussions), so if you're stuck, or you've finished and want to see another way of doing it, that's the place to look. If the tests pass, your solution is as good as anyone's.

## A note on AI

It feels like AI tools are ubiquitous these days, and they can be helpful for learning and problem-solving. However, it is my recommendation that you skip relying on them entirely for this challenge. Try to solve the problems on your own first to get the most out of the learning experience.

## Getting help

- Ask in that day's **Discussions** thread, where someone has probably wondered the same thing.
- Paste the compiler error, not just "it doesn't work". Rust's error messages are long, but they usually say what's wrong and how to fix it.
- Try `rustc --explain E0382` (with your error's code) for a longer explanation of any error.
- The [Rust Book](https://doc.rust-lang.org/book/), [Rust by Example](https://doc.rust-lang.org/rust-by-example/) and the [standard library docs](https://doc.rust-lang.org/std/) are linked from every day.

Happy coding!

If you enjoyed this challenge, consider starring the repository and sharing it with others who might be interested in participating. Also make sure you join the [Women in Rust Meetup](https://www.meetup.com/women-in-rust/).
