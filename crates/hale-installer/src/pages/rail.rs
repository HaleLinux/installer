//! The steps of the way in plain words, at the left of every page: what is done, where one is, and what
//! is still to come. Below them what is the same everywhere: light or dark, and switching off.

use hale_ui::prelude::*;
use hale_ui::tokens::LINE_REST;
use hale_ui::{Corner, icon};

use super::MOOD_KEY;
use crate::app::{Installer, Msg};

/// How far a step is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Done,
    Now,
    Later,
}

/// Where the sign at the head stands, and its radius.
pub const MARK: (f32, f32, f32) = (34.0, 41.0, 15.0);

/// `3 / 9`.
#[must_use]
pub fn number(app: &Installer) -> String {
    let (number, of) = app.number();
    format!("{number} / {of}")
}

/// The rail. With a `great` ring on the page the sign is only a sign; otherwise the ring of the page takes
/// its place, and the number of the step stands beside it.
#[must_use]
pub fn rail(app: &Installer, env: &Env, width: f32, great: bool) -> Node<Msg> {
    let (side, wide) = (MARK.0 - MARK.2, 2.0 * MARK.2);
    let sign = if great { icon(Icon::Hale, wide, 2.2, Ink::Accent) } else { space() };
    let mut head = vec![sign.width(wide).height(wide), heading("Hale").size(22.0).into()];
    if !great && app.is_asking() {
        head.push(spring());
        head.push(text(number(app)).size(15.0).figures().medium().ink(Ink::Text2).into());
    }
    let head = row(head).gap(12.0).items(Align::Center).width(FILL).height(wide);
    let steps = app.steps().into_iter().map(|(words, step)| line(env, words, step));
    let foot = column(ways(app, env)).gap(10.0).width(FILL);
    let all = col![
        head,
        column(steps).gap(env.pick(2.0, 4.0)).width(FILL).pad_each(
            0.0,
            env.pick(16.0, 28.0),
            0.0,
            0.0
        ),
        spring(),
        foot,
    ];
    all.width(width)
        .height(FILL)
        .pad_each(side, MARK.1 - MARK.2, side, env.pick(18.0, 28.0))
        .back(Ink::Base)
}

fn line(env: &Env, words: Words, step: Step) -> Node<Msg> {
    let sign: Node<Msg> = match step {
        Step::Done => icon(Icon::Check, 18.0, 2.0, Ink::Accent),
        Step::Now => {
            ring(RingState::Idle).size(14.0).stroke(LINE_REST + 1.0).ink(Ink::Accent).into()
        }
        Step::Later => space().width(6.0).height(6.0).radius(3.0).back(Ink::Border),
    };
    let sign = stack([sign.at(Align::Center, Align::Center)]).width(18.0).height(18.0);
    let words = text(words).size(env.pick(15.0, 16.0)).lines(1);
    let words = match step {
        Step::Now => words.strong(),
        Step::Done => words.medium().ink(Ink::Text2),
        Step::Later => words.ink(Ink::Text3),
    };
    let one = row![sign, Node::from(words).width(FILL)]
        .gap(env.pick(9.0, 12.0))
        .items(Align::Center)
        .width(FILL)
        .height(env.pick(38.0, 46.0))
        .pad_xy(env.pick(8.0, 12.0), 0.0)
        .radius(env.corner(Corner::Row));
    if step == Step::Now { one.back(env.tint()) } else { one }
}

/// What can be done from every page.
fn ways(app: &Installer, env: &Env) -> Vec<Node<Msg>> {
    let (other, sign) = if env.mood == Mood::Day {
        (t("Gece", "Night"), Icon::Moon)
    } else {
        (t("Gündüz", "Day"), Icon::Sun)
    };
    let mood = link(other, Msg::Mood).id("mood").icon(sign).size(14.0).framed();
    let mut all = vec![
        row![mood, key_cap(format!("F{MOOD_KEY}"))].gap(10.0).items(Align::Center).width(FILL),
    ];
    // Nothing is written yet; later the pages say themselves what can be done.
    if app.is_asking() && !app.is_unattended() {
        let off = link(t("Kapat", "Shut down"), Msg::Leave(true)).id("off");
        all.push(off.icon(Icon::Power).size(14.0).framed().into());
    }
    all
}
