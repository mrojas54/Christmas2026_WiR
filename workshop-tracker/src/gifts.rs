use crate::progress::DAY_COUNT;

pub struct Gift {
    pub name: &'static str,
    pub art: &'static [&'static str],
    pub miniature: &'static str,
}

pub const GIFTS: [Gift; DAY_COUNT] = [
    Gift {
        name: "Partridge in a pear tree",
        art: &[
            r"     .-~~~~~-.",
            r" .-~' @     @ '~-.",
            r"( @     (o>    @  )",
            r" '-.__ //)\__@__.-'",
            r"       \||/",
            r"   ~~~~~||~~~~~",
        ],
        miniature: r"(o>  @||@",
    },
    Gift {
        name: "Two turtle doves",
        art: &[
            r"      _    _  _    _",
            r"  ___( o> ( \/ ) <o )___",
            r" <___  /   \  /   \  ___>",
            r"     \/     \/     \/",
            r"  ~~~~~~~~~~~~~~~~~~~~~~",
        ],
        miniature: r"(o> \/ <o)",
    },
    Gift {
        name: "Three French hens",
        art: &[
            r"           m",
            r"       ,__(o>",
            r"   m   (____)    m",
            r",__(o>   ^^   ,__(o>",
            r"(____)        (____)",
            r"  ^^            ^^",
        ],
        miniature: r",__(o> ,__(o> ,__(o>",
    },
    Gift {
        name: "Four calling birds",
        art: &[
            r"   ~      ~      ~      ~",
            r" (o<    (o<    (o<    (o<",
            r" //\    //\    //\    //\",
            r"=V_/====V_/====V_/====V_/=",
        ],
        miniature: r"~ (o< (o< (o< (o< ~",
    },
    Gift {
        name: "Five gold rings",
        art: &[
            r"      *      *      *",
            r"  .-.  .-.  .-.  .-.  .-.",
            r" (   )(   )(   )(   )(   )",
            r"  '-'  '-'  '-'  '-'  '-'",
        ],
        miniature: r"() () () () ()",
    },
    Gift {
        name: "Six geese a-laying",
        art: &[
            r"   (o>     (o>     (o>",
            r"   )__).   )__).   )__).",
            r"  (_o___) (_o___) (_o___)",
            r"   (o>     (o>     (o>",
            r"   )__).   )__).   )__).",
            r"  (_o___) (_o___) (_o___)",
        ],
        miniature: r"(o>  (o>  (o>  o o o",
    },
    Gift {
        name: "Seven swans a-swimming",
        art: &[
            r"   _     _     _     _",
            r"  (o>   (o>   (o>   (o>",
            r" ~_)\_~~_)\_~~_)\_~~_)\_",
            r"      _     _     _",
            r"     (o>   (o>   (o>",
            r"  ~~~_)\_~~_)\_~~_)\_~~",
        ],
        miniature: r"~_)\_~~_)\_~~_)\_~",
    },
    Gift {
        name: "Eight maids a-milking",
        art: &[
            r"  o     o     o     o",
            r" /|\   /|\   /|\   /|\",
            r" /[_]  /[_]  /[_]  /[_]",
            r"  o     o     o     o",
            r" /|\   /|\   /|\   /|\",
            r" /[_]  /[_]  /[_]  /[_]",
        ],
        miniature: r"/|\ [_]  /|\ [_]",
    },
    Gift {
        name: "Nine ladies dancing",
        art: &[
            r"  \o/    <o>    \o/",
            r"   A      A      A",
            r"  <o>    \o/    <o>",
            r"   A      A      A",
            r"  \o/    <o>    \o/",
            r"   A      A      A",
        ],
        miniature: r"\o/  <o>  \o/",
    },
    Gift {
        name: "Ten lords a-leaping",
        art: &[
            r" _o/  _o/  _o/  _o/  _o/",
            r" _|\  _|\  _|\  _|\  _|\",
            r"",
            r" \o_  \o_  \o_  \o_  \o_",
            r" /|_  /|_  /|_  /|_  /|_",
        ],
        miniature: r"_o/  \o_  _o/",
    },
    Gift {
        name: "Eleven pipers piping",
        art: &[
            r" o--<  o--<  o--<  o--<",
            r" /|    /|    /|    /|",
            r" o--<  o--<  o--<  o--<",
            r" /|    /|    /|    /|",
            r"    o--<  o--<  o--<",
            r"    /|    /|    /|",
        ],
        miniature: r"o--<  o--<  o--<",
    },
    Gift {
        name: "Twelve drummers drumming",
        art: &[
            r"   o     o     o     o",
            r" /[=]\ /[=]\ /[=]\ /[=]\",
            r"   o     o     o     o",
            r" /[=]\ /[=]\ /[=]\ /[=]\",
            r"   o     o     o     o",
            r" /[=]\ /[=]\ /[=]\ /[=]\",
        ],
        miniature: r"/[=]\  /[=]\  /[=]\",
    },
];
