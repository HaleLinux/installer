//! Which desktop, and dark or light? The three desktops of Hale side by side, as they really look. What is
//! chosen for the light holds for the pages of the installer at once.

use std::cell::RefCell;
use std::rc::Rc;

use hale_ui::prelude::*;
use hale_ui::{Corner, Picture, icon, picture, pressable, segmented};
use zune_jpeg::JpegDecoder;
use zune_jpeg::zune_core::bytestream::ZCursor;
use zune_jpeg::zune_core::colorspace::ColorSpace;
use zune_jpeg::zune_core::options::DecoderOptions;

use super::stage::{Foot, Ground, lead, on_sheet};
use crate::app::{Installer, Msg as All};

/// The desktops somebody can choose from; `styles` in the repository `design`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Desktop {
    /// Hale's own: whoever does not choose gets this one.
    #[default]
    Tan,
    /// For who comes from a Mac.
    Ada,
    /// For who comes from Windows.
    Pano,
}

impl Desktop {
    pub const ALL: [Self; 3] = [Self::Tan, Self::Ada, Self::Pano];

    /// What the plan calls it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Tan => "tan",
            Self::Ada => "ada",
            Self::Pano => "pano",
        }
    }

    /// What people call it.
    #[must_use]
    pub fn title(self) -> &'static str {
        match self {
            Self::Tan => "Tan",
            Self::Ada => "Ada",
            Self::Pano => "Pano",
        }
    }

    fn for_whom(self) -> Words {
        match self {
            Self::Tan => t("Hale’nin kendisi", "Hale’s own"),
            Self::Ada => t("Mac’ten geliyorsan tanıdık gelir", "Familiar if you come from a Mac"),
            Self::Pano => {
                t("Windows’tan geliyorsan tanıdık gelir", "Familiar if you come from Windows")
            }
        }
    }

    /// Where everything is.
    fn told(self) -> Words {
        match self {
            Self::Tan => t(
                "İşlerin ve uygulamaların solda, günün gökyüzündeki halkada.",
                "Your work and applications on the left, your day in the ring in the sky.",
            ),
            Self::Ada => t(
                "Menüler üstteki ince çubukta, uygulamaların altta.",
                "Menus in the thin bar at the top, your applications at the bottom.",
            ),
            Self::Pano => t(
                "Başlat menüsü ve açık pencereler altta, simgeler masaüstünde.",
                "Start menu and open windows at the bottom, icons on the desktop.",
            ),
        }
    }

    /// The one `steps` further on, without going round.
    #[must_use]
    pub fn beside(self, steps: i8) -> Self {
        Self::ALL[(self as i8 + steps).clamp(0, 2) as usize]
    }

    /// The picture of it, 880 by 550.
    fn drawn(self, mood: Mood, lang: Lang) -> &'static [u8] {
        macro_rules! pictures {
            ($name:literal) => {
                match (mood == Mood::Day, lang) {
                    (false, Lang::Tr) => {
                        include_bytes!(concat!("../../data/desktops/", $name, "-night-tr.jpg"))
                    }
                    (false, _) => {
                        include_bytes!(concat!("../../data/desktops/", $name, "-night-en.jpg"))
                    }
                    (true, Lang::Tr) => {
                        include_bytes!(concat!("../../data/desktops/", $name, "-day-tr.jpg"))
                    }
                    (true, _) => {
                        include_bytes!(concat!("../../data/desktops/", $name, "-day-en.jpg"))
                    }
                }
            };
        }
        match self {
            Self::Tan => pictures!("tan"),
            Self::Ada => pictures!("ada"),
            Self::Pano => pictures!("pano"),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Look {
    #[default]
    Night,
    Day,
    /// Light from seven to seven, by the clock of the chosen place.
    Auto,
}

impl Look {
    pub const ALL: [Self; 3] = [Self::Night, Self::Day, Self::Auto];

    /// What the plan calls it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Night => "night",
            Self::Day => "day",
            Self::Auto => "auto",
        }
    }

    #[must_use]
    pub fn words(self) -> Words {
        match self {
            Self::Night => t("Gece", "Night"),
            Self::Day => t("Gündüz", "Day"),
            Self::Auto => t("Saate göre", "By time of day"),
        }
    }

    fn told(self) -> Words {
        match self {
            Self::Night => t("Hep koyu.", "Always dark."),
            Self::Day => t("Hep açık.", "Always light."),
            Self::Auto => {
                t("Gündüz açık, akşam olunca koyu.", "Light during the day, dark in the evening.")
            }
        }
    }

    fn sign(self) -> Icon {
        match self {
            Self::Night => Icon::Moon,
            Self::Day => Icon::Sun,
            Self::Auto => Icon::Clock,
        }
    }

    /// How the pages look now. Without a clock `Auto` is dark.
    #[must_use]
    pub fn mood(self, clock: Option<&str>) -> Mood {
        let hour = clock.and_then(|time| time.get(..2)?.parse::<u8>().ok());
        match self {
            Self::Day => Mood::Day,
            Self::Auto if hour.is_some_and(|hour| (7..19).contains(&hour)) => Mood::Day,
            _ => Mood::Night,
        }
    }

    /// The one `steps` further on, without going round.
    #[must_use]
    pub fn beside(self, steps: i8) -> Self {
        Self::ALL[(self as i8 + steps).clamp(0, 2) as usize]
    }
}

/// The pictures in the size they are shown at.
#[derive(Default)]
pub struct Previews(RefCell<Vec<(Shown, Rc<Picture>)>>);

/// Which one: desktop, mood, language and width in pixels.
type Shown = (Desktop, Mood, Lang, u32);

impl Previews {
    fn of(&self, desktop: Desktop, env: &Env, width: f32) -> Option<Rc<Picture>> {
        let px = (width * env.scale).round() as u32;
        let shown = (desktop, env.mood, env.lang, px);
        let mut all = self.0.borrow_mut();
        if let Some((_, picture)) = all.iter().find(|(one, _)| *one == shown) {
            return Some(Rc::clone(picture));
        }
        let round = env.corner(Corner::Row) * env.scale / px as f32;
        let picture = Rc::new(unpacked(desktop.drawn(env.mood, env.lang), round)?);
        let picture = Rc::new(picture.cover(px, (px as f32 * SHAPE).round() as u32));
        // Night and day stay, so that one can go to and fro; another language or size replaces them.
        all.retain(|((.., lang, width), _)| (*lang, *width) == (env.lang, px));
        all.push((shown, Rc::clone(&picture)));
        Some(picture)
    }
}

/// Height by width of the pictures.
const SHAPE: f32 = 0.625;

/// One of our own pictures, with corners as round as this part of its width.
fn unpacked(jpeg: &[u8], round: f32) -> Option<Picture> {
    let options = DecoderOptions::new_safe().jpeg_set_out_colorspace(ColorSpace::RGBA);
    let mut decoder = JpegDecoder::new_with_options(ZCursor::new(jpeg), options);
    let mut rgba = decoder.decode().ok()?;
    let (width, height) = decoder.dimensions()?;
    let radius = round * width as f32;
    for (n, pixel) in rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (x, y) = ((n % width) as f32 + 0.5, (n / width) as f32 + 0.5);
        let from_side = x.min(width as f32 - x);
        let from_end = y.min(height as f32 - y);
        if from_side < radius && from_end < radius {
            let far = (radius - from_side).hypot(radius - from_end);
            pixel[3] = ((radius - far + 0.5).clamp(0.0, 1.0) * 255.0) as u8;
        }
    }
    Picture::from_rgba(width as u32, height as u32, &rgba)
}

#[must_use]
pub fn view(app: &Installer, env: &Env) -> Node<All> {
    let gap = env.pick(14.0, 20.0);
    let width = ((Ground::of(env).content(env) - 2.0 * gap) / 3.0).floor();
    let mut light = segmented("look", Some(app.look as usize));
    for look in Look::ALL {
        light = light.or_sign(look.sign(), look.words(), Some(All::Dress(look)));
    }
    let body = col![
        lead(
            env,
            t(
                "Birini seç. Sonra istediğin an Hale Merkezi’nden değiştirebilirsin.",
                "Choose one. You can change it at any time later in Hale Center.",
            ),
        ),
        cards(app, env, width, gap),
        row![
            light,
            row![key_cap("↑"), key_cap("↓")].gap(6.0),
            text(app.look.told()).size(15.0).ink(Ink::Text2)
        ]
        .gap(18.0)
        .items(Align::Center),
    ]
    .gap(env.pick(18.0, 30.0));
    let keys = row![key_cap("←"), key_cap("→")].gap(6.0);
    let foot = Foot::new(app, action(t("Devam", "Continue"), All::Next)).link(keys);
    on_sheet(app, env, foot, t("Masaüstün nasıl olsun?", "How should your desktop look?"), body)
}

/// The desktops beside each other, all as high as the one with most to say. So the grounds, what stands on
/// them, and what can be pressed are three layers.
fn cards(app: &Installer, env: &Env, width: f32, gap: f32) -> Node<All> {
    let round = env.corner(Corner::Card);
    let grounds =
        Desktop::ALL.map(|_| space().width(width).height(FILL).radius(round).back(env.tint()));
    let told = Desktop::ALL.map(|desktop| card(app, env, desktop, width));
    let touch = Desktop::ALL.map(|desktop| {
        let (id, chosen) = (format!("style-{}", desktop.name()), app.desktop == desktop);
        pressable(id.as_str(), Some(All::Settle(desktop)), move |touched| {
            let (ink, line) = match (chosen, touched.focused || touched.hovered) {
                (true, _) => (Ink::Accent, 3.0),
                (_, true) => (Ink::Border, 2.0),
                _ => (Ink::Raw(hale_ui::Color::CLEAR), 0.0),
            };
            space().fill().radius(round).edge(ink, [line; 4])
        })
        .width(width)
        .height(FILL)
    });
    stack([
        row(grounds).gap(gap).height(FILL),
        row(told).gap(gap).items(Align::Start),
        row(touch).gap(gap).height(FILL),
    ])
}

/// A desktop: its picture, its name, for whom it is and where everything is on it.
fn card(app: &Installer, env: &Env, desktop: Desktop, width: f32) -> Node<All> {
    const PAD: f32 = 9.0;
    let shown = width - 2.0 * PAD;
    let drawn = app.previews.of(desktop, env, shown);
    let words = env.pick(14.0, 16.0);
    let mut name = vec![heading(desktop.title()).size(env.pick(18.0, 22.0)).width(FILL)];
    if app.desktop == desktop {
        name.push(icon(Icon::Check, 22.0, 2.2, Ink::Accent));
    }
    let drawn = drawn.map_or_else(space, |drawn| picture(&drawn));
    col![
        drawn.width(shown).height((shown * SHAPE).round()),
        col![
            row(name).width(FILL).items(Align::Center).height(28.0),
            text(desktop.for_whom()).size(words).medium().ink(Ink::AccentText),
            text(desktop.told()).size(words).ink(Ink::Text2),
        ]
        .gap(4.0)
        .width(FILL)
        .pad_xy(7.0, 0.0),
    ]
    .gap(env.pick(10.0, 14.0))
    .width(width)
    .pad_each(PAD, PAD, PAD, 16.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn by_the_hour_it_is_light_from_seven_to_seven() {
        for (clock, mood) in [
            (Some("06:59"), Mood::Night),
            (Some("07:00"), Mood::Day),
            (Some("18:59"), Mood::Day),
            (Some("19:00"), Mood::Night),
            (Some("?"), Mood::Night),
            (None, Mood::Night),
        ] {
            assert_eq!(Look::Auto.mood(clock), mood, "{clock:?}");
        }
        assert_eq!(Look::Day.mood(Some("23:00")), Mood::Day);
        assert_eq!(Look::Night.mood(Some("12:00")), Mood::Night);
    }

    #[test]
    fn the_arrows_stop_at_the_ends() {
        assert_eq!(Look::Night.beside(-1), Look::Night);
        assert_eq!(Look::Night.beside(1), Look::Day);
        assert_eq!(Look::Auto.beside(1), Look::Auto);
        assert_eq!(Desktop::Tan.beside(-1), Desktop::Tan);
        assert_eq!(Desktop::Tan.beside(1), Desktop::Ada);
        assert_eq!(Desktop::Pano.beside(1), Desktop::Pano);
    }

    #[test]
    fn every_picture_can_be_unpacked_and_all_are_small() {
        let mut bytes = 0;
        for desktop in Desktop::ALL {
            for (mood, lang) in [
                (Mood::Night, Lang::Tr),
                (Mood::Night, Lang::En),
                (Mood::Day, Lang::Tr),
                (Mood::Day, Lang::En),
            ] {
                let jpeg = desktop.drawn(mood, lang);
                let picture = unpacked(jpeg, 0.04).unwrap();
                assert_eq!((picture.width(), picture.height()), (880, 550));
                bytes += jpeg.len();
            }
        }
        assert!(bytes < 900_000, "{bytes}");
    }

    /// The engine takes every desktop and every look that can be chosen here.
    #[test]
    fn the_names_are_those_of_the_plan() {
        let names = Desktop::ALL.map(Desktop::name);
        assert_eq!(names, ["tan", "ada", "pano"]);
        assert_eq!(Desktop::default().name(), "tan");
    }
}
