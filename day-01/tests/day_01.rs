//! Tests for Day 1. You don't need to change this file.
//! Run them with: cargo test -p day-01

use day_01::*;

#[test]
fn test_tidies_a_messy_name() {
    let got = clean_name("  zOË   mAY ");
    assert_eq!(got, "Zoë May", "Pip expected 'Zoë May' but got '{got}'");
}

#[test]
fn test_tidies_a_name_in_capitals() {
    let got = clean_name("MAYA");
    assert_eq!(got, "Maya", "Pip expected 'Maya' but got '{got}'");
}

#[test]
fn test_an_empty_letter_is_fine() {
    let got = clean_name("   ");
    assert_eq!(
        got, "",
        "A letter with only spaces should give an empty name, but got '{got}'"
    );
}

#[test]
fn test_finds_the_town() {
    let got = extract_town("Love, Ada from  Tromsø  ");
    assert_eq!(
        got, "Tromsø",
        "Pip expected the town 'Tromsø' (without the spaces) but got '{got}'"
    );
}

#[test]
fn test_uses_the_last_from() {
    let got = extract_town("Love, Sam from Bury from Leeds");
    assert_eq!(
        got, "Leeds",
        "When ' from ' appears twice, the town comes after the last one. Expected 'Leeds' but got '{got}'"
    );
}

#[test]
fn test_no_town_means_unknown() {
    let got = extract_town("Love, a mystery");
    assert_eq!(
        got, "Unknown",
        "There's no ' from ' here, so the town should be 'Unknown', but got '{got}'"
    );
    let got = extract_town("");
    assert_eq!(
        got, "Unknown",
        "An empty sign-off should give 'Unknown', but got '{got}'"
    );
}

#[test]
fn test_finds_the_name() {
    let got = extract_name("Love, zoë   may from Tromsø");
    assert_eq!(
        got, "Zoë May",
        "Pip expected the name 'Zoë May' but got '{got}'"
    );
}

#[test]
fn test_finds_the_name_without_a_town() {
    let got = extract_name("Love, ada");
    assert_eq!(
        got, "Ada",
        "There's no ' from ' here, so the whole name is 'Ada', but got '{got}'"
    );
}

#[test]
fn test_finds_the_name_without_love() {
    let got = extract_name("MAYA");
    assert_eq!(
        got, "Maya",
        "There's no 'Love,' here, just a name. Pip expected 'Maya' but got '{got}'"
    );
}

#[test]
fn test_no_name_means_unknown() {
    let got = extract_name("Love, from Leeds");
    assert_eq!(
        got, "Unknown",
        "There's no name before ' from ', so it should be 'Unknown', but got '{got}'"
    );
    let got = extract_name("");
    assert_eq!(
        got, "Unknown",
        "An empty sign-off should give 'Unknown', but got '{got}'"
    );
}

#[test]
fn test_reads_a_whole_letter() {
    let letter = "Dear Santa,\n\
                  I have been very good this year.\n\
                  Please may I have a pony.\n\
                  \n\
                  Love, zoë may from Tromsø";
    let got = read_letter(letter);
    assert_eq!(
        got, "name: Zoë May, town: Tromsø",
        "Pip expected 'name: Zoë May, town: Tromsø' but got '{got}'"
    );
}

#[test]
fn test_skips_blank_lines_at_the_end() {
    let letter = "Dear Santa,\nA bike please.\nLove, Sam from Leeds\n\n   \n";
    let got = read_letter(letter);
    assert_eq!(
        got, "name: Sam, town: Leeds",
        "The sign-off is the last line that isn't blank. Expected 'name: Sam, town: Leeds' but got '{got}'"
    );
}

#[test]
fn test_reads_a_one_line_letter() {
    let got = read_letter("MAYA");
    assert_eq!(
        got, "name: Maya, town: Unknown",
        "This letter is just one line. Expected 'name: Maya, town: Unknown' but got '{got}'"
    );
}

#[test]
fn test_reads_an_empty_letter() {
    let got = read_letter("");
    assert_eq!(
        got, "name: Unknown, town: Unknown",
        "An empty letter has no name or town. Expected 'name: Unknown, town: Unknown' but got '{got}'"
    );
}

#[test]
fn test_makes_a_record() {
    let got = make_record("Zoë", "Tromsø");
    assert_eq!(
        got, "name: Zoë, town: Tromsø",
        "Pip expected 'name: Zoë, town: Tromsø' but got '{got}'"
    );
}

#[test]
fn test_capitalises_a_word() {
    let got = capitalise("zOË");
    assert_eq!(got, "Zoë", "Pip expected 'Zoë' but got '{got}'");
}

#[test]
fn test_capitalises_names_beyond_ascii() {
    let got = capitalise("SIOBHÁN");
    assert_eq!(got, "Siobhán", "Expected 'Siobhán' but got '{got}'");
    let got = capitalise("élodie");
    assert_eq!(got, "Élodie", "Expected 'Élodie' but got '{got}'");
}

#[test]
fn test_capitalises_a_char_that_uppercases_to_several_chars() {
    // 'ß' uppercases to "SS", and the 'ﬁ' ligature uppercases to "FI".
    let got = capitalise("ßA");
    assert_eq!(got, "SSa", "Expected 'SSa' but got '{got}'");
    let got = capitalise("ﬁona");
    assert_eq!(got, "FIona", "Expected 'FIona' but got '{got}'");
}

#[test]
fn test_lowercases_the_rest_with_unicode_rules() {
    // Greek final sigma: the trailing 'Σ' should lowercase to 'ς', not 'σ'.
    let got = capitalise("ΟΔΟΣ");
    assert_eq!(got, "Οδος", "Expected 'Οδος' but got '{got}'");
}

#[test]
fn test_capitalises_an_empty_word() {
    let got = capitalise("");
    assert_eq!(got, "", "An empty word should stay empty, but got '{got}'");
}
