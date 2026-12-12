# Day 9: Everything Must Be Wrapped

_Topic: traits and trait objects_

## The story so far

_Previously: the Workshop is rebuilding its cocoa-soaked delivery system in Rust. Juniper has a report of every town, in order, and the reindeer have planned their route._

Pip opened the next pile of letters and frowned.

"Maya wants a kite. A red one. And Theo wants a bike."

"So?" said Bramble, the elder elf.

"So `GiftKind` is an enum," said Pip. "Teddy, Socks, Book. There's no kite. Every time someone wants something new, I'll have to change the enum, and every `match` on it, all over the code."

Bramble wasn't listening. They were reading the Workshop rules, pinned above the door. "Rule one," they said. "Everything that leaves the Workshop must be wrapped."

"A bike?" said Pip.

"Everything."

Juniper laughed. "Then that's your answer. Stop asking _which_ gift it is. Ask what every gift can do. Can it be named? Weighed? Measured? Wrapped? Anything that can do those things is a gift, whatever it is."

## Today you'll learn

- What a **trait** is, and how to implement one for your own types
- How to give a trait **default methods**, and how to override them
- How `Display`, the trait behind `{}`, works
- How to keep different types in one `Vec` with `Box<dyn Trait>`
- When to use an enum, and when to use a trait

## The pipeline

```text
… ──Day 2──▶ Gift ──Day 9──▶ Wrappable ──▶ wrap and tag ──▶ loaded sleigh
                                              ├──▶ kite, book or socks ──▶ plain paper
                                              ├──▶ teddy               ──▶ tissue paper
                                              └──▶ bike                ──▶ a bow
```

## Traits: what a type can do

Since Day 2, the kinds of gift have been an enum. An enum works well when you know every case up front, but every time a child wants something new, the enum has to change, and so does every `match` on it.

A **trait** works the other way round: instead of listing the gifts, it lists what a gift can do:

```rust
pub trait Wrappable {
    fn name(&self) -> String;
    fn weight_kg(&self) -> u32;
    fn width_cm(&self) -> u32;
}
```

Each line is a promise that anything `Wrappable` has a `name`, a `weight_kg` and a `width_cm`. The trait doesn't say how, so each type keeps its promise in its own `impl` block:

```rust
pub struct Socks;

impl Wrappable for Socks {
    fn name(&self) -> String {
        "a pair of socks".to_string()
    }

    fn weight_kg(&self) -> u32 {
        1
    }

    fn width_cm(&self) -> u32 {
        10
    }
}
```

(`pub struct Socks;` is a struct with no fields, because a pair of socks doesn't need any. A `Book` has a `title`, so it does.)

If you leave one out, Rust tells you which:

```text
error[E0046]: not all trait items implemented, missing: `weight_kg`, `width_cm`
   --> day-09/src/lib.rs:131:1
    |
 44 |     fn weight_kg(&self) -> u32;
    |     --------------------------- `weight_kg` from trait
...
 47 |     fn width_cm(&self) -> u32;
    |     -------------------------- `width_cm` from trait
...
131 | impl Wrappable for Kite {
    | ^^^^^^^^^^^^^^^^^^^^^^^ missing `weight_kg`, `width_cm` in implementation
```

Adding a new gift means adding a new type and its `impl`, without touching any of the code that's already there.

### Default methods

A trait can also give a method a body, called a **default**, which every type gets unless it writes its own.

```rust
pub trait Wrappable {
    // ...
    fn paper(&self) -> Paper {
        Paper::Plain
    }
}
```

Most gifts go in plain paper, so they don't need to say anything. A teddy goes in tissue paper, so `impl Wrappable for Teddy` writes its own `paper`, and that one wins. That's called **overriding** the default.

A default method can call the trait's other methods with `self`. Today's `label` builds its text from `self.name()` and `self.paper()`, so a teddy's label says "tissue paper" without the teddy having to write its own `label`.

### You've been using traits already

`Debug`, `Clone`, `PartialEq`, and serde's `Serialize` and `Deserialize` are all traits, and `#[derive(...)]` writes the `impl` for you. [`Display`](https://doc.rust-lang.org/std/fmt/trait.Display.html), the trait behind `{}` and `.to_string()`, can't be derived, because only you know how your type should look to a person. Today you'll write one for `Paper`, and the `Display` docs have an example to follow.

## A sack of different gifts

A `Vec` can only hold one type, and a `Teddy` and a `Bike` are different types, even though both are `Wrappable`. To keep them in one `Vec`, each gift goes in a `Box<dyn Wrappable>`, called a **trait object**. It means "some type that's `Wrappable`", and when you call one of the trait's methods on it, Rust runs the right one for whatever's inside. That's how today's `Present` keeps its gift. [The Rust Book's chapter on trait objects](https://doc.rust-lang.org/book/ch18-02-trait-objects.html) explains how this works.

## Enum or trait?

Use an enum when you know every case up front, like Day 2's `Behaviour`, and you want `match` to check you've handled them all. Use a trait when new kinds keep turning up, like the gifts children ask for, and you want to add one without changing the code that's already there.

Tomorrow there's a third way to use a trait, with **generics**.

## Tasks

Make the tests in `tests/day_09.rs` pass. Each `todo!()` in `src/lib.rs` has a doc comment saying what it should give back.

The tests won't compile until you've added two new gifts, each with its own `impl Wrappable`. A `Kite` has a `colour` (a `String`), and it's called `a red kite` (or whatever colour it is), weighs 1 kg and is 80 cm wide. A `Bike` has no fields, and it's called `a bike`, weighs 12 kg and is 150 cm wide. Nobody can wrap a bike, so it gets `Paper::JustABow`. If you put `todo!()` in each of their methods to start with, the tests will compile and you can work through the rest one at a time.

The sleigh is back from Day 4, and `total_weight` and `load_heaviest_first` do the same jobs as they did then. On Day 4, every gift was a `Gift` struct, so you read its `weight_kg` field. Today each gift is a different type, and the only thing they have in common is the trait, so you call its `weight_kg()` method instead, and Rust runs the right one for whatever is in the box.

When you're done, look at the gift tags the tests expect. There are five different types in one sack, and every one is wrapped (or has a bow on it).

## Resources

- [The Rust Book, 10.2: Traits](https://doc.rust-lang.org/book/ch10-02-traits.html)
- [The Rust Book, 18.2: Using Trait Objects](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)
- [Rust by Example: Traits](https://doc.rust-lang.org/rust-by-example/trait.html)
- [Rust by Example: `dyn`](https://doc.rust-lang.org/rust-by-example/trait/dyn.html)
- [std docs: `fmt::Display`](https://doc.rust-lang.org/std/fmt/trait.Display.html)
