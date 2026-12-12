# Day 10: The Angle Brackets

_Topic: generics and (gentle) lifetimes_

## The story so far

_Previously: the Workshop is rebuilding its cocoa-soaked delivery system in Rust. Every gift is wrapped, even the bike, and Clementine's sleigh is loaded again._

Bramble, the elder elf, tipped the sack out onto the floor. Socks, a kite, three books, a teddy, the bike with its bow.

"One sack for everything is fine in the Workshop," they said. "On the night, I don't want to dig through all this on every roof. Books in one sack. Teddies in another."

"Then I need a `total_weight` for a sack of books," said Pip, "and one for a sack of teddies, and one for socks..."

"Or one that works for all of them," said Juniper, the Head Elf of Deliveries, and drew a pair of angle brackets on the board: `< >`.

Pip wrote it. Then the post arrived: another six sacks of letters, and more on the way.

"I'm copying every name and town onto a new card," said Pip. "It's taking forever."

"Why copy it?" said Juniper. "It's already written down, in the letter. Put a bookmark on it instead."

"And if someone throws the letter away?"

"Then the bookmark points at nothing," said Juniper. "So Rust won't let anyone throw it away while you've still got a bookmark in it."

## Today you'll learn

- How to write one function that works for many types, with **generics**
- How to say what a generic type must be able to do, with a **trait bound**
- How to make a generic struct
- What a **lifetime** is, and when Rust needs you to write one

## The pipeline

```text
… ──Day 9──▶ wrapped gifts   ──Day 10──▶ Sack<T> ──▶ total weight by gift type
… ──Day 1──▶ letter sign-off ──Day 10──▶ SignOff<'a> ──▶ borrowed name and town
```

## Generics

On Day 9, every gift went in a `Box<dyn Wrappable>`, so one `Vec` could hold a mix. Today each sack holds one kind of gift, and **generics** let you write a function once and use it for any of them:

```rust
pub fn total_weight<T: Wrappable>(gifts: &[T]) -> u32
```

`T` stands for whichever type you call it with, and `: Wrappable` is a **trait bound**, which says `T` has to be `Wrappable`, so you can call `weight_kg()` on it. The `&[impl Wrappable]` on `names` is a shorter way of writing the same thing. You've been using generic types since Day 2, like `Vec<T>`, `Option<T>` and `HashMap<K, V>`, and today's `Sack<T>` is one of your own. The Rust Book covers [generic functions, structs and `impl` blocks](https://doc.rust-lang.org/book/ch10-01-syntax.html) and [trait bounds](https://doc.rust-lang.org/book/ch10-02-traits.html#traits-as-parameters).

## Lifetimes

On Day 1, `read_letter` copied the name and town out of the letter into new `String`s. Today's `SignOff` borrows them instead, with each `&str` pointing straight into the letter:

```rust
pub struct SignOff<'a> {
    pub name: &'a str,
    pub town: &'a str,
}
```

`'a` is a **lifetime**. It says a `SignOff` can't outlive the letter it borrows from, and Rust checks this when it compiles, so you can never end up with a name pointing at a letter that's gone. Most of the time Rust works lifetimes out for itself, which is why you haven't needed to write one before. When a function takes two references and gives one back, as `town_or` does, you have to say which one the answer is borrowed from. The Rust Book's chapter on [lifetimes](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html) explains how.

## Tasks

Make the tests in `tests/day_10.rs` pass. Each `todo!()` in `src/lib.rs` has a doc comment saying what it should give back. Part 1 is the generic functions and `Sack::weight`, and Part 2 is reading the sign-off at the end of a letter without copying it, which is the same job as Day 1's `extract_name` and `extract_town`.

When `town_or` passes, try deleting the `<'a>` and every `'a` from its first line, and run `cargo build`. Read what Rust says, then put them back.

When you're done, look at the last test. It checks that the name in a `SignOff` is part of the letter, and not a copy somewhere else.

## Resources

- [The Rust Book, 10.1: Generic Data Types](https://doc.rust-lang.org/book/ch10-01-syntax.html)
- [The Rust Book, 10.2: Traits](https://doc.rust-lang.org/book/ch10-02-traits.html) (the "Traits as Parameters" part)
- [The Rust Book, 10.3: Validating References with Lifetimes](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)
- [Rust by Example: Generics](https://doc.rust-lang.org/rust-by-example/generics.html)
- [Rust by Example: Lifetimes](https://doc.rust-lang.org/rust-by-example/scope/lifetime.html)
- [How tests work](../day-01/README.md#how-tests-work), a refresher from Day 1
