//! Makes the creatures of each wave as strong as they have to be to get as far as they should against
//! the scripted player: `balance` prints it, `balance write` also keeps it,
//! `balance hone` only repeats the last step, for who loses nothing, from the strengths there are, and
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
use game3_sim::strengths::{ADVISED, BEST, BOSSES, FEW, STRENGTHS};
use game3_sim::trial::{FIRST, Player, STRICT, scarce, some, stronger, usual};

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
    /// What the game recommends.
    advised: Vec<Tower>,
    few: usize,
    note: String,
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

/// How many towers the third star allows: as few as somebody needs who loses nothing with good towers in good places.
/// (Before level 6 nobody has to be that good: there it is four fifths of what it takes to bear the level at all.)
fn few(level: usize, setup: Setup, six: &[Tower]) -> usize {
    // on open ground it takes some to make them walk at all
    let least = if maps::load(LEVELS[level].map).is_open() { 7 } else { 4 };
    if level < STRICT {
        let fewest = (3..=40).find(|n| stands(setup.clone(), six, *n).0).unwrap_or(40);
        let most = (5 + level / 7).max((fewest as f32 * 0.6).round() as usize);
        return ((fewest as f32 * 0.8).round() as usize).min(most).max(least);
    }
    // (and one more, as people are not that exact)
    fewest(level, &Setup { perks: usual(level, six), ..setup }, six, least).map_or(MANY, |n| (n + 1).max(least))
}

/// More towers than these are not asked for.
const MANY: usize = 20;

/// With how few towers the best player loses nothing, if at all.
fn fewest(level: usize, setup: &Setup, six: &[Tower], least: usize) -> Option<usize> {
    let all = Player::best(level, six);
    (least..MANY).find(|n| all.iter().any(|p| Player { tries: vec![*n], ..p.clone() }.wins(setup, true)))
}

/// So many random teams of six a level is tried with.
const TEAMS: u32 = 24;
/// The best of all teams, well placed, has this much to spare before it loses something.
const SPARE: f32 = 1.07;
/// Of so many of a hundred who place any towers badly nobody minds that they are lucky.
const LUCKY: usize = 12;
/// And this part of the random ones, well placed, still wins.
const WINNING: f32 = 0.6;

/// Makes the waves of a level (but for the first ones) so strong that good towers in good places are needed to lose
/// nothing, and that most others still win. Also finds the best six for it.
fn hone(level: usize, f: &mut Found) {
    let set = |p: &Player, each: &[f32], bosses: f32| Setup { bosses, ..setup_with(level, p.perks.clone(), each.to_vec()) };
    let mut teams: Vec<Vec<Tower>> = vec![f.six.clone()];
    for t in (1..=TEAMS).map(|n| some(level, n)) {
        if !teams.contains(&t) {
            teams.push(t);
        }
    }
    let (each, bosses) = (f.each.clone(), f.bosses);
    let margin = |p: &Player, clean: bool| p.margin(&set(p, &each, bosses), clean);
    let mut clean: Vec<(f32, &Vec<Tower>)> = teams.iter().map(|t| (margin(&Player::good(level, t.clone()), true), t)).collect();
    clean.sort_by(|a, b| b.0.total_cmp(&a.0));
    // the three best think about it again
    let best = clean.iter().take(3).map(|(_, t)| (Player::best(level, t).iter().map(|p| margin(p, true)).fold(0.0, f32::max), *t));
    let (most, six) = best.max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
    let won: Vec<(f32, f32, &Vec<Tower>)> =
        clean.iter().map(|(c, t)| (margin(&Player::good(level, t.to_vec()), false).max(*c), *c, *t)).collect();
    let mut wins: Vec<f32> = won.iter().map(|w| w.0).collect();
    wins.sort_by(f32::total_cmp);
    // (where there are hardly any towers to choose from, what counts is who thinks about the places)
    let half = if wins.len() < 4 { most } else { wins[((1.0 - WINNING) * (wins.len() - 1) as f32) as usize] };
    let mut times = (most / SPARE).min(half);
    // the advice is a team that surely wins but loses something: to find a better one is up to those who play
    // nobody needs more than half of the usual upgrades to win at all
    let poor = |times: f32, six: &[Tower]| {
        let set = Setup { bosses, ..setup_with(level, scarce(level, six), each.clone()) };
        play_best(&stronger(&set, times), six).0.phase == Phase::Won
    };
    let sound = |times: f32| {
        let mut all: Vec<_> = won.iter().collect();
        all.sort_by(|a, b| {
            let off = |w: &(f32, f32, &Vec<Tower>)| (w.1 / times - 0.85).abs() + (times * 1.15 - w.0).max(0.0) * 3.0;
            off(a).total_cmp(&off(b))
        });
        all.into_iter().map(|w| w.2).find(|t| poor(times, t)).unwrap_or(six)
    };
    let part = |n: usize, of: usize| n * 100 / of.max(1);
    let bad: Vec<Player> = (100..100 + TEAMS).map(|n| Player::bad(level, some(level, n), n)).collect();
    let end = |p: &Player, times: f32| stronger(&set(p, &each, bosses), times);
    let many = |times: f32, clean: bool| bad.iter().filter(|p| p.wins(&end(p, times), clean)).count();
    let best = Player::best(level, six);
    let least = if maps::load(LEVELS[level].map).is_open() { 7 } else { 4 };
    let can = |times: f32| fewest(level, &end(&best[0], times), six, least).is_some();
    let mut chosen = times;
    let mut luck = part(many(times, true), bad.len());
    for n in 1..=12 {
        let more = times * 1.02f32.powi(n);
        if luck <= LUCKY || more > half {
            break;
        }
        let then = part(many(more, true), bad.len());
        if then < luck && can(more) && poor(more, six) {
            (luck, chosen) = (then, more);
        }
    }
    times = chosen;
    if std::env::var_os("TELL").is_some() {
        for n in 0..12 {
            let x = times * 1.02f32.powi(n);
            eprintln!(
                "  {x:.2}: third star {:?}, poor {}, lucky {}",
                fewest(level, &end(&best[0], x), six, least),
                poor(x, six),
                many(x, true)
            );
        }
    }
    // (who gets through against stronger ones may not do so against these)
    while !(can(times) && poor(times, six)) && times > 0.2 {
        times *= 0.985;
    }
    let (lucky, through) = (many(times, true), many(times, false));
    f.note = format!(
        "| times {times:4.2}: best {most:4.2}, most win {half:4.2} | random teams placed well: {:3}% lose nothing (was {:3}%), {:3}% win | placed badly: {:3}%, {:3}%",
        part(clean.iter().filter(|c| c.0 >= times).count(), clean.len()),
        part(clean.iter().filter(|c| c.0 >= 1.0).count(), clean.len()),
        part(wins.iter().filter(|w| **w >= times).count(), wins.len()),
        part(lucky, TEAMS as usize),
        part(through, TEAMS as usize)
    );
    f.advised = sound(times).clone();
    f.six = six.clone();
    f.each.iter_mut().skip(FIRST).for_each(|x| *x *= times);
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
    let mut f = Found { each, advised: six.clone(), six, few: 0, bosses, note: String::new() };
    if level >= STRICT {
        hone(level, &mut f);
    }
    f.few = few(level, set(&f.each, f.bosses), &f.six);
    f
}

/// What a level has now.
fn as_it_is(level: usize) -> Found {
    Found {
        each: STRENGTHS[level].to_vec(),
        six: BEST[level].iter().filter_map(|id| Tower::from_id(id)).collect(),
        advised: ADVISED[level].iter().filter_map(|id| Tower::from_id(id)).collect(),
        few: FEW[level],
        bosses: BOSSES[level],
        note: String::new(),
    }
}

/// How a level has turned out.
fn tell(level: usize, f: &Found) {
    let setup = Setup { bosses: f.bosses, ..setup_with(level, Perks::default(), f.each.clone()) };
    let won = careless(setup.clone(), &f.six);
    let (best, bot) = play_best(&setup, &f.six);
    println!(
        "{:2} {:20} from {:5.2} by {:5.2} to {:5.2} (was {:5.2} to {:5.2}), bosses {:4.2}, wins in {:3.0} s with {:2} towers of {:2}, loses {:2}, few are {:2}, careless wins {:2} of 10  {}  {}",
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
        f.six.iter().map(|t| t.spec().id).collect::<Vec<_>>().join(" "),
        f.note
    );
}

fn main() {
    let number = |n: usize, or: usize| std::env::args().nth(n).and_then(|a| a.parse().ok()).unwrap_or(or);
    let which = number(2, 1) - 1..number(3, LEVELS.len());
    let only_few = std::env::args().nth(1).as_deref() == Some("few");
    let only_hone = std::env::args().nth(1).as_deref() == Some("hone");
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
                        // `hone` starts from what they are
                        mut f if only_hone => {
                            if level >= STRICT {
                                hone(level, &mut f);
                                f.few =
                                    few(level, Setup { bosses: f.bosses, ..setup_with(level, Perks::default(), f.each.clone()) }, &f.six);
                            }
                            f
                        }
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
    let (mut advised, mut best) = (String::new(), String::new());
    for (level, f) in found.iter().enumerate() {
        let f = f.as_ref().unwrap();
        let named = |six: &[Tower]| {
            let ids: Vec<String> = (0..6).map(|n| format!("\"{}\"", six.get(n).map_or("", |t| t.spec().id))).collect();
            format!("    [{}],\n", ids.join(", "))
        };
        advised += &named(&f.advised);
        best += &named(&f.six);
        let each: Vec<String> = f.each.iter().map(|x| format!("{x:.3}")).collect();
        out += &format!("    &[{}], // {} {}\n", each.join(", "), level + 1, LEVELS[level].name);
    }
    out += "];\n\n/// How many towers may stand for the third star.\n#[rustfmt::skip]\npub const FEW: [usize; 70] = [\n    ";
    out += &found.iter().map(|f| f.as_ref().unwrap().few.to_string()).collect::<Vec<_>>().join(", ");
    out += ",\n];\n\n/// How strong alphas and bosses are, on top of their waves.\n#[rustfmt::skip]\npub const BOSSES: [f32; 70] = [\n    ";
    out += &found.iter().map(|f| format!("{:.2}", f.as_ref().unwrap().bosses)).collect::<Vec<_>>().join(", ");
    out += ",\n];\n\n/// Six towers that win the level; from the sixth on they hardly do so without a loss.\n#[rustfmt::skip]\npub const ADVISED: [[&str; 6]; 70] = [\n";
    out += &advised;
    out += "];\n\n/// The six with which the scripted player loses nothing.\n#[rustfmt::skip]\npub const BEST: [[&str; 6]; 70] = [\n";
    out += &best;
    out += "];\n";
    if only_few || only_hone || std::env::args().nth(1).as_deref() == Some("write") {
        std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/src/strengths.rs"), out).unwrap();
    }
}
