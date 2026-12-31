//! The game in words, for whoever wants to play it without a picture: `play LEVEL [options] < moves`.
//!
//! It reads moves from its input, one a line, does them in order and tells what happens. The same
//! moves always give the same game: write them into a file, look how far you get, and add more.
//!
//!   build pulse 4 2     a tower on column 4, row 2       aim 3 strongest   (first last strongest closest)
//!   better 3 [form]     raise tower 3 (see below)        power lance 4 5   (lance stasis surge aegis)
//!   sell 3              sell tower 3                     call              send the next wave now
//!   wait 5              let 5 seconds go by              next              until the next wave begins
//!   map                 draw the field                   waves             who is still to come
//!   towers              what stands, and what it did     shop              all prices
//!
//! `better` takes a second number on two steps: to level 4 it is the path (0, 1, or 2 if there is mastery),
//! to level 5, for the towers that have one, the ending of that path (0 or 1).
//!
//! Options: `mastery=N` (0 to 5, all towers), `research=N` (0 to 5, all), `powers=N` (0 to 4).

use std::io::BufRead;

use game3_sim::hex::Hex;
use game3_sim::kinds::{HARMS, TOWERS, Tower};
use game3_sim::levels::{LEVELS, setup, unlocked};
use game3_sim::map::{COLS, Cell, ROWS};
use game3_sim::perks::Perks;
use game3_sim::powers::POWERS;
use game3_sim::sim::{AIMS, Event, Phase, Sim};

fn map(sim: &Sim) {
    let ways: Vec<Hex> = sim.setup.map.entrances.iter().flat_map(|e| sim.field.way(*e)).collect();
    println!("     {}", (0..COLS).map(|c| format!("{c:^4}")).collect::<String>());
    for row in 0..ROWS {
        let mut line = format!("{row:3}  {}", if row % 2 == 1 { "  " } else { "" });
        for col in 0..COLS {
            let hex = Hex::new(col, row);
            let way = ways.contains(&hex);
            line += &match (sim.tower_at(hex), sim.setup.map.cell(hex)) {
                (Some(t), _) => format!("{}{:<2}", t.kind.spec().id[..1].to_uppercase(), t.id),
                (_, Some(Cell::Entrance)) => "IN ".into(),
                (_, Some(Cell::Reactor)) => "RE ".into(),
                (_, Some(Cell::Plateau)) => " . ".into(),
                (_, Some(Cell::Ground)) if way => " + ".into(),
                (_, Some(Cell::Ground)) => " _ ".into(),
                (_, Some(Cell::Path)) => " = ".into(),
                _ => " # ".into(),
            };
            line += " ";
        }
        println!("{line}");
    }
    println!("  . and _ can be built on (_ is open ground: they walk there, + is their way now), = canyon path, # nothing");
    println!("  odd rows lie half a hex to the right; neighbours are one hex apart");
}

fn waves(sim: &Sim) {
    for (n, w) in sim.setup.waves.iter().enumerate().skip(sim.wave).take(5) {
        let mut all: Vec<String> = vec![];
        for e in game3_sim::kinds::ENEMIES {
            let count = w.0.iter().filter(|g| g.enemy == e && g.alpha <= 1.0).map(|g| g.count).sum::<u32>();
            if count > 0 {
                let s = e.spec();
                let mut marks = vec![];
                if s.flies {
                    marks.push("flies".to_string());
                }
                if s.armour > 0.0 {
                    marks.push(format!("armour {:.0}", s.armour));
                }
                marks.extend(HARMS.iter().filter(|h| e.takes(**h) == 0.0).map(|h| format!("immune to {h:?}").to_lowercase()));
                all.push(format!(
                    "{count} {}{}",
                    s.name,
                    if marks.is_empty() { String::new() } else { format!(" [{}]", marks.join(", ")) }
                ));
            }
        }
        for g in w.0.iter().filter(|g| g.alpha > 1.0) {
            let (name, about) = g.breed.told();
            all.push(format!("led by a {} {} ({about})", name.to_uppercase(), g.enemy.spec().name));
        }
        println!("  wave {}: {}", n + 1, all.join(", "));
    }
}

fn step(sim: &mut Sim, worst: &mut f32) {
    sim.step();
    for c in &sim.creatures {
        *worst = worst.max(c.progress());
    }
    for e in std::mem::take(&mut sim.events) {
        match e {
            Event::WaveStarted(n) => {
                println!(
                    "[{:4} s] WAVE {} of {} begins. {} ember, reactor {}, {} creatures left. (the last one got {:.0}% of the way)",
                    sim.ticks / 30,
                    n + 1,
                    sim.setup.waves.len(),
                    sim.ember,
                    sim.integrity,
                    sim.creatures.len(),
                    worst.clamp(0.0, 1.0) * 100.0
                );
                *worst = 0.0;
            }
            Event::Leaked { enemy, bite } => {
                println!("[{:4} s] {} got through: -{bite}, reactor {}", sim.ticks / 30, enemy.spec().name, sim.integrity)
            }
            Event::Boss(e, alpha) => println!(
                "[{:4} s] BOSS: {}{}",
                sim.ticks / 30,
                alpha.map_or(String::new(), |b| b.told().0.to_string() + " "),
                e.spec().name
            ),
            Event::Won => println!("[{:4} s] WON with {} stars", sim.ticks / 30, sim.stars()),
            Event::Lost => println!("[{:4} s] LOST in wave {}", sim.ticks / 30, sim.wave),
            _ => {}
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let level = args.first().and_then(|a| a.parse::<usize>().ok()).filter(|n| (1..=LEVELS.len()).contains(n)).expect("which level?") - 1;
    let option = |name: &str| args.iter().find_map(|a| a.strip_prefix(name)?.strip_prefix('=')?.parse::<u8>().ok()).unwrap_or(0);
    let powers = POWERS.map(|p| if level >= p.spec().after { option("powers") } else { 0 });
    let mut sim = Sim::new(setup(level, Perks { mastery: [option("mastery"); 13], ranks: [option("research"); 10], powers }));
    let l = &LEVELS[level];
    println!("LEVEL {}: {}. {}\n{} waves, {} ember, reactor {}.", level + 1, l.name, l.briefing, l.waves, sim.ember, sim.integrity);
    println!("Stars: one for surviving, two for losing nothing, three if there were also never more than {} towers.", sim.setup.few);
    map(&sim);
    waves(&sim);
    let mut worst = 0.0;
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let words: Vec<&str> = line.split('#').next().unwrap_or("").split_whitespace().collect();
        let Some(what) = words.first() else { continue };
        let number = |n: usize| words.get(n).and_then(|w| w.parse::<i32>().ok()).unwrap_or(0);
        if matches!(sim.phase, Phase::Won | Phase::Lost) {
            println!("it is over: `{line}` was not done");
            break;
        }
        match *what {
            "build" => match words.get(1).and_then(|w| Tower::from_id(w)) {
                Some(t) if unlocked(t, level) => match sim.build(t, Hex::new(number(2), number(3))) {
                    Ok(id) => println!("  {} is tower {id}, {} ember left", t.spec().name, sim.ember),
                    Err(e) => println!("  NOT BUILT ({e:?}): {line}, {} ember", sim.ember),
                },
                _ => println!("  no such tower yet: {line}"),
            },
            "better" => match sim.better(number(1) as u32, number(2) as u8) {
                Ok(()) => {
                    println!("  tower {} is now level {}, {} ember left", number(1), sim.tower(number(1) as u32).unwrap().level, sim.ember)
                }
                Err(e) => println!("  NOT BETTERED ({e:?}): {line}, {} ember", sim.ember),
            },
            "sell" => {
                sim.sell(number(1) as u32);
                println!("  sold, {} ember", sim.ember);
            }
            "aim" => {
                let aim = AIMS.iter().find(|a| words.get(2).is_some_and(|w| a.1.eq_ignore_ascii_case(w)));
                match aim {
                    Some(a) => sim.aim(number(1) as u32, a.0),
                    None => println!("  no such aim: {line}"),
                }
            }
            "power" => {
                let power = POWERS.into_iter().find(|p| words.get(1) == Some(&p.spec().id));
                let done = power.is_some_and(|p| sim.power(p, Hex::new(number(2), number(3)).centre()));
                println!("  {line}: {}", if done { "done" } else { "not there or not charged" });
            }
            "call" => {
                if sim.can_call() {
                    sim.call_wave();
                    println!("  called");
                } else {
                    println!("  the next wave can't be called yet");
                }
            }
            "wait" => (0..number(1) * 30).for_each(|_| step(&mut sim, &mut worst)),
            "next" => {
                let now = sim.wave;
                if sim.phase == Phase::Before {
                    sim.call_wave();
                } else {
                    while sim.wave == now && sim.phase == Phase::Fighting {
                        step(&mut sim, &mut worst);
                    }
                }
            }
            "map" => map(&sim),
            "waves" => waves(&sim),
            "towers" => {
                for t in &sim.towers {
                    let next =
                        if t.level < t.kind.last() { format!("next step {}", sim.price(t.kind, t.level + 1)) } else { "at the top".into() };
                    println!(
                        "  {:3} {} at {} {}, level {}, dealt {:.0}, killed {}, {next}",
                        t.id,
                        t.kind.spec().name,
                        t.hex.col,
                        t.hex.row,
                        t.level,
                        t.dealt,
                        t.kills
                    );
                }
            }
            "shop" => {
                for t in TOWERS.into_iter().filter(|t| unlocked(*t, level)) {
                    let s = t.spec();
                    let steps: Vec<String> = (1..=t.last()).map(|n| sim.price(t, n).to_string()).collect();
                    println!(
                        "  {:9} {} Range {:.1}. {} | paths: {}",
                        s.id,
                        s.about,
                        t.stats(1, 0).range,
                        steps.join(" > "),
                        s.forms.map(|f| f.0).join(" / ")
                    );
                    for (path, ends) in s.forms.iter().zip(s.ends).filter(|(_, e)| !e.is_empty()) {
                        let ends: Vec<String> = ends.iter().map(|e| format!("{}: {}", e.told().0, e.told().1)).collect();
                        println!("              {} ({}) ends in {}", path.0, path.1, ends.join(" / "));
                    }
                }
            }
            _ => println!("  what is `{line}`?"),
        }
    }
    println!(
        "--- now {} s, {} ember, reactor {}, wave {} of {}, {} creatures, {:?}",
        sim.ticks / 30,
        sim.ember,
        sim.integrity,
        sim.wave,
        sim.setup.waves.len(),
        sim.creatures.len(),
        sim.phase
    );
}
