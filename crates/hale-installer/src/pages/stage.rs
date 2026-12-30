//! What every page stands on. At the left the [`rail`] with the steps, behind everything the sky with the
//! ring that closes a little more with every step, and at the right the sheet with one question on it
//! ([`on_sheet`]). While Hale is installed there is nothing to ask: then the sheet gives way, and what is
//! worth knowing stands inside the ring and on a card below it ([`open`]).

use hale_ui::prelude::*;
use hale_ui::tokens::{LINE_HAIRLINE, MOTION_SLOW, RING_WORKING_WEIGHT};
use hale_ui::{Color, Id, picture};

use super::rail::{self, rail};
use super::{Page, sky};
use crate::app::{Installer, Msg};

/// The middle, the outer radius and the weight of a ring, in logical units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Disc {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub weight: f32,
}

impl Disc {
    fn new(x: f32, y: f32, radius: f32) -> Self {
        Self { x: x.round(), y: y.round(), radius, weight: (radius * 0.02).max(2.0) }
    }

    /// Whether there is room for words in it.
    fn is_great(&self) -> bool {
        self.radius > 60.0
    }
}

/// Where everything is on a screen of this size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ground {
    /// The width of the rail.
    pub rail: f32,
    /// The horizon.
    pub line: f32,
    /// The ring beside the sheet. On a small screen it is the sign at the head of the rail.
    pub ring: Disc,
    /// The ring when there is no sheet.
    pub open: Disc,
    /// The sheet: left, top, width and height.
    pub sheet: [f32; 4],
    /// The space between the sheet and the edge of the screen.
    air: f32,
}

impl Ground {
    #[must_use]
    pub fn of(env: &Env) -> Self {
        let rail = if env.width < 1200.0 { 200.0 } else { env.pick(224.0, 272.0) };
        let air = env.pick(12.0, 28.0);
        let free = env.width - rail;
        let line = (env.height * 0.735).round();
        let width = (free * 0.7).clamp(800.0, 1400.0).min(free - 2.0 * air).round();
        let height = (env.height - 2.0 * air).min(env.pick(780.0, 940.0)).round();
        let sheet = [env.width - air - width, ((env.height - height) / 2.0).round(), width, height];
        let stage = free - width - air;
        let ring = if stage < 230.0 {
            Disc::new(rail::MARK.0, rail::MARK.1, rail::MARK.2)
        } else {
            let radius = (stage / 2.0 - env.pick(24.0, 40.0)).min(line * 0.38).floor();
            Disc::new(rail + stage / 2.0, line * 0.57, radius)
        };
        let radius = (line * env.pick(0.37, 0.4)).min(free * 0.32).floor();
        let open = Disc::new(rail + free / 2.0, line * env.pick(0.46, 0.5), radius);
        Self { rail, line, ring, open, sheet, air }
    }

    /// The width of what stands on the sheet.
    #[must_use]
    pub fn content(&self, env: &Env) -> f32 {
        self.sheet[2] - 2.0 * env.pick(30.0, 48.0)
    }
}

/// What stands at the lower end of a sheet or card, and how the ring is.
pub struct Foot {
    ring: RingState,
    word: Words,
    left: Vec<Node<Msg>>,
    right: Vec<Node<Msg>>,
    /// The part of the last gap that closes while a key is held.
    held: f32,
}

/// How far the person is on the way, as a part of the ring.
fn progress(app: &Installer) -> f32 {
    let (number, of) = app.number();
    number.saturating_sub(1) as f32 / of.max(1) as f32
}

impl Foot {
    /// For a page of the way: how far it is, the way back and the one main action.
    #[must_use]
    pub fn new(app: &Installer, action: impl Into<Node<Msg>>) -> Self {
        let left = if app.page == Page::Place { Vec::new() } else { vec![back()] };
        Self { left, right: vec![action.into()], ..Self::beside(app) }
    }

    /// For a page beside the way.
    #[must_use]
    pub fn plain(ring: RingState) -> Self {
        Self { ring, word: Words::default(), left: Vec::new(), right: Vec::new(), held: 0.0 }
    }

    /// Beside the way, with the ring as it was.
    #[must_use]
    pub fn beside(app: &Installer) -> Self {
        Self::plain(RingState::Progress(progress(app)))
    }

    /// The rest of the ring closes while a key is held.
    #[must_use]
    pub fn held(mut self, part: f32, env: &Env) -> Self {
        self.held = part;
        if part > 0.0 && env.compact() {
            // The words about the ring need the room of the key, and nobody presses it now.
            self.left = vec![button_back(t("Geri", "Back"), Msg::Back, "back")];
        }
        self
    }

    /// A few quiet words between both sides.
    #[must_use]
    pub fn word(mut self, word: Words) -> Self {
        self.word = word;
        self
    }

    /// Another quiet way on, beside the way back.
    #[must_use]
    pub fn left(mut self, node: impl Into<Node<Msg>>) -> Self {
        self.left.push(node.into());
        self
    }

    /// Something before the main action.
    #[must_use]
    pub fn link(mut self, node: impl Into<Node<Msg>>) -> Self {
        let at = self.right.len().saturating_sub(1);
        self.right.insert(at, node.into());
        self
    }

    #[must_use]
    pub fn right(mut self, node: impl Into<Node<Msg>>) -> Self {
        self.right.push(node.into());
        self
    }

    /// The row itself: the way back is always at the left end, the way on at the right one.
    fn row(
        left: Vec<Node<Msg>>,
        word: Words,
        held: f32,
        right: Vec<Node<Msg>>,
        env: &Env,
    ) -> Node<Msg> {
        let mut all = left;
        all.push(spring());
        if !word.is_empty() {
            if held > 0.0 {
                // On a small screen the ring of the page is small; here nobody can overlook it.
                all.push(ring(RingState::Progress(held)).size(30.0).stroke(2.0).into());
            }
            all.push(text(word).size(15.0).ink(Ink::Text2).lines(1).into());
        }
        all.extend(right);
        row(all).gap(14.0).items(Align::Center).width(FILL).height(env.pick(48.0, 54.0))
    }
}

/// The way back, with its key.
#[must_use]
pub fn back() -> Node<Msg> {
    way_back(t("Geri", "Back"), Msg::Back, "back")
}

/// Something that leads back where one was, as Escape does.
#[must_use]
pub fn way_back(words: Words, msg: Msg, id: &'static str) -> Node<Msg> {
    row![button_back(words, msg, id), key_cap("Esc")].gap(12.0).items(Align::Center)
}

fn button_back(words: Words, msg: Msg, id: &'static str) -> Node<Msg> {
    link(words, msg).id(id).icon(Icon::Left).framed().into()
}

/// The sentence below the title of a sheet.
#[must_use]
pub fn lead(env: &Env, words: Words) -> Node<Msg> {
    text(words).size(env.pick(16.0, 18.0)).ink(Ink::Text2).into()
}

/// A page on the sheet: its question, what belongs to it, and the ways on and back.
#[must_use]
pub fn on_sheet(
    app: &Installer,
    env: &Env,
    foot: Foot,
    head: Words,
    body: impl Into<Node<Msg>>,
) -> Node<Msg> {
    let head = heading(head).size(env.pick(32.0, 44.0));
    under_head(app, env, foot, head.into(), body.into())
}

/// The same with a title of one's own.
#[must_use]
pub fn under_head(
    app: &Installer,
    env: &Env,
    foot: Foot,
    head: Node<Msg>,
    body: Node<Msg>,
) -> Node<Msg> {
    let ground = Ground::of(env);
    let [x, y, width, height] = ground.sheet;
    let Foot { ring: state, word, left, right, held } = foot;
    let body = stack([appear(app, env, body.width(FILL))]).fill();
    let feet = Foot::row(left, word, held, right, env);
    let sheet = col![head.width(FILL), body, feet]
        .gap(env.pick(12.0, 16.0))
        .width(width)
        .height(height)
        .pad_xy(env.pick(30.0, 48.0), env.pick(24.0, 40.0));
    let sheet = surface(env, sheet).shift(x, y);
    let inside = ground.ring.is_great().then(|| number(app, &ground.ring)).flatten();
    scene(app, env, (state, held), ground.ring, inside, sheet)
}

/// The colours and the shape of a sheet or card.
fn surface(env: &Env, node: Node<Msg>) -> Node<Msg> {
    node.back(Ink::Sheet)
        .radius(WINDOW)
        .edge(Ink::Hairline, [LINE_HAIRLINE; 4])
        .shadow(env.pick(24.0, 40.0))
}

/// The radius of a window in this design.
const WINDOW: f32 = 22.0;

/// How far one is, inside the ring.
fn number(app: &Installer, disc: &Disc) -> Option<Node<Msg>> {
    if !app.is_asking() {
        return None;
    }
    let size = if disc.radius > 170.0 { 62.0 } else { 44.0 };
    Some(
        col![
            heading(rail::number(app)).size(size).figures(),
            text(app.page.name()).size(if size > 44.0 { 18.0 } else { 15.0 }).medium(),
        ]
        .items(Align::Center),
    )
}

/// A page without a sheet: `inside` stands in the ring, `card` with the ways on below it.
#[must_use]
pub fn open(
    app: &Installer,
    env: &Env,
    foot: Foot,
    inside: Node<Msg>,
    card: Node<Msg>,
) -> Node<Msg> {
    let ground = Ground::of(env);
    let Foot { ring: state, word, left, right, held } = foot;
    let free = env.width - ground.rail;
    let width = (free - 2.0 * ground.air).min(env.pick(720.0, 860.0));
    let feet = Foot::row(left, word, held, right, env);
    let card = col![card.width(FILL), feet]
        .gap(env.pick(12.0, 18.0))
        .width(width)
        .pad_xy(env.pick(24.0, 32.0), env.pick(18.0, 28.0));
    let card = surface(env, card).at(Align::Center, Align::End);
    let place = stack([appear(app, env, card)]).width(FILL).height(FILL).pad_each(
        ground.rail,
        0.0,
        0.0,
        env.pick(16.0, 40.0),
    );
    let inside = inside.max_width((ground.open.radius * 1.6).round());
    scene(app, env, (state, held), ground.open, Some(appear(app, env, inside)), place)
}

/// Each page comes softly, once.
fn appear(app: &Installer, env: &Env, node: Node<Msg>) -> Node<Msg> {
    let up = env.ease(Id::new(&format!("visit {}", app.visit)), 0.0, 1.0, MOTION_SLOW);
    if up >= 1.0 { node } else { node.opacity(up).shift(0.0, (1.0 - up) * 12.0) }
}

/// Sky, ring and rail with what stands before them.
fn scene(
    app: &Installer,
    env: &Env,
    (state, held): (RingState, f32),
    disc: Disc,
    inside: Option<Node<Msg>>,
    place: Node<Msg>,
) -> Node<Msg> {
    let ground = Ground::of(env);
    // The two halves of the broken ring would run through what is around it. At this size it stays whole,
    // red, and stands where the work stopped.
    let broken = state == RingState::Failed;
    let state = match state {
        RingState::Failed => RingState::Progress(app.work.reached()),
        // It grows from step to step, and starts from nothing when the work begins.
        RingState::Progress(part) => {
            let part = env.ease("great", 0.0, part, 1.5 * MOTION_SLOW);
            RingState::Progress(part + (1.0 - part) * held)
        }
        other => other,
    };
    let great = disc.is_great();
    let mut layers = Vec::new();
    layers.extend(app.skies.sky(env, ground.line).map(|sky| picture(&sky)));
    if great {
        layers.extend(sky::glow(&app.skies, env, ground.line, disc.x, disc.y, disc.radius));
        layers.extend(around(env, state, &disc, broken));
        if let Some(inside) = inside {
            let side = 2.0 * disc.radius;
            let place = stack([inside.at(Align::Center, Align::Center)]).width(side).height(side);
            layers.push(place.shift(disc.x - disc.radius, disc.y - disc.radius));
        }
    }
    layers.push(place);
    layers.push(rail(app, env, ground.rail, great));
    if !great {
        layers.extend(around(env, state, &disc, broken));
    }
    stack(layers).fill()
}

/// The ring itself, and the light at the end of what is done.
fn around(env: &Env, state: RingState, disc: &Disc, broken: bool) -> Vec<Node<Msg>> {
    let great = disc.is_great();
    let ink = match (broken, great && env.mood == Mood::Day) {
        (true, _) => Ink::Red,
        // In front of the morning sky it is the light itself.
        (_, true) => Ink::Raw(Color::rgba(255, 255, 255, 255)),
        _ => Ink::Ring,
    };
    let at = |node: Node<Msg>, x: f32, y: f32| node.shift(x, y);
    let (left, top, size) = (disc.x - disc.radius, disc.y - disc.radius, 2.0 * disc.radius);
    let heavy = disc.weight * RING_WORKING_WEIGHT;
    let mut all = Vec::new();
    if great {
        // White light needs a darker way to run on.
        let day = env.mood == Mood::Day && !broken;
        let way =
            if day { env.palette().ring.fade(0.26) } else { ink.of(env.palette()).fade(0.24) };
        let faint = Ink::Raw(way);
        all.push(at(ring(RingState::Idle).size(size).stroke(heavy).ink(faint).into(), left, top));
    }
    all.push(at(ring(state).size(size).stroke(disc.weight).ink(ink).into(), left, top));
    if let (RingState::Progress(part), true) = (state, great) {
        let angle = std::f32::consts::TAU * (part.clamp(0.0, 1.0) - 0.25);
        let way = disc.radius - heavy / 2.0;
        let (x, y) = (disc.x + way * angle.cos(), disc.y + way * angle.sin());
        for (wide, ink) in [(2.4, Ink::Raw(Color::rgba(255, 255, 255, 255))), (1.1, Ink::Action)] {
            let r = heavy * wide / 2.0;
            let dot = space().width(2.0 * r).height(2.0 * r).radius(r).back(ink);
            all.push(at(dot, x - r, y - r));
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use hale_ui::headless::Stage;
    use hale_ui::{Cx, Options};

    /// Looks at the ground of a screen of some size.
    struct Look(std::cell::Cell<Option<Ground>>);

    impl App for Look {
        type Msg = ();
        fn view(&self, env: &Env) -> Node<()> {
            self.0.set(Some(Ground::of(env)));
            space()
        }
        fn update(&mut self, (): (), _: &mut Cx<()>) {}
    }

    #[test]
    fn nothing_lies_on_the_rail_or_beside_the_screen() {
        for (width, height) in [
            (1024, 768),
            (1280, 800),
            (1366, 768),
            (1440, 900),
            (1920, 1080),
            (2560, 1440),
            (3440, 1440),
        ] {
            let stage =
                Stage::new(Look(Default::default()), width, height, 1.0, Options::default());
            let g = stage.app().0.get().unwrap();
            let [x, y, w, h] = g.sheet;
            assert!(w >= 790.0 && x >= g.rail && x + w <= width as f32, "{width}: {g:?}");
            assert!(h >= 700.0 && y >= 0.0 && y + h <= height as f32, "{width}: {g:?}");
            for ring in [g.ring, g.open].iter().filter(|r| r.is_great()) {
                assert!(ring.y + ring.radius < g.line, "{width}: {g:?}");
                assert!(ring.x - ring.radius > g.rail && ring.y > ring.radius, "{width}: {g:?}");
            }
            // The ring stands free beside the sheet, or it is the sign of the rail.
            assert!(g.ring.x + g.ring.radius < x, "{width}: {g:?}");
        }
    }
}
