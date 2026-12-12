# Day 1: Dear Santa

_Topic: Strings in Rust_

## The story so far

Pip, the junior elf, has been tasked with processing all the incoming letters from children who are writing to Santa. They are messy: some have spaces everywhere, some are written in CAPITALS, and some are missing bits altogether. Before the Workshop can work out who gets what, someone has to tidy them up. This used to be done by hand, but now it's Pip's job to handle it in Rust.

## Today you'll learn

- How to write and run your first Rust functions
- How to run `cargo test`, read what it tells you, and turn it green
- The difference between owned text (`String`) and borrowed text (`&str`)
- How to find useful string methods in the standard library docs

## The pipeline

```text
letter ──Day 1──▶ find the sign-off ──▶ clean the name ──▶ name and town
                  Love, zOË mAY from Tromsø            ──▶ name: Zoë May, town: Tromsø
```

## How tests work

A **test** is a small function that checks your code does what it should. Ours live in `tests/day_01.rs`. You don't need to change that file, but do have a read, because the tests tell you exactly what's expected.

```rust
#[test]                        // "this function is a test"
fn test_makes_a_record() {
    let got = make_record("Zoë", "Tromsø");
    assert_eq!(got, "name: Zoë, town: Tromsø");   // fails if the two aren't equal
}
```

Run the Day 1 tests from the top of the repo with:

```sh
cargo test -p day-01
```

When you first run this, **everything fails**, and that's expected. Each function starts with `todo!()`, which panics with `not yet implemented`. Your job is to replace each `todo!()` with real code until every line says `ok`.

When an `assert_eq!` fails, Rust shows you both sides:

```text
assertion `left == right` failed: Pip expected 'Zoë May' but got 'zoë may'
  left: "zoë may"
 right: "Zoë May"
```

`left` is what your code produced, and `right` is what the test wanted.

> **Tip:** always include `-p day-01`. Plain `cargo test` from the top of the repo runs _every_ day's tests, and the days you haven't started yet will all be red.

## `String` vs `&str`

There are different types of text in Rust: `String` and `&str`. This [blog](https://em-baggie.github.io/blog/the_complicated_world_of_strings_in_rust/) written by one of our community members, Emma Baghurst, gives a clear explanation of the differences and when to use each.

|                        | `String`                                                             | `&str`                                                              |
| ---------------------- | -------------------------------------------------------------------- | ------------------------------------------------------------------- |
| What it is             | Text you **own**                                                     | A **view** of text someone else owns                                |
| Like…                  | Your own notebook: you can write in it, tear pages out               | Peering over someone's shoulder at their notebook                   |
| Can it grow or change? | Yes                                                                  | No                                                                  |
| You'll see it…         | When you build new text (`format!`, `String::new()`, `.to_string()`) | As function inputs, and for text written in quotes like `"Unknown"` |

Most of today's functions **borrow** a `&str` (we only need to read the letter) and **return** a new `String` (we've built something new).

### Going from one to the other

Many string methods give you back a `&str`, because they're only pointing at part of the text you already have. `trim()` and `rsplit_once()` both do this, and text written in quotes like `"Unknown"` is a `&str` too. But today's functions return a `String`, so at some point you'll write something like this:

```rust
fn favourite_present() -> String {
    "a pony"
}
```

and Rust will tell you:

```text
error[E0308]: mismatched types
  |
1 | fn favourite_present() -> String {
  |                           ------ expected `String` because of return type
2 |     "a pony"
  |     ^^^^^^^^ expected `String`, found `&str`
  |
help: try using a conversion method
  |
2 |     "a pony".to_string()
  |             ++++++++++++
```

The fix is in the `help` part of the message: add `.to_string()` to turn the `&str` into a new `String`. `String::from("a pony")` does the same thing.

A few more things that are useful to know today:

- `format!` already gives you a `String`, so you don't need to convert it.
- You can add a `&str` onto the end of a `String` with `+`. The left side must be a `String` and the right side a `&str`, which is why you'll see an `&` in front of the right side when it's a `String`:

  ```rust
  let greeting = String::from("Dear ") + "Santa";   // "Santa" is already a &str
  let name = String::from("Zoë");
  let line = String::from("Love, ") + &name;        // &name turns the String into a &str
  ```

## Tasks

What Pip needs to do is to be able to take in a letter as a `&str`, process it, and produce the cleaned-up information as a `String`. For this initial task we are not going to be getting into the borrowing details of Rust; we'll focus on reading and transforming the text. This means we'll be working with `&str` inputs and returning new `String` values without worrying about lifetimes or references for now.

The trouble is that the letters come in all sorts of messy formats, with inconsistent spacing, capitalisation, and sometimes missing information. Pip's code needs to handle these variations and extract the relevant details reliably. We want to be able to process any letter and consistently get the correct information out of it, in the format of:

```
name: {name}, town: {town}
```

Open `src/lib.rs` and fill in these functions. They're in order from gentlest to trickiest:

1. **`make_record`**: write `"name: {name}, town: {town}"` for the new system. (One line, with `format!`.)
2. **`extract_town`**: find the town in `"Love, Ada from Tromsø"`. If there isn't one, it's `"Unknown"`.
3. **`capitalise`**: turn one word like `"zOË"` into `"Zoë"`. It should also cope with names like `"SIOBHÁN"` and `"élodie"`. If you used `chars()`, you may find it already does. Why does that work when bytes wouldn't?
4. **`clean_name`**: turn `"  zOË   mAY "` into `"Zoë May"`, using `capitalise` on each word.
5. **`extract_name`**: find the name in `"Love, zoë may from Tromsø"` and tidy it with `clean_name`. If there isn't one, it's `"Unknown"`.
6. **`read_letter`**: take a whole letter, find its sign-off (the last line that isn't blank), and return `"name: {name}, town: {town}"`.

**Stuck?**

- Look in the [`str` docs](https://doc.rust-lang.org/std/primitive.str.html) for handy methods.
- `rsplit_once` gives back something called an `Option`. You'll meet it properly on Day 5. For now, this pattern does the job:

  ```rust
  if let Some((_before, after)) = text.rsplit_once(" from ") {
      // found it! `after` is the bit after the last " from "
  } else {
      // " from " wasn't there
  }
  ```

## Your first pull request

For some people this might be their first time contributing to a project on GitHub. The steps below guide you through creating a branch, committing your work, and opening a pull request. If you are well versed in using GitHub, feel free to skip this section.

1. Make a branch: `git checkout -b day-01`
2. Do the work, then commit: `git add day-01 && git commit -m "Day 1"`
3. Push it: `git push -u origin day-01`
4. On GitHub, click **Compare & pull request**. GitHub points it at the main challenge repo to start with, so change **base repository** to _your_ fork (`YOUR-USERNAME/Christmas2026_WiR`) and **base** to `main`.
5. Create the PR. Then paste its link in the **Day 1** thread in [the challenge Discussions](https://github.com/CarolineMorton/Christmas2026_WiR/discussions) so others can see it.

## Resources

- [The Rust Book, 1.1: Installation](https://doc.rust-lang.org/book/ch01-01-installation.html)
- [The Rust Book, 8.2: Storing UTF-8 Encoded Text with Strings](https://doc.rust-lang.org/book/ch08-02-strings.html)
- [The Rust Book, 11.1: How to Write Tests](https://doc.rust-lang.org/book/ch11-01-writing-tests.html)
- [std docs: `String`](https://doc.rust-lang.org/std/string/struct.String.html)
- [std docs: `str`](https://doc.rust-lang.org/std/primitive.str.html)
- [Rust Playground](https://play.rust-lang.org), for trying things out in your browser
