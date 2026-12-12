//! Day 11: All Elves on Deck
//!
//! Part 1 is threads: lots of elves working at once, sharing one tally with
//! `Arc` and `Mutex`. Part 2 is a little async, with tokio.
//!
//! Before you start, add tokio (see the Day 11 README):
//!
//! ```text
//! cargo add -p day-11 tokio --features full,test-util
//! ```
//!
//! Then replace each `todo!()` with your own code, and run:
//!
//! ```text
//! cargo test -p day-11
//! ```

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;
use tokio::time::sleep;

// --- Part 1: threads, Arc and Mutex -----------------------------------------

/// Some elves each wrap some presents, all at the same time, and add one to
/// the shared count for every present they wrap. Each elf gets their own
/// thread. Once they've all finished, give back how many got wrapped.
///
/// EDIT: Each elf adds all of its presents in one step, under one lock, not
/// one present at a time. The total is the same.
pub fn wrap_count(elves: usize, presents_each: u32) -> u32 {
    let wrapped_counter = Arc::new(Mutex::new(0));
    let mut handlers = vec![];
    for _ in 0..elves {
        let counter = Arc::clone(&wrapped_counter);
        let handler = thread::spawn(move || {
            let mut present_num = counter.lock().unwrap();
            *present_num += presents_each;
        });
        handlers.push(handler);
    }
    for handler in handlers {
        handler.join().unwrap();
    }
    *wrapped_counter.lock().unwrap()
}

/// The town from a letter's sign-off, like Day 10's `town_or`, but as a
/// `String`, so it can be sent from one thread to another.
/// (Already written for you.)
pub fn town_from_letter(letter: &str) -> String {
    letter
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .and_then(|line| line.rsplit_once(" from "))
        .map(|(_, town)| town.trim().to_string())
        .filter(|town| !town.is_empty())
        .unwrap_or_else(|| "Unknown".to_string())
}

/// Share the letters out between some elves, and have them all count how
/// many letters came from each town, on the same tally. Each elf gets their
/// own pile and their own thread. Once they've all finished, give back the
/// tally.
///
/// EDIT: This uses a producer/consumer design, not one shared tally. The main
/// thread sends the letters into a channel. The elves share the receiving end
/// behind `Arc<Mutex<_>>` and take one letter at a time, so they do not have
/// their own pile. Each elf sends its towns back on a second channel, and the
/// main thread builds the tally. The tally needs no lock.
pub fn count_towns(letters: &[String], elves: usize) -> BTreeMap<String, usize> {
    let (letter_handler_tx, letter_handler_rx) = mpsc::channel::<String>();
    let shared_letter_handler_rx = Arc::new(Mutex::new(letter_handler_rx));

    let (town_results_tx, town_results_rx) = mpsc::channel::<String>();
    let mut town_tally = BTreeMap::new();
    let mut handlers: Vec<thread::JoinHandle<()>> = vec![];
    for _ in 0..elves {
        let town_results_tx = town_results_tx.clone();
        let tmp_letter_handler_rx = Arc::clone(&shared_letter_handler_rx);
        let elf_handler: thread::JoinHandle<()> = thread::spawn(move || {
            while let Ok(shared_letter) = { tmp_letter_handler_rx.lock().unwrap().recv() } {
                town_results_tx
                    .send(town_from_letter(&shared_letter))
                    .unwrap();
            }
        });
        handlers.push(elf_handler);
    }

    drop(town_results_tx);

    for letter in letters {
        letter_handler_tx.send(letter.clone()).unwrap();
    }

    drop(letter_handler_tx);

    for town_results in town_results_rx {
        town_tally
            .entry(town_results)
            .and_modify(|e| *e += 1)
            .or_insert(1);
    }
    for elf_handler in handlers {
        elf_handler.join().unwrap();
    }
    town_tally
}

// --- Part 2: a little async -------------------------------------------------

/// Wrap a gift. The glue takes `seconds` to dry, so wait that long with
/// tokio's clock, then give back `<gift>, wrapped`.
pub async fn wrap(gift: &str, seconds: u64) -> String {
    sleep(Duration::from_secs(seconds)).await;
    format!("{gift}, wrapped")
}

/// Wrap two gifts at the same time.
pub async fn wrap_two(first: &str, second: &str, seconds: u64) -> (String, String) {
    let first_wrapper = first.to_owned();
    let second_wrapper = second.to_owned();
    let first_handler = tokio::spawn(async move { wrap(&first_wrapper, seconds).await });
    let second_handler = tokio::spawn(async move { wrap(&second_wrapper, seconds).await });

    (first_handler.await.unwrap(), second_handler.await.unwrap())
}

/// Wrap every gift at the same time. Give them back in the same order they
/// came in.
pub async fn wrap_all(gifts: Vec<String>, seconds: u64) -> Vec<String> {
    let mut wrapping_results = vec![];
    let mut wrapping_handlers = vec![];

    for gift in gifts {
        wrapping_handlers.push(tokio::spawn(async move { wrap(&gift, seconds).await }));
    }

    for handler in wrapping_handlers {
        let handler_result = handler.await.unwrap();
        wrapping_results.push(handler_result);
    }

    wrapping_results
}
