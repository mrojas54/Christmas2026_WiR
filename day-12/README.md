# Day 12: Christmas Eve

_Topic: a project, with an [axum](https://docs.rs/axum) web server and a [clap](https://docs.rs/clap) command-line tool_

## The story so far

_Previously: the Workshop is rebuilding its cocoa-soaked delivery system in Rust. Every elf in the building is reading letters, and the tally is right every time._

It was Christmas Eve, and the letters hadn't stopped.

"We can't keep carrying sacks of post in from the yard," said Bramble. "Can't the children just tell us?"

So Pip put up a web page. A child types their name, their town, how old they are and what they'd like, and presses send. The letter arrives at the Workshop before the child has let go of the mouse.

"And the elves?" asked Juniper.

"They've got a tool for that," said Pip. "Check the list. Wrap everything. Load the sleigh. Print the manifest. One command each."

Juniper looked at the clock. "Then you'd better build it. Clementine leaves at midnight."

## Today is different

There are **no tests today**. Day 12 is a project, and the Workshop is adding a new feature: letters now go online. Children send their letters through a web form, and it's your job to get each one from the form all the way to the sleigh, using everything from Days 1 to 11. How you build it, and how far you take it, is up to you.

You get a starter with two programs that already work:

- **`server`**, the Workshop's web server, built with axum. It has a "Dear Santa" form for children, and an API for the elves.
- **`workshop`**, the elves' command-line tool, built with clap. It doesn't do any of the work itself: it sends requests to the server, and prints what comes back.

## The pipeline

Your job is to build the rest of the pipeline into the server, and a command for each step into `workshop`.

```text
web form ──Day 12──▶ letters online ──▶ Workshop server ──▶ manifest and overview
 child's browser            Workshop server                 elf's terminal
┌────────────────┐        ┌───────────────────────┐        ┌───────────────────┐
│ Dear Santa...  │ ─────▶ │ Arc<Mutex<Workshop>>  │ ◀───── │ workshop letters  │
└────────────────┘  form  │                       │  API   │ workshop check    │
                          │ letters → check list  │        │ workshop wrap     │
                          │ → choose → wrap       │        │ workshop load     │
                          │ → load → manifest     │        │ workshop manifest │
                          └───────────────────────┘        └───────────────────┘
```

## Getting started

You need two terminals, both in the root folder of the repository.

**In the first terminal**, start the server:

```sh
cargo run -p day-12 --bin server
```

You'll see `The Workshop is open at http://127.0.0.1:7878`, and you can leave it running. (To stop it, press `Ctrl+C`. You'll need to stop it and run it again whenever you change the server's code.)

**In your browser**, go to <http://127.0.0.1:7878>, fill in the form and send a letter.

**In the second terminal**, ask the server what's arrived:

```sh
cargo run -p day-12 --bin workshop -- letters
```

Everything after the `--` goes to `workshop`, not to `cargo`, so try `-- --help` too.

You should see the 51 letters that were already waiting (they're in `data/letters.json`), and yours at the end.

> **Port 7878 already in use?** Something else on your computer is using it, so change `7878` in `src/bin/server.rs` to another number, and use `--server http://127.0.0.1:<your number>` with `workshop`.

## A tour of the starter

| File                      | What's in it                                                                                                                                                 |
| ------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `src/lib.rs`              | Code that both programs share: the `Letter` type, the `Workshop` that the server keeps everything in, and `escape_html`. Most of your pipeline will go here. |
| `src/bin/server.rs`       | The server: three routes, written out with lots of comments.                                                                                                 |
| `src/bin/workshop.rs`     | The `workshop` tool: one command, `letters`.                                                                                                                 |
| `static/letter_form.html` | The "Dear Santa" form.                                                                                                                                       |
| `data/`                   | The letters that were already here, the naughty list, the address book and the chimney record. See [The data](#the-data).                                    |

A crate can have one library (`src/lib.rs`) and as many programs as you like (`src/bin/*.rs`). Each program uses the library like any other crate (`use day_12::Letter;`), which is how the server and `workshop` can both use `Letter`, without either one having its own copy.

### axum, in a few lines

```rust
let app = Router::new()
    .route("/", get(letter_form))
    .route("/letters", get(list_letters).post(send_letter))
    .with_state(workshop);
```

- A **router** says which function handles which request: a path (`/letters`), and a method (`get`, `post`).
- Each of those functions is a **handler**: an `async fn` (Day 11). Whatever it returns is sent back, as `Html`, `Json`, plain text, and so on.
- A handler's arguments are **extractors**. axum fills them in from the request: `State` is the shared `Workshop`, `Form` reads a form, `Json` reads JSON, and [`Path`](https://docs.rs/axum/latest/axum/extract/struct.Path.html) reads parts of the path, like the town and name in `/children/{town}/{name}`.
- To send back an error, return a `Result`: `Err((StatusCode::NOT_FOUND, "not on the list".to_string()))` sends a 404 with that message.

The [axum docs](https://docs.rs/axum) have a short example for each of these.

### clap, in a few lines

```rust
#[derive(Subcommand)]
enum Command {
    /// List every letter that's arrived.
    Letters,
}
```

Each variant is a command (`workshop letters`), and its doc comment is its help text. A variant with fields takes arguments: `Check { name: String, town: String }` is `workshop check Maya Leeds`. The [clap derive tutorial](https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html) shows the rest.

### reqwest, in a few lines

`workshop` sends requests with [reqwest](https://docs.rs/reqwest):

```rust
let letters: Vec<Letter> = client
    .get(server.join("letters")?)   // GET http://127.0.0.1:7878/letters
    .send()
    .await?
    .error_for_status()?             // a 404 or 500 becomes an Err
    .json()                          // read the JSON into a Vec<Letter>
    .await?;
```

Use `client.post(...)` for a `POST`.

## The data

There's a lot more data than on the other days, and it's messier, as real data usually is.

- **`letters.json`**: 51 letters. Some children didn't say what they wanted, some wished for things the Workshop doesn't make, and some wrote their wish in capitals. There are two Sams and two Bens, in different towns.
- **`naughty_list.csv`**: how each child has behaved, with a reason when it's complicated. Not every child who wrote is on it.
- **`santa_reference_book_of_addresses.csv`**: name, town and address. Not every child is in it.
- **`chimney_record.csv`**: the chimney width at each address. Some widths are blank, because there's no chimney, and some addresses aren't in the record at all.

## The build

The pipeline has six steps, and each one should be a route on the server and a command in `workshop` (the last one is a web page). You choose the names, the URLs and what each one sends back, and every step uses something you've done on an earlier day. After each step, restart the server and try your command. You can open any `GET` route straight in your browser, too.

1. **Check the list.** Look a child up on the naughty list, and say how they've behaved, or that they aren't on it. (Days 2, 5 and 8)
2. **Choose the gift.** Everyone gets what they wished for, if it's something the Workshop makes: socks, a teddy, a book, a kite or a bike. If they didn't say, or the Workshop doesn't make it, they get a gift for their age: a teddy up to age 4, a book from 5 to 8, and socks from 9 up. Naughty children get the gift for their age, whatever they wished for, and children who aren't on the list get the benefit of the doubt. (Days 5 and 9)
3. **Wrap.** Choose and wrap a gift for every letter that hasn't got one yet, and give each one a gift tag. (Day 9)
4. **Load the sleigh.** Clementine can pull 140 kg tonight. Load the heaviest presents first, and keep trying lighter ones while there's room. (Day 4)
5. **The manifest.** For every present on the sleigh, find the address and decide whether it goes down the chimney or through the front door. List the deliveries, the children who need checking (with the reason and what to do), and the presents left behind. (Days 5 to 8)
6. **The overview.** A web page with every child, their town, their wish, their behaviour, their present, and how far it's got. Use `escape_html` on anything a child typed. (Day 9's `Display` is handy for each stage.)

Two things that will save you some time:

- Load the CSV files once, when the Workshop opens, and keep them in the `Workshop` struct. `include_str!` reads a file into your program when it compiles, as the tests did on Days 5 to 8.
- The `Workshop` is shared between requests, so everything in it has to be safe to send between threads. A `Box<dyn Wrappable>` isn't, so store each wrapped present as plain data, such as a struct with the child, the gift's name, its label, its weight and its width.

### Is it right?

Using the 51 letters that were already waiting, with nobody else's added:

- 51 presents are wrapped, weighing 153 kg altogether. Sam from Leeds is naughty, so gets a book, not a bike, and Élodie gets socks, not a pony.
- 38 presents go on the sleigh, at exactly 140 kg, and 13 are left behind.
- Of the 38, 34 can be delivered, 14 down a chimney and 20 through the front door. Adam, Maya, Jacob and Rosa aren't in the address book, so they need checking.

Then send some letters of your own, and see what changes.

## Tidy it up

Before you share your project, run the two tools that every Rust project uses:

```sh
cargo fmt
cargo clippy -p day-12
```

[rustfmt](https://rust-lang.github.io/rustfmt/) lays your code out in the [standard Rust style](https://doc.rust-lang.org/style-guide/), so anyone who has read Rust before can read yours without getting used to a new layout, and nobody has to argue about where the brackets go. [Clippy](https://doc.rust-lang.org/clippy/) is a linter: it catches common mistakes, and code that works but could be simpler or faster, and each warning links to an explanation in [the list of lints](https://rust-lang.github.io/rust-clippy/master/index.html). Most Rust projects run both on every pull request. [The Rust Book's appendix on development tools](https://doc.rust-lang.org/book/appendix-04-useful-development-tools.html) has more on each.

## Write a README

Your project needs its own README, so that someone who has never seen it can run it. Write it in `day-12/MY_WORKSHOP.md`. It should say:

- What your project does.
- How to start the server and use `workshop`, with the exact commands to run, and what you should see.
- Every route and every command, and what each one does.
- Anything you chose to do differently, and why.
- Any stretch goals you did, and how to try them.

Test it by following your own instructions from the start, in a new terminal, as if you'd never seen the code. [Make a README](https://www.makeareadme.com/) has some good advice.

## Things to watch out for

- **Don't hold the lock across an `.await`.** In a handler, lock the `Workshop`, do what you need, and let the lock go, all without an `.await` in the middle. A `std::sync::Mutex` lock isn't `Send`, so if you hold one while waiting, the handler won't compile, and you'll get the long error below. None of today's handlers need to wait for anything, so this only matters if you add something that does.
- **If a handler won't compile with a long error about `Handler`**, it's usually one of two things: `Form` or `Json` isn't the last argument (they read the body of the request, so they have to go last), or something in your handler isn't `Send`. axum's [`#[debug_handler]`](https://docs.rs/axum/latest/axum/attr.debug_handler.html) can give you a much clearer error. It needs the `macros` feature: `cargo add -p day-12 axum --features macros`.
- **Names with spaces or accents**, like `Zoë May`, have to be encoded to go in a URL. If you build URLs with `format!`, they'll break, but reqwest's [`Url::path_segments_mut`](https://docs.rs/url/latest/url/struct.Url.html#method.path_segments_mut) encodes each part for you.
- **Restart the server** after every change to its code. The letters sent through the form are only kept in memory, so they're gone when it stops (see the stretch goals).

## Stretch goals

Done, with time to spare? Pick one or two, or come up with your own.

- **A database.** Keep the letters, and everything else, in SQLite with [sqlx](https://docs.rs/sqlx), so nothing is lost when the server stops. (Saving the `Workshop` to a JSON file is a smaller first step.)
- **maud.** Build the overview with [maud](https://maud.lambda.xyz/), which writes HTML with a Rust macro and escapes what children typed for you.
- **A terminal dashboard.** Turn `workshop` into a live dashboard for the elves with [ratatui](https://ratatui.rs/).
- **askama and htmx.** Move the HTML into templates with [askama](https://docs.rs/askama), and use [htmx](https://htmx.org/) to update parts of the page without reloading it.
- **Live updates.** Have the overview update as soon as a letter arrives, with [server-sent events](https://docs.rs/axum/latest/axum/response/sse/index.html).
- **Tests.** axum routers can be tested without starting a server. See the [testing example](https://github.com/tokio-rs/axum/tree/main/examples/testing).
- **Add in more tests.** Write additional tests for your server and commands to ensure they behave correctly in different scenarios. How do you add in tests for edge cases, invalid input, or concurrent requests?
- **Two sleighs.** Turnip can take whatever Clementine leaves behind.
- **More gifts.** Add a new type that's `Wrappable`. How much of your code did you have to change?
- **Send letters from the command line.** A `workshop send` command, for the elves who answer the phone.
- **Make it look nice.** It's Christmas, after all.
- **Add in tracing.** Use the [tracing](https://docs.rs/tracing) crate to add structured logging to your server and commands and help you debug in the future. I have written a [guide on using tracing](https://www.carolinemorton.co.uk/blog/rust-tracing-logging-fundamentals/) here for reference.
- **Play around with errors.** Experiment with different ways your server and commands can fail, and how to handle them gracefully. You might want to use anyhow for error handling, instead of the standard `Result` type. See a blog on this here: [Error handling in Rust with anyhow](https://www.carolinemorton.co.uk/blog/rust-error-handling-anyhow-thiserror/).

## When you're done

Check that `cargo fmt` and `cargo clippy` are happy, and that someone could run your project from `MY_WORKSHOP.md` alone. Then take a screenshot of your overview page, and share it, with a link to your PR, in the Day 12 thread in [the challenge Discussions](https://github.com/CarolineMorton/Christmas2026_WiR/discussions). We'd love to see how far you got.

## Resources

- [docs.rs/axum](https://docs.rs/axum), and the [axum examples](https://github.com/tokio-rs/axum/tree/main/examples)
- [The clap derive tutorial](https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html)
- [docs.rs/reqwest](https://docs.rs/reqwest)
- [The tokio tutorial](https://tokio.rs/tokio/tutorial)
- [The Rust Book, 21: Building a Multithreaded Web Server](https://doc.rust-lang.org/book/ch21-00-final-project-a-web-server.html), which builds a web server from scratch, without axum, on the same port
