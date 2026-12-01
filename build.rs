//! Auto-discovers solutions so adding a day needs no manual registration.
//!
//! Scans `src/aocYYYY/dayN.rs` and generates `$OUT_DIR/days.rs`, which contains
//! one `pub mod aocYYYY { pub mod dayN; ... }` per year plus a `YEARS` map.
//! Each `dayN.rs` must define `pub struct DayN` implementing `common::day::Day`.
//! Files not named exactly `dayN.rs` (e.g. `day12_abandoned.rs`) are ignored.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::{env, fs, path::Path};

fn main() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    println!("cargo:rerun-if-changed=src");

    let mut years: BTreeMap<u16, Vec<u8>> = BTreeMap::new();
    for entry in fs::read_dir(&src).unwrap().flatten() {
        let name = entry.file_name().into_string().unwrap();
        let Some(year) = name.strip_prefix("aoc").and_then(|y| y.parse().ok()) else {
            continue;
        };
        println!("cargo:rerun-if-changed=src/{name}");
        let mut days: Vec<u8> = fs::read_dir(entry.path())
            .unwrap()
            .flatten()
            .filter_map(|f| {
                let f = f.file_name().into_string().ok()?;
                f.strip_prefix("day")?.strip_suffix(".rs")?.parse().ok()
            })
            .collect();
        days.sort();
        years.insert(year, days);
    }

    let mut out = String::new();
    for (year, days) in &years {
        writeln!(out, "pub mod aoc{year} {{").unwrap();
        for day in days {
            let path = src.join(format!("aoc{year}/day{day}.rs"));
            writeln!(out, "    #[path = {:?}]\n    pub mod day{day};", path.display().to_string()).unwrap();
        }
        writeln!(out, "}}\n").unwrap();

        writeln!(out, "const DAYS_{year}: phf::Map<u8, &'static dyn crate::common::day::Day> = phf::phf_map! {{").unwrap();
        for day in days {
            writeln!(out, "    {day}u8 => &aoc{year}::day{day}::Day{day},").unwrap();
        }
        writeln!(out, "}};\n").unwrap();
    }

    writeln!(out, "pub const YEARS: phf::Map<u16, phf::Map<u8, &'static dyn crate::common::day::Day>> = phf::phf_map! {{").unwrap();
    for year in years.keys() {
        writeln!(out, "    {year}u16 => DAYS_{year},").unwrap();
    }
    writeln!(out, "}};").unwrap();

    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("days.rs"), out).unwrap();
}
