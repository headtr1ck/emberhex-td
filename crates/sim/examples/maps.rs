//! Prints every map with the way through it, for checking them by eye.

use game3_sim::hex::Hex;
use game3_sim::map::{COLS, Cell, Field, ROWS};
use game3_sim::maps::{MAPS, load};

fn main() {
    for (n, drawn) in MAPS.iter().enumerate() {
        let map = load(n);
        let field = Field::new(&map, |_| false);
        let ways: Vec<_> = map.entrances.iter().map(|e| field.way(*e)).collect();
        println!("\n{n} {} ways {:?}", drawn.name, ways.iter().map(Vec::len).collect::<Vec<_>>());
        for row in 0..ROWS {
            let line: String = (0..COLS)
                .map(|col| {
                    let hex = Hex::new(col, row);
                    let c = match map.cell(hex).unwrap() {
                        Cell::Ground => '.',
                        Cell::Path => '=',
                        Cell::Plateau => '^',
                        Cell::Rock => '#',
                        Cell::Crystal => '*',
                        Cell::Entrance => 'S',
                        Cell::Reactor => 'R',
                    };
                    let c = if ways.iter().any(|w| w.contains(&hex)) && !"SR".contains(c) { 'o' } else { c };
                    format!("{c} ")
                })
                .collect();
            println!("{}{line}", if row & 1 == 1 { " " } else { "" });
        }
    }
}
