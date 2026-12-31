//! Makes the creatures of each wave as strong as they have to be to get as far as they should against
//! the scripted player: `balance` prints it, `balance write` also keeps it,
//! `balance few` only counts the towers for the third star. Two numbers more: from and to which level.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use game3_sim::bot::{Bot, HABITS, play_best, play_carelessly, play_with};
use game3_sim::kinds::{TOWERS, Tower};
use game3_sim::levels::{LEVELS, setup_with, unlocked};
use game3_sim::maps;
use game3_sim::perks::Perks;
use game3_sim::sim::{Phase, Setup};
use game3_sim::strengths::{ADVISED, BOSSES, FEW, STRENGTHS};

/// So many waves are the first ones: they are for building up.
const FIRST: usize = 4;

/// How much of what the scripted player can bear the last wave asks for.
fn asked(level: usize) -> f32 {
    // the first levels are there to learn on
    [0.60, 0.70, 0.80, 0.88].get(level).copied().unwrap_or(0.93)
}

/// The same for the first waves.
fn asked_at_first(level: usize) -> f32 {
    [0.42, 0.46, 0.50].get(level).copied().unwrap_or(0.55)
}

/// The scripted player bears a level if the reactor has lost no more than this. (Not nothing: it is no
/// great player, and then a single one that slips through somewhere keeps all other waves weak.)
const BEARS: u32 = 4;

/// How many of ten careless players win the first levels, at least: nobody should be stuck there.
const CARELESS: [usize; 3] = [8, 6, 4];

/// How many of ten careless players win.
fn careless(setup: Setup, six: &[Tower]) -> usize {
    (1..=10).filter(|n| play_carelessly(setup.clone(), six, *n).stars() > 0).count()
}

/// The last wave is at least so many times as strong as the first ones, on top of there being more in it.
const STEEP: f32 = 1.6;

/// And at most so many times.
const STEEPEST: f32 = 4.5;

/// How much of what the scripted player can bear alphas and bosses have.
const LEADERS: f32 = 0.88;
/// Within these bounds: a boss is to be feared, but no wall.
const WEAKEST: f32 = 0.45;
const STRONGEST: f32 = 1.1;
/// Even where that is still too much, it is not weaker than this: then its waves are.
const LEAST: f32 = 0.3;
/// So much the waves of a level may be weakened for the sake of its bosses, before those are.
const EASED: f32 = 0.78;

struct Found {
    /// How strong alphas and bosses are.
    bosses: f32,
    each: Vec<f32>,
    six: Vec<Tower>,
    few: usize,
}

/// The largest number between two for which it is so.
fn largest(low: f32, high: f32, steps: u32, so: impl Fn(f32) -> bool) -> f32 {
    let (mut low, mut high) = (low.ln(), high.ln());
    for _ in 0..steps {
        let middle = (low + high) / 2.0;
        if so(middle.exp()) { low = middle } else { high = middle }
    }
    low.exp()
}

/// The strengths of all waves: the first ones hardly climb, those after them do so at once, and to the
/// last wave they get `steep` times as strong.
fn curve(level: usize, first: f32, steep: f32) -> Vec<f32> {
    let last = LEVELS[level].waves as f32 - 1.0;
    let calm = FIRST as f32 - 1.0;
    (0..LEVELS[level].waves)
        .map(|w| first * 1.04f32.powi(w.min(FIRST - 1) as i32) * steep.powf(((w as f32 - calm).max(0.0) / (last - calm)).powf(0.75)))
        .collect()
}

/// How strong the waves of a level may be for a player with these towers and this habit: as strong at
/// first as they should, and then as steep as can be borne.
fn tune(level: usize, with: &[Tower], few: usize, steps: u32) -> Vec<f32> {
    // (as if nobody led them: how strong those are comes after)
    let set = |each: Vec<f32>| Setup { bosses: 0.02, ..setup_with(level, Perks::default(), each) };
    let most = largest(0.1, 12.0, steps, |s| {
        let mut setup = set(vec![s]);
        setup.waves.truncate(FIRST);
        stands(setup, with, few).0
    });
    let first = most * asked_at_first(level);
    let bears = |first: f32, steep: f32| stands(set(curve(level, first, steep)), with, few).0;
    if bears(first, STEEP) {
        let most = largest(STEEP, 40.0, steps, |c| bears(first, c));
        curve(level, first, (most * asked(level)).clamp(STEEP, STEEPEST))
    } else {
        curve(level, largest(first * 0.1, first, steps, |s| bears(s, STEEP)) * asked(level), STEEP)
    }
}

/// Whether the level is borne with no more than so many towers, and how many there were.
fn stands(setup: Setup, six: &[Tower], few: usize) -> (bool, usize) {
    let (sim, _) = play_with(setup, Bot { few, ..Bot::new(six) });
    (sim.phase == Phase::Won && sim.lost() <= BEARS, sim.stood)
}

/// How many towers the third star allows: somewhat fewer than the scripted player needs to bear the
/// level at all, as people who tried got by with half of them.
fn few(level: usize, setup: Setup, six: &[Tower]) -> usize {
    let with = |few: usize| stands(setup.clone(), six, few);
    let fewest = (3..=40).find(|n| with(*n).0).unwrap_or(40);
    // never fewer than people can do, nor so many that nobody has to think about it
    let most = (5 + level / 7).max((fewest as f32 * 0.6).round() as usize);
    // (on open ground it takes some to make them walk at all)
    let least = if maps::load(LEVELS[level].map).is_open() { 7 } else { 4 };
    ((fewest as f32 * 0.8).round() as usize).min(most).max(least)
}

/// How hard waves are: the last ones count most.
fn hard(each: &[f32]) -> f32 {
    each.iter().enumerate().map(|(w, x)| x.ln() * w as f32).sum::<f32>()
}

fn find(level: usize) -> Found {
    let mut six: Vec<Tower> = TOWERS.into_iter().filter(|t| unlocked(*t, level)).collect();
    let mut bosses = 0.6;
    let set = |each: &[f32], bosses: f32| Setup { bosses, ..setup_with(level, Perks::default(), each.to_vec()) };
    if six.len() > 6 {
        // like a player, it may take only six along: those it used most
        let each = tune(level, &six, 10, 4);
        let spent: HashMap<Tower, u32> = play_with(set(&each, bosses), Bot { few: 10, ..Bot::new(&six) }).1.spent;
        six.sort_by_key(|t| std::cmp::Reverse(spent.get(t).copied().unwrap_or(0)));
        six.truncate(6);
    }
    // what counts is the habit with which one gets furthest
    let all = HABITS.map(|few| tune(level, &six, few, 7));
    if std::env::var_os("TELL").is_some() {
        all.iter()
            .zip(HABITS)
            .for_each(|(e, few)| eprintln!("{:2} few {few:20} {:.2?} stands {}", level + 1, e, stands(set(e, 0.02), &six, few).0));
    }
    let mut each = all.into_iter().max_by(|a, b| hard(a).total_cmp(&hard(b))).unwrap();
    let won = |each: &[f32], bosses: f32| HABITS.iter().any(|few| stands(set(each, bosses), &six, *few).0);
    while !won(&each, 0.02) {
        each.iter_mut().skip(FIRST).for_each(|x| *x *= 0.97);
    }
    bosses = (largest(0.05, 1.6, 7, |b| won(&each, b)) * LEADERS).clamp(WEAKEST, STRONGEST);
    // (some win against stronger ones, and not against these)
    let mut eased = 1.0;
    while !won(&each, bosses) {
        // those who come along with a boss leave it some room, and only then it gets weaker itself
        if eased > EASED || bosses <= LEAST {
            each.iter_mut().skip(FIRST).for_each(|x| *x *= 0.97);
            eased *= 0.97;
        } else {
            bosses *= 0.96;
        }
    }
    // and the first ones are won even without much thought
    let need = CARELESS.get(level).copied().unwrap_or(0);
    while careless(set(&each, bosses), &six) < need {
        each.iter_mut().for_each(|x| *x *= 0.95);
    }
    let few = few(level, set(&each, bosses), &six);
    Found { each, six, few, bosses }
}

/// What a level has now.
fn as_it_is(level: usize) -> Found {
    Found {
        each: STRENGTHS[level].to_vec(),
        six: ADVISED[level].iter().filter_map(|id| Tower::from_id(id)).collect(),
        few: FEW[level],
        bosses: BOSSES[level],
    }
}

/// How a level has turned out.
fn tell(level: usize, f: &Found) {
    let setup = Setup { bosses: f.bosses, ..setup_with(level, Perks::default(), f.each.clone()) };
    let won = careless(setup.clone(), &f.six);
    let (best, bot) = play_best(&setup, &f.six);
    println!(
        "{:2} {:20} from {:5.2} by {:5.2} to {:5.2} (was {:5.2} to {:5.2}), bosses {:4.2}, wins in {:3.0} s with {:2} towers of {:2}, loses {:2}, few are {:2}, careless wins {:2} of 10  {}",
        level + 1,
        LEVELS[level].name,
        f.each[0],
        f.each[f.each.len() / 2],
        f.each[f.each.len() - 1],
        STRENGTHS[level][0],
        STRENGTHS[level][STRENGTHS[level].len() - 1],
        f.bosses,
        best.ticks as f32 / 30.0,
        best.stood,
        bot.few.min(99),
        best.lost(),
        f.few,
        won,
        f.six.iter().map(|t| t.spec().id).collect::<Vec<_>>().join(" ")
    );
}

fn main() {
    let number = |n: usize, or: usize| std::env::args().nth(n).and_then(|a| a.parse().ok()).unwrap_or(or);
    let which = number(2, 1) - 1..number(3, LEVELS.len());
    let only_few = std::env::args().nth(1).as_deref() == Some("few");
    let next = AtomicUsize::new(0);
    let found: Mutex<Vec<Option<Found>>> = Mutex::new((0..LEVELS.len()).map(|_| None).collect());
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get().saturating_sub(2).max(1)) {
            s.spawn(|| {
                loop {
                    let level = next.fetch_add(1, Ordering::Relaxed);
                    if level >= LEVELS.len() {
                        break;
                    }
                    // the last levels take longest
                    let level = LEVELS.len() - 1 - level;
                    let f = match as_it_is(level) {
                        f if !which.contains(&level) => f,
                        // `few` leaves the waves as they are
                        f if only_few => Found { few: few(level, setup_with(level, Perks::default(), f.each.clone()), &f.six), ..f },
                        _ => find(level),
                    };
                    if which.contains(&level) {
                        tell(level, &f);
                    }
                    found.lock().unwrap()[level] = Some(f);
                }
            });
        }
    });
    let found = found.into_inner().unwrap();
    let mut out = String::from(
        "//! How strong the creatures of each wave are. Written by `examples/balance.rs`, not by hand.\n\n#[rustfmt::skip]\n#[allow(clippy::approx_constant)]\npub const STRENGTHS: [&[f32]; 70] = [\n",
    );
    let mut advised = String::new();
    for (level, f) in found.iter().enumerate() {
        let f = f.as_ref().unwrap();
        let six: Vec<&str> = f.six.iter().map(|t| t.spec().id).collect();
        advised += &format!("    [{}],\n", (0..6).map(|n| format!("\"{}\"", six.get(n).unwrap_or(&""))).collect::<Vec<_>>().join(", "));
        let each: Vec<String> = f.each.iter().map(|x| format!("{x:.3}")).collect();
        out += &format!("    &[{}], // {} {}\n", each.join(", "), level + 1, LEVELS[level].name);
    }
    out += "];\n\n/// How many towers may stand for the third star.\n#[rustfmt::skip]\npub const FEW: [usize; 70] = [\n    ";
    out += &found.iter().map(|f| f.as_ref().unwrap().few.to_string()).collect::<Vec<_>>().join(", ");
    out += ",\n];\n\n/// How strong alphas and bosses are, on top of their waves.\n#[rustfmt::skip]\npub const BOSSES: [f32; 70] = [\n    ";
    out += &found.iter().map(|f| format!("{:.2}", f.as_ref().unwrap().bosses)).collect::<Vec<_>>().join(", ");
    out += ",\n];\n\n/// The six towers the scripted player did best with.\n#[rustfmt::skip]\npub const ADVISED: [[&str; 6]; 70] = [\n";
    out += &advised;
    out += "];\n";
    if only_few || std::env::args().nth(1).as_deref() == Some("write") {
        std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/src/strengths.rs"), out).unwrap();
    }
}
