//! A picture for the person, as the login screen shows it later: inside a ring. The pictures that come
//! with Hale stand beside the chosen one.

use std::cell::RefCell;
use std::rc::Rc;

use hale_ui::prelude::*;
use hale_ui::tokens::MOTION_NORMAL;
use hale_ui::{Id, Picture, picture, pressable};

use super::stage::{Foot, Ground, lead, on_sheet};
use crate::app::{Installer, Msg as All};
use crate::world::Avatar;

/// More than this would not fit on the sheet.
const MOST: usize = 30;

#[derive(Default)]
pub struct State {
    all: Vec<Avatar>,
    at: usize,
    /// The pictures as circles: number, width in pixels, and what was made of it.
    drawn: RefCell<Vec<(usize, u32, Rc<Picture>)>>,
}

impl State {
    pub fn found(&mut self, mut all: Vec<Avatar>) {
        all.truncate(MOST);
        *self = Self { all, ..Self::default() };
    }

    /// Without pictures on the medium nobody is asked.
    #[must_use]
    pub fn is_needed(&self) -> bool {
        !self.all.is_empty()
    }

    /// The name for the plan, empty when there is none.
    #[must_use]
    pub fn name(&self) -> &str {
        self.all.get(self.at).map_or("", |a| &a.name)
    }

    #[must_use]
    pub fn words(&self) -> Words {
        self.all.get(self.at).map(|a| a.words.clone()).unwrap_or_default()
    }

    pub fn pick(&mut self, at: usize) {
        self.at = at.min(self.all.len().saturating_sub(1));
    }

    /// One further on or back; after the last one comes the first.
    pub fn turn(&mut self, steps: isize) {
        let count = self.all.len().max(1) as isize;
        self.at = (self.at as isize + steps).rem_euclid(count) as usize;
    }

    fn round(&self, at: usize, size: f32, env: &Env) -> Option<Rc<Picture>> {
        let px = (size * env.scale).round() as u32;
        let mut drawn = self.drawn.borrow_mut();
        if let Some((.., picture)) = drawn.iter().find(|d| (d.0, d.1) == (at, px)) {
            return Some(Rc::clone(picture));
        }
        let picture = Rc::new(self.all.get(at)?.portrait.round(px)?);
        drawn.push((at, px, Rc::clone(&picture)));
        Some(picture)
    }

    /// The chosen picture inside a ring of this size, as at the login. Nothing without pictures.
    #[must_use]
    pub fn in_a_ring(&self, size: f32, env: &Env) -> Option<Node<All>> {
        let weight = 2.0 + (size - 32.0).max(0.0) * 3.0 / 408.0;
        let inner = size - 2.0 * (weight + 3.0);
        let face = picture(&self.round(self.at, inner, env)?).at(Align::Center, Align::Center);
        let around = ring(RingState::Idle).size(size).stroke(weight);
        Some(stack([around.into(), face]).width(size).height(size))
    }
}

#[must_use]
pub fn view(app: &Installer, env: &Env) -> Node<All> {
    /// Pictures side by side.
    const SIDE: usize = 6;
    let state = &app.portrait;
    let name = app.person.full_name.trim().to_owned();
    let large = env.pick(208.0, 300.0);
    let chosen = col![
        state.in_a_ring(large, env).unwrap_or_else(space),
        text(name).size(18.0).strong().center().lines(1).width(FILL),
        text(state.words()).size(15.0).ink(Ink::Text2),
    ]
    .gap(6.0)
    .items(Align::Center)
    .width(large);
    let gap = env.pick(10.0, 14.0);
    let between = env.pick(36.0, 64.0);
    let room = Ground::of(env).content(env) - large - between;
    let small = ((room - gap * (SIDE - 1) as f32) / SIDE as f32).floor().min(env.pick(72.0, 96.0));
    let count = state.all.len();
    let rows = (0..count).step_by(SIDE).map(|first| {
        let one = |at| one(state, at, small, env);
        row((first..count.min(first + SIDE)).map(one)).gap(gap)
    });
    let body = col![
        lead(
            env,
            t(
                "Giriş ekranında adının yanında durur.",
                "It stands beside your name on the login screen."
            ),
        ),
        row![chosen, column(rows).gap(gap).width(FILL)]
            .gap(between)
            .items(Align::Start)
            .width(FILL),
    ]
    .gap(env.pick(24.0, 40.0));
    let keys = row![key_cap("←"), key_cap("→")].gap(6.0);
    let foot = Foot::new(app, action(t("Devam", "Continue"), All::Next)).link(keys);
    on_sheet(app, env, foot, t("Bir resim seç", "Choose a picture"), body)
}

fn one(state: &State, at: usize, size: f32, env: &Env) -> Node<All> {
    let chosen = state.at == at;
    // The chosen one is the large one now; its place keeps a mark.
    let there = env.ease(
        Id::new(&format!("face {at}")),
        if chosen { 0.35 } else { 1.0 },
        if chosen { 0.35 } else { 1.0 },
        MOTION_NORMAL,
    );
    let Some(face) = state.round(at, size - 8.0, env) else { return space() };
    pressable(format!("picture-{at}").as_str(), Some(All::Portrait(at)), move |touched| {
        let face = picture(&face).opacity(there).at(Align::Center, Align::Center);
        let mut layers = vec![face];
        if chosen || touched.focused || touched.hovered {
            let ink = if chosen { Ink::Accent } else { Ink::Border };
            layers.push(ring(RingState::Idle).size(size).stroke(2.0).ink(ink).into());
        }
        stack(layers).width(size).height(size)
    })
}
