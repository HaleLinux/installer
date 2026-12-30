//! Which applications from the start?

use hale_install::apps::{App as Entry, Catalogue};
use hale_install::layout::{OVERHEAD, SYSTEM_SPACE};
use hale_ui::prelude::*;
use hale_ui::{Color, Corner, icon, pressable};

use super::disk::Mode;
use super::stage::{lead, on_sheet};
use crate::app::{Installer, Msg as All};
use crate::words::{count, size};

#[derive(Clone)]
pub enum Msg {
    Group(usize),
    /// A row in the open group.
    Toggle(usize),
}

pub struct State {
    list: &'static Catalogue,
    group: usize,
    /// One entry for each application of the catalogue.
    chosen: Vec<bool>,
    /// Somebody tried to go on with more than fits.
    refused: bool,
}

impl State {
    #[must_use]
    pub fn new() -> Self {
        let list = Catalogue::built_in();
        Self {
            list,
            group: 0,
            chosen: list.apps.iter().map(|a| a.selected).collect(),
            refused: false,
        }
    }

    /// The group so many further on or back; after the last one comes the first.
    pub fn turn(&mut self, steps: isize, cx: &mut Cx<All>) {
        let count = self.list.groups.len().max(1) as isize;
        let next = (self.group as isize + steps).rem_euclid(count) as usize;
        self.update(&Msg::Group(next), cx);
    }

    /// The applications of a group with their number in the catalogue.
    fn group(&self, group: usize) -> impl Iterator<Item = (usize, &'static Entry)> + use<> {
        let id = self.list.groups.get(group).map(|g| g.id.as_str());
        self.list.apps.iter().enumerate().filter(move |(_, a)| Some(a.group.as_str()) == id)
    }

    #[must_use]
    pub fn names(&self) -> Vec<&'static str> {
        self.entries().map(|a| a.name.as_str()).collect()
    }

    #[must_use]
    pub fn ids(&self) -> Vec<&'static str> {
        self.entries().map(|a| a.id.as_str()).collect()
    }

    fn entries(&self) -> impl Iterator<Item = &'static Entry> {
        self.list.apps.iter().zip(&self.chosen).filter(|(_, on)| **on).map(|(a, _)| a)
    }

    /// Bytes to download and bytes on the disk, with what the applications share.
    #[must_use]
    pub fn sizes(&self) -> (u64, u64) {
        let ids: Vec<String> = self.entries().map(|a| a.id.clone()).collect();
        (self.list.download_size(&ids), self.list.installed_size(&ids))
    }

    pub fn update(&mut self, msg: &Msg, cx: &mut Cx<All>) {
        self.refused = false;
        match *msg {
            Msg::Group(row) => {
                self.group = row.min(self.list.groups.len().saturating_sub(1));
                cx.to_top("apps");
                // The arrows and Space mean the applications again.
                cx.focus("apps");
            }
            Msg::Toggle(row) => {
                if let Some((at, _)) = self.group(self.group).nth(row) {
                    self.chosen[at] = !self.chosen[at];
                }
            }
        }
    }
}

impl Default for State {
    fn default() -> Self {
        Self::new()
    }
}

/// What is left on the disk when everything is installed. `None` when it does not fit.
fn left(app: &Installer) -> Option<u64> {
    let disk = app.chosen_disk()?;
    let space = match app.disk.mode(Some(disk)) {
        Mode::Erase => disk.size,
        Mode::Alongside => disk.space()?.size,
    };
    space.checked_sub(OVERHEAD + SYSTEM_SPACE + app.apps.sizes().1)
}

pub fn refuse(app: &mut Installer) -> Option<&'static str> {
    app.apps.refused = left(app).is_none();
    app.apps.refused.then_some("apps")
}

#[must_use]
pub fn view(app: &Installer, env: &Env) -> Node<All> {
    let state = &app.apps;
    let rows: Vec<_> = state
        .group(state.group)
        .map(|(_, a)| {
            item(a.name.clone())
                .detail(t(a.line.tr.clone(), a.line.en.clone()))
                .right(size(a.download))
        })
        .collect();
    let on: Vec<bool> = state.group(state.group).map(|(at, _)| state.chosen[at]).collect();
    let under = t(
        "İşaretlediklerin kurulumla birlikte gelir. Hepsini sonradan da kurabilir ya da kaldırabilirsin.",
        "What you tick is installed along with Hale. You can add or remove anything later.",
    );
    let list = choices("apps", rows, on, |row| All::Apps(Msg::Toggle(row))).autofocus();
    let body =
        col![lead(env, under), groups(state, env), list.height(FILL).width(FILL), total(app)]
            .gap(env.pick(16.0, 24.0))
            .fill();
    let head = t("Hangi uygulamalar gelsin?", "Which applications do you want?");
    let keys = row![key_cap("←"), key_cap("→")].gap(6.0);
    on_sheet(app, env, super::next(app).link(keys), head, body)
}

/// Tiles beside each other.
const BESIDE: usize = 4;

/// What the applications are for, as tiles above the list: so their descriptions have all its width.
fn groups(state: &State, env: &Env) -> Node<All> {
    let gap = env.pick(8.0, 12.0);
    let tiles = state.list.groups.iter().enumerate().map(|(n, group)| {
        let on = state.group(n).filter(|(at, _)| state.chosen[*at]).count();
        let name = t(group.name.tr.clone(), group.name.en.clone());
        let id = format!("group-{}", group.id);
        let (sign, open) = (sign(&group.id), state.group == n);
        pressable(id.as_str(), Some(All::Apps(Msg::Group(n))), move |touched| {
            tile(touched.env, (sign, name, on), open, touched.hovered, touched.focused)
        })
        .width(FILL)
    });
    let mut tiles: Vec<Node<All>> = tiles.collect();
    let mut lines = Vec::new();
    while !tiles.is_empty() {
        let rest = tiles.split_off(tiles.len().min(BESIDE));
        lines.push(row(std::mem::replace(&mut tiles, rest)).gap(gap).width(FILL));
    }
    column(lines).gap(gap).width(FILL)
}

fn tile(
    env: &Env,
    (sign, name, on): (Icon, Words, usize),
    open: bool,
    hovered: bool,
    focused: bool,
) -> Node<All> {
    let ink = if open { Ink::OnAction } else { Ink::Text };
    let name = text(name).size(env.pick(14.0, 16.0)).lines(1).ink(ink);
    let name = if open { name.strong() } else { name.medium() };
    let quiet = if open { ink } else { Ink::Accent };
    let mut parts = vec![icon(sign, 20.0, 1.7, quiet), Node::from(name).width(FILL)];
    if on > 0 {
        parts.push(text(on.to_string()).size(14.0).strong().ink(quiet).into());
    }
    let back = match (open, hovered) {
        (true, _) => Ink::Action,
        (_, true) => Ink::Hover,
        _ => env.tint(),
    };
    let edge = if focused { Ink::Accent } else { Ink::Raw(Color::CLEAR) };
    row(parts)
        .gap(10.0)
        .items(Align::Center)
        .width(FILL)
        .height(env.pick(44.0, 54.0))
        .pad_xy(env.pick(12.0, 14.0), 0.0)
        .back(back)
        .edge(edge, [2.0; 4])
        .radius(env.corner(Corner::Row))
}

fn sign(group: &str) -> Icon {
    match group {
        "web" => Icon::World,
        "office" => Icon::Document,
        "picture" => Icon::Palette,
        "media" => Icon::Music,
        "chat" => Icon::Chat,
        "development" => Icon::Terminal,
        "tools" => Icon::Settings,
        _ => Icon::Grid,
    }
}

/// The sum below the lists.
fn total(app: &Installer) -> Node<All> {
    let state = &app.apps;
    let (download, installed) = state.sizes();
    let chosen = state.names().len();
    let what = if chosen == 0 {
        t("Hiçbir uygulama seçilmedi", "No application is chosen")
    } else {
        count(chosen, "uygulama", "application", "applications")
    };
    let mut parts = vec![text(what).size(16.0).strong().into()];
    if chosen > 0 {
        let (down, there) = (size(download), size(installed));
        let sizes = t(
            format!("{} iner, {} yer tutar", down.tr, there.tr),
            format!("{} to download, {} on the disk", down.en, there.en),
        );
        parts.push(text(sizes).size(16.0).figures().ink(Ink::Text2).into());
    }
    parts.push(spring());
    match left(app) {
        Some(bytes) => {
            let bytes = size(bytes);
            let words = t(
                format!("Diskte {} boş kalır", bytes.tr),
                format!("{} left free on the disk", bytes.en),
            );
            parts.push(text(words).size(16.0).figures().ink(Ink::Text2).into());
        }
        None => {
            let ink = if state.refused { Ink::Red } else { Ink::Orange };
            let words = t(
                "Bu kadarı diske sığmaz, birkaçını çıkar",
                "This will not fit on the disk, remove a few",
            );
            parts.push(text(words).size(16.0).strong().ink(ink).into());
        }
    }
    row(parts).gap(16.0).items(Align::Baseline).width(FILL)
}
