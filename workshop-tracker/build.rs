//! Embed the numbered lesson READMEs into the tracker at build time.

use std::{
    env,
    fs::{self, File},
    io::{self, Write},
    path::PathBuf,
};

fn main() -> io::Result<()> {
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    let mut readmes = File::create(out_dir.join("day_readmes.rs"))?;

    writeln!(readmes, "[")?;
    for day in 1..=12 {
        let path = format!("../day-{day:02}/README.md");
        println!("cargo:rerun-if-changed={path}");
        let contents = fs::read_to_string(path)?;
        writeln!(readmes, "    {contents:?},")?;
    }
    writeln!(readmes, "]")
}
