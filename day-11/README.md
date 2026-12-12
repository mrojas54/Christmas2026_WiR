# Day 11: All Elves on Deck

_Topic: threads, `Arc<Mutex<T>>`, and a little async_

## The story so far

_Previously: the Workshop is rebuilding its cocoa-soaked delivery system in Rust. The sacks are sorted, and Pip reads every letter with a bookmark instead of copying it out._

The day before Christmas Eve, the post room ran out of floor.

"I can't read all of these," said Pip. "Not on my own. Not by Christmas Eve."

"You won't have to," said Juniper, and rang the bell. Elves came from the wrapping room, the reindeer sheds and the kitchen.

Juniper gave each of them a pile of letters, and pointed at the tally board on the wall. "Every letter, find the town, and add one to that town on the board."

It went well for about a minute. Then two elves reached the Leeds column at the same time, both read 4, and both wrote 5.

"That should be 6," said Bramble.

Juniper took the chalk off the shelf and held it up. "One piece of chalk. If you want to write on the board, you wait for the chalk."

## Today you'll learn

- How to start a **thread**, and wait for it to finish
- Why a thread needs `move`
- How to share one thing between threads with `Arc`
- How to let threads take turns changing it with `Mutex`
- What `async` and `.await` are, and how they're different from threads

## The pipeline

```text
whole letters      ──Day 11──▶ elf threads ──▶ find town or Unknown ──▶ add 1 to the shared tally
… ──Day 2──▶ gifts ──Day 11──▶ async wrapping ──▶ wrapped gifts in the original order
```

Each elf calls `town_from_letter` on a whole letter before updating the tally. Lucy signs hers `Love, Lucy` without a town, so her letter counts under `Unknown`.

## Threads

A **thread** runs some of your code at the same time as the rest of it. [`thread::spawn`](https://doc.rust-lang.org/std/thread/fn.spawn.html) takes a closure, as on Day 4, and starts it on a new thread, and the handle it gives back lets you wait for that thread to finish.

The elves all need to add to the same tally, and that's where [`Arc`](https://doc.rust-lang.org/std/sync/struct.Arc.html) and [`Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html) come in. An `Arc` lets several threads own one thing, and a `Mutex` is the piece of chalk: a thread has to lock it before it can change what's inside, so only one can change it at a time. Together, `Arc<Mutex<T>>` lets every elf add to the same tally without two of them writing over each other. Rust won't compile code that shares data between threads unsafely, and its errors will tell you when you need `move`, an `Arc` or a `Mutex`. [The Rust Book's chapter on concurrency](https://doc.rust-lang.org/book/ch16-00-concurrency.html) goes through each of them.

## A little async

Threads are more elves, which helps when there's a lot of work to do. **Async** is one elf who starts the next present while the glue dries, which helps when there's a lot of waiting, for glue, a file, or a reply from another computer. Tomorrow's web server spends most of its time waiting for requests, so it's built on async.

An `async fn` gives back a **future**, a job that hasn't run yet, and `.await` runs it. Rust has `async` and `.await` built in, but running futures needs a **runtime**, and the most popular one is [tokio](https://docs.rs/tokio). [The Rust Book's chapter on async](https://doc.rust-lang.org/book/ch17-00-async-await.html) and [the tokio tutorial](https://tokio.rs/tokio/tutorial) explain how they fit together.

The tests use `#[tokio::test(start_paused = true)]`, which pauses tokio's clock, so a test can check that four 3-second wraps took 3 seconds, not 12, without anyone waiting.

## Tasks

The tests won't compile until you've added tokio, with the features they need:

```sh
cargo add -p day-11 tokio --features full,test-util
```

`full` turns on everything you'll need today, and `test-util` lets the tests pause the clock. Have a look at tokio's [feature flags](https://docs.rs/tokio/latest/tokio/#feature-flags) to see what else there is.

Then make the tests in `tests/day_11.rs` pass. Each `todo!()` in `src/lib.rs` has a doc comment saying what it should do. `test_town_from_letter` passes straight away, because `town_from_letter` is already written for you.

When you're done, try changing `test_lots_of_elves_wrapping` to use 100 elves. The count is still right every time.

## Resources

- [The Rust Book, 16: Fearless Concurrency](https://doc.rust-lang.org/book/ch16-00-concurrency.html), especially 16.1 (threads) and 16.3 (`Mutex` and `Arc`)
- [The Rust Book, 16.4: `Send` and `Sync`](https://doc.rust-lang.org/book/ch16-04-extensible-concurrency-sync-and-send.html)
- [The Rust Book, 17: Async and Await](https://doc.rust-lang.org/book/ch17-00-async-await.html)
- [The tokio tutorial](https://tokio.rs/tokio/tutorial)
- [std docs: `Arc`](https://doc.rust-lang.org/std/sync/struct.Arc.html) and [`Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html)
