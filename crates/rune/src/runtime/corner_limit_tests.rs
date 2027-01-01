//! `Tx::set_corner_limit` caps every corner a window draws, and only corners.
use super::*;
use crate::render::unpack_clip_radii;
use crate::{Color, Cx, El, Env, Runtime, Shadow, Span, col, el, rich};

const CARD: Color = Color { r: 1.0, g: 0.0, b: 0.0, a: 1.0 };
const PILL: Color = Color { r: 0.0, g: 1.0, b: 0.0, a: 1.0 };
const CODE: Color = Color { r: 0.0, g: 0.0, b: 1.0, a: 1.0 };
const RING: Color = Color { r: 1.0, g: 1.0, b: 0.0, a: 1.0 };
const CLIPPED: Color = Color { r: 1.0, g: 0.0, b: 1.0, a: 1.0 };
const SHADOW: Color = Color { r: 0.0, g: 1.0, b: 1.0, a: 1.0 };

fn view(_: &(), _: &mut Cx<()>) -> El {
    let mut code = Span::new(0, 4);
    code.bg = Some(CODE);
    col().gap(20.0).padding(20.0).children([
        el().key("card").size(80.0, 40.0).radius(12.0).fill(CARD).outline(2.0, 1.0, RING)
            .box_shadow(Shadow { spread: 1.0, color: SHADOW, ..Shadow::default() }),
        el().key("pill").size(40.0, 20.0).radius(10.0).fill(PILL),
        el().size(80.0, 40.0).clip_rounded(10.0).child(el().size(80.0, 40.0).fill(CLIPPED)),
        rich("code and text", vec![code]),
    ])
}

/// The corners drawn for the card, its outline, its hairline shadow, the pill, the rounded clip
/// and the inline code's background, in device pixels at 2x.
fn drawn(rt: &Runtime<()>) -> [f32; 6] {
    let radius = |color: Color, pick: fn(&Instance) -> [f32; 4]| {
        rt.instances.iter().find(|i| pick(i) == premul(color, 1.0, false)).expect("drawn").radii[0]
    };
    let clip = rt.instances.iter().find(|i| i.fill == premul(CLIPPED, 1.0, false)).expect("drawn");
    [
        radius(CARD, |i| i.fill), radius(RING, |i| i.border), radius(SHADOW, |i| i.border), radius(PILL, |i| i.fill),
        unpack_clip_radii(clip.fade[3])[0], radius(CODE, |i| i.fill),
    ]
}

fn launch() -> Runtime<()> {
    let mut rt = Runtime::new((), view, (400.0, 400.0), Env::new(true, 2.0));
    rt.frame(0.0);
    rt
}

fn ask(rt: &mut Runtime<()>, limit: Option<f32>) -> bool {
    let stale = rt.update_if(|_, tx| {
        tx.set_corner_limit(limit);
        false
    });
    rt.frame(1.0 / 120.0);
    stale
}

#[test]
fn a_limit_squares_or_caps_every_corner_and_leaves_pills_round() {
    let asked = [24.0, 30.0, 26.0, 20.0, 20.0, 8.0];
    let mut rt = launch();
    assert_eq!(drawn(&rt), asked);
    assert!(ask(&mut rt, Some(0.0)), "a change asks for a frame");
    assert_eq!(drawn(&rt), [0.0; 6]);
    ask(&mut rt, Some(3.0));
    assert_eq!(drawn(&rt), [6.0, 12.0, 8.0, 20.0, 6.0, 6.0]);
    ask(&mut rt, Some(100.0));
    assert_eq!(drawn(&rt), asked, "a limit never rounds a corner further");
    ask(&mut rt, None);
    assert_eq!(drawn(&rt), asked);
}

#[test]
fn every_window_follows_and_the_same_limit_again_costs_nothing() {
    let (mut a, mut b) = (launch(), launch());
    ask(&mut a, Some(0.0));
    b.frame(1.0 / 120.0);
    assert_eq!(drawn(&b), [0.0; 6], "another window follows on its next frame");
    let later = launch();
    assert_eq!((later.corner_limit(), drawn(&later)), (Some(0.0), [0.0; 6]), "a later window starts with it");

    let commits = b.stats.commits;
    assert!(!ask(&mut b, Some(0.0)), "no frame asked for");
    assert_eq!(b.stats.commits, commits, "no commit");
}

#[test]
fn a_tooltip_takes_the_windows_colors_and_corners() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        el().size(200.0, 100.0).help("Copy")
    }
    let colors = HelpColors { fill: CARD, ink: CODE, edge: RING };
    let mut rt = Runtime::new((), view, (200.0, 200.0), Env::new(true, 1.0));
    rt.help_delay = 0.0;
    rt.pointer_move(50.0, 50.0);
    rt.frame(0.0);
    let tip = |rt: &Runtime<()>| {
        let i = rt.instances.iter().find(|i| i.params == [1.0, KIND_RECT, 0.0, 1.0]).expect("a tooltip");
        (i.fill, i.border, i.radii[0])
    };
    assert_eq!(tip(&rt).2, 5.0);
    assert!(rt.update_if(|_, tx| {
        tx.set_help_colors(Some(colors));
        tx.set_corner_limit(Some(0.0));
        false
    }));
    rt.frame(1.0 / 120.0);
    assert_eq!(tip(&rt), (premul(CARD, 1.0, false), premul(RING, 1.0, false), 0.0));
}
