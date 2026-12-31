use crate::effects::Effects;

use super::field::*;
use super::game::*;

#[test]
fn an_effect_can_draw_itself_and_do_something_later() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

    let mut g = Game::with(&veteran(3));
    at_level(&mut g, 0, &[]);
    let (drawn, done) = (Arc::new(AtomicU32::new(0)), Arc::new(AtomicU32::new(0)));
    let (d, e) = (drawn.clone(), done.clone());
    let mut fx = g.change::<Effects>();
    fx.show(0.3, move |canvas, part| {
        assert!((0.0..1.0).contains(&part));
        canvas.spot(true, bevy::math::Vec3::ZERO, 0.1, crate::effects::FIRE);
        d.fetch_add(1, Relaxed);
    });
    fx.after(0.5, move |_| {
        e.fetch_add(1, Relaxed);
    });
    g.seconds(0.4);
    let seen = drawn.load(Relaxed);
    assert!(seen > 3 && done.load(Relaxed) == 0);
    g.seconds(0.4);
    assert_eq!((drawn.load(Relaxed), done.load(Relaxed)), (seen, 1), "it is over, and the other came once");
}
