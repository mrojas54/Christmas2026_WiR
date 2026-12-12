# Day 7: Bramble Wants a Proper Complaint

_Topic: custom errors with `thiserror`_

## The story so far

_Previously: the Workshop is rebuilding its cocoa-soaked delivery system in Rust. Nobody disappears from the manifest any more: if Pip can't find an address, the child goes on a list for Bramble to check._

Bramble put the list of missing addresses down on Pip's desk, a little harder than they needed to.

"'No address found in the letter,'" they read. "That's it? That's the complaint?"

"That's the reason," said Pip. "It's a `String`."

"Adam's letter has two addresses in it," said Bramble. "That's not the same as no address. One of them I need to read by hand. The other, somebody needs to write to the family and ask which one. And if your pattern's broken, that's not my job at all. That's yours."

Juniper nodded. "An error should tell you two things: what went wrong, and what to do next. A `String` only tells you the first."

"So what do I use instead?"

"Your own type," said Juniper. "A proper complaint."

## Today you'll learn

- Why a `String` isn't enough for an error
- How to make your own error type with an `enum`
- How the [thiserror](https://docs.rs/thiserror) crate writes the boring parts for you
- How `#[from]` lets `?` convert errors for you
- How to give an error type its own methods

## The pipeline

```text
… ──Day 6──▶ manifest ──Day 7──▶ DeliveryError ──▶ reason and action
                                      ├──▶ BadPattern   ──▶ fix the address pattern
                                      ├──▶ NoAddress    ──▶ read the letter by hand
                                      └──▶ TwoAddresses ──▶ ask the family which address to use
```

## Read this first

This day is based on two blog posts written for a Women in Rust talk. Each one stands alone, and they go into more depth than this README:

- [Error Handling in Rust: Fundamentals](https://www.carolinemorton.co.uk/blog/rust-error-handling-fundamentals/): recoverable and unrecoverable errors, what we want from errors, `panic!`, `Result`, `?`, and when (rarely!) to use `expect` and `unwrap`.
- [Error Handling in Rust: anyhow and thiserror](https://www.carolinemorton.co.uk/blog/rust-error-handling-anyhow-thiserror/): making errors useful again with the two most popular error crates, and how to choose between them.

## What do we want from errors?

The first post puts it like this: we want errors for two things.

1. **To decide what to do next.**
2. **To report what went wrong**, so it can be looked into.

On Day 6, every error was a `String`. A message is easy to read, so that's fine for reporting, but it's no good for deciding what to do next. To tell "no address" apart from "two addresses", our code would have to read the message and guess, and if someone changed the wording, the code would break.

Today there are three things that can go wrong, and each one needs something different done about it:

| What went wrong                      | What to do next                                |
| ------------------------------------ | ---------------------------------------------- |
| The address pattern won't compile    | It's a bug in our code. Pip fixes the pattern. |
| No address in the book or the letter | Bramble reads the letter by hand.              |
| The letter has more than one address | Write to the child's family to ask which one.  |

An `enum` with one variant for each kind of problem fits this well.

## Your own error type

Here's the error type, `DeliveryError`, already in `src/lib.rs`:

```rust
pub enum DeliveryError {
    BadPattern(regex::Error),
    NoAddress { child: String },
    TwoAddresses { child: String, found: Vec<String> },
}
```

Each variant carries what you need to know about that problem: the regex crate's own error, the child's name, or the list of addresses that were found. Because it's an enum, the code can `match` on it, just like Day 2's `Behaviour`.

To be a proper Rust error, a type needs three things:

- `Debug`, which you can `derive`
- `Display`, a human-readable message, which you'd normally write by hand with a `match`
- the standard [`Error`](https://doc.rust-lang.org/std/error/trait.Error.html) trait

Writing `Display` and `Error` by hand works, but it's a lot of boilerplate to keep in sync with the enum. (The second blog post shows the whole thing written out by hand, if you'd like to see it.)

## thiserror

The [thiserror](https://docs.rs/thiserror) crate writes that boilerplate for you. Add it:

```sh
cargo add -p day-07 thiserror
```

Then add three attributes:

```rust
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ReindeerError {
    #[error("{name} is too tired to fly")]
    TooTired { name: String },

    #[error("could not read the flight log: {0}")]
    BadLog(#[from] std::io::Error),
}
```

- **`#[derive(Error)]`** makes this a proper error type.
- **`#[error("...")]`** is the message you get from `.to_string()` or `{}`. It can use the variant's fields by name (`{name}`), or by position (`{0}`) if they don't have names. Add `:?` to use `Debug` instead, like `{found:?}`, which is handy for a list.
- **`#[from]`** writes a conversion from another error type into this variant. That means `?` can do the conversion for you, and you don't need to convert the error yourself as you did on Day 6.

Your error type is still a normal Rust enum, so you can give it your own methods with `impl`. A method called `action`, which gives back an `Action` for each kind of error, covers the "what to do next" part. The same error type then gives you a message for people (from `#[error]`) and an action for your code (from `action`).

### What about anyhow?

You'll often see [anyhow](https://docs.rs/anyhow) mentioned alongside thiserror. anyhow is useful when you want any error to work with `?` and to add some context to the message, like in a quick script or a command-line tool. But every anyhow error is the same type, so the caller can't easily tell them apart. Today we need to tell them apart, so thiserror is the right tool. The second blog post goes through anyhow, and how to choose between the two.

## Tasks

Add thiserror, then make the tests in `tests/day_07.rs` pass. Each function in `src/lib.rs` has a `todo!()` and a doc comment saying what it's for, and `ADDRESS_PATTERN` is waiting for your pattern from Day 6.

The tests won't compile until `DeliveryError` is a proper error type. Until then you'll see errors like "`DeliveryError` doesn't implement `std::fmt::Display`", which is expected.

Adam's letter has two addresses in it, so this time you need to find every address in a letter, not only the first. The [regex docs](https://docs.rs/regex/latest/regex/struct.Regex.html) have a method for that.

When you're done, look at the JSON the last test expects. Lucy and Adam are both in `needs_checking`, but with different actions. Bramble can now see at a glance which letters to read and which families to write to.

## Resources

- [Error Handling in Rust: Fundamentals](https://www.carolinemorton.co.uk/blog/rust-error-handling-fundamentals/)
- [Error Handling in Rust: anyhow and thiserror](https://www.carolinemorton.co.uk/blog/rust-error-handling-anyhow-thiserror/)
- [docs.rs/thiserror](https://docs.rs/thiserror)
- [The Rust Book, 9: Error Handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html)
- [std docs: the `Error` trait](https://doc.rust-lang.org/std/error/trait.Error.html)
- [docs.rs/regex](https://docs.rs/regex)
- [How tests work](../day-01/README.md#how-tests-work), a refresher from Day 1
