//! Where does it go, and what happens to what is there?

use hale_ui::prelude::*;

use super::stage::{Foot, Ground, lead, on_sheet};
use crate::app::{Installer, Msg as All};
use crate::machine::{Disk, Kind, Machine};
use crate::words::{list, size};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    /// The whole disk, everything on it goes.
    #[default]
    Erase,
    /// Into the free space, nothing else is touched.
    Alongside,
}

#[derive(Clone)]
pub enum Msg {
    Pick(usize),
    Mode(usize),
}

#[derive(Default)]
pub struct State {
    /// The chosen disk in the list of the machine.
    pub at: usize,
    /// What the person wants; possible or not depends on the disk.
    wanted: Option<Mode>,
    picked: bool,
}

impl State {
    /// A new look at the computer: the choice stays when the disk is still there.
    pub fn found(&mut self, disks: &[Disk]) {
        if !self.picked || disks.get(self.at).is_none_or(|d| !d.usable) {
            // A stick somebody forgot is not where a system belongs.
            let inside = disks.iter().position(|d| d.usable && !d.removable);
            self.at = inside.or_else(|| disks.iter().position(|d| d.usable)).unwrap_or(0);
            self.picked = false;
        }
    }

    /// How the disk is used. Next to another system when there is one and room for both: nobody
    /// loses anything by pressing Enter too quickly.
    #[must_use]
    pub fn mode(&self, disk: Option<&Disk>) -> Mode {
        let Some(disk) = disk.filter(|d| d.space().is_some()) else { return Mode::Erase };
        self.wanted.unwrap_or(if disk.contents().is_empty() {
            Mode::Erase
        } else {
            Mode::Alongside
        })
    }

    pub fn update(&mut self, msg: &Msg) {
        match *msg {
            Msg::Pick(row) => {
                self.at = row;
                self.picked = true;
                self.wanted = None;
            }
            Msg::Mode(row) => {
                self.wanted = Some(if row == 0 { Mode::Alongside } else { Mode::Erase })
            }
        }
    }
}

/// Nobody has to be asked: there is one disk inside the computer and nothing to be seen on it. The last
/// page says what happens to it, and there it can still be changed.
#[must_use]
pub fn is_clear(disks: &[Disk]) -> bool {
    // A built-in disk that cannot be used has a reason, and the page tells it.
    let mut worth = disks.iter().filter(|d| d.usable || !d.removable);
    let (one, more) = (worth.next(), worth.next());
    one.is_some_and(|d| d.usable && !d.removable && d.contents().is_empty()) && more.is_none()
}

pub fn refuse(app: &mut Installer) -> Option<&'static str> {
    app.chosen_disk().is_none_or(|d| !d.usable).then_some("disks")
}

/// The height of a row with two lines.
const ROW: f32 = 68.0;

#[must_use]
pub fn view(app: &Installer, env: &Env) -> Node<All> {
    let title = t("Hale nereye kurulsun?", "Where should Hale go?");
    let again = || link(t("Yeniden bak", "Look again"), All::Look).id("again").framed();
    let Some(disk) = app.chosen_disk() else {
        let body = note(
            Tone::Care,
            t("Bu bilgisayarda disk görünmüyor.", "No disk can be seen in this computer."),
            t(
                "Disk yeni takıldıysa kabloları kontrol et. Bazı dizüstülerde BIOS’taki “RAID” ya da “VMD” ayarı diski gizler; “AHCI” seçince görünür.",
                "If the disk is new, check its cables. On some laptops a setting in the BIOS called “RAID” or “VMD” hides the disk; with “AHCI” it can be seen.",
            ),
        );
        let main = action(t("Devam", "Continue"), All::Next).enabled(false);
        return on_sheet(app, env, Foot::new(app, main).link(again()), title, body);
    };
    let rows: Vec<_> = app.machine().map(rows).unwrap_or_default();
    let count = rows.len();
    let picker =
        choice("disks", rows, Some(app.disk.at), |row| All::Disk(Msg::Pick(row))).autofocus();
    let reasons = app.machine().map(reasons).unwrap_or_default();
    // Where every line counts, a reason is worth more than what is said again on the last page.
    let calm = reasons.is_empty() || !env.compact();
    let picker = picker.height(room(env, disk, &reasons, calm).min(count as f32 * ROW));
    let under = t(
        "Kurulum başlayana kadar hiçbir diske bir şey yazılmaz.",
        "Nothing is written to any disk until the installation starts.",
    );
    let mut body = if calm { vec![lead(env, under), picker] } else { vec![picker] };
    body.extend(reasons.into_iter().map(|why| text(why).size(14.0).ink(Ink::Text2).into()));
    if disk.usable {
        body.push(bar(disk));
        body.push(consequences(app, disk, app.disk.mode(Some(disk))));
    }
    let main = action(t("Devam", "Continue"), All::Next).enabled(disk.usable);
    let foot = Foot::new(app, main).link(again());
    on_sheet(app, env, foot, title, column(body).gap(gap(env)))
}

fn gap(env: &Env) -> f32 {
    env.pick(14.0, 26.0)
}

/// How high the list of disks may be, in half rows, so that one sees that it goes on: what is said about
/// the chosen disk is never pushed off the page.
fn room(env: &Env, disk: &Disk, reasons: &[Words], calm: bool) -> f32 {
    // Heading, foot and the edges of the sheet.
    let mut left = Ground::of(env).sheet[3] - env.pick(152.0, 225.0);
    if calm {
        left -= env.pick(24.0, 30.0) + gap(env);
    }
    for why in reasons {
        left -= if why.en.chars().count() > 110 { 40.0 } else { 20.0 } + gap(env);
    }
    if disk.usable {
        const BAR: f32 = 86.0;
        const NOTE: f32 = 74.0;
        const HINT: f32 = 12.0 + 40.0;
        let ways = if disk.space().is_some() { 2.0 * ROW + 16.0 } else { HINT };
        left -= BAR + ways + NOTE + 2.0 * gap(env);
    }
    (left / ROW * 2.0).floor().max(3.0) / 2.0 * ROW
}

/// A reason that is longer than this has no room in the row of the disk.
const SHORT: usize = 60;

/// What is said below the list, each reason once: it tells what can be done, so it is never cut.
fn reasons(machine: &Machine) -> Vec<Words> {
    let mut all: Vec<Words> = Vec::new();
    for why in machine.disks.iter().filter_map(|d| d.why_not.as_ref()) {
        if why.en.chars().count() > SHORT && !all.iter().any(|w| w.en == why.en) {
            all.push(why.clone());
        }
    }
    all
}

fn rows(machine: &Machine) -> Vec<hale_ui::Item> {
    machine.disks.iter().map(|disk| row_of(disk, machine.name_of(disk))).collect()
}

fn row_of(disk: &Disk, name: Words) -> hale_ui::Item {
    let detail = match (&disk.why_not, disk.contents()) {
        (Some(why), _) if why.en.chars().count() > SHORT => {
            t("Kullanılamıyor, nedeni aşağıda", "Cannot be used, the reason is below")
        }
        (Some(why), _) => why.clone(),
        (None, there) if there.is_empty() => t("Üzerinde bir şey görünmüyor", "It looks empty"),
        (None, there) => t(format!("Üzerinde: {}", there.tr), format!("On it: {}", there.en)),
    };
    let name = if disk.removable {
        t(format!("{} (USB)", name.tr), format!("{} (USB)", name.en))
    } else {
        name
    };
    item(name).detail(detail).right(size(disk.size)).icon(Icon::Disk).off(!disk.usable)
}

/// What is on the disk now. A bar has room for a handful of names.
fn bar(disk: &Disk) -> Node<All> {
    const NAMES: usize = 5;
    let mut pieces = disk.pieces();
    while pieces.len() > NAMES {
        // The smallest two neighbours become one.
        let at =
            (1..pieces.len()).min_by_key(|i| pieces[i - 1].size + pieces[*i].size).unwrap_or(1);
        let gone = pieces.remove(at);
        let kept = &mut pieces[at - 1];
        kept.size += gone.size;
        kept.kind = if kept.kind == Kind::Free { gone.kind } else { kept.kind };
        kept.name = t("Diğer bölümler", "Other partitions");
    }
    disk_bar(pieces.into_iter().map(|piece| {
        let ink = match piece.kind {
            Kind::System => Some(Ink::Text2),
            Kind::Data => Some(Ink::Text3),
            Kind::Helper => Some(Ink::Border),
            Kind::Free => None,
        };
        segment(piece.name, piece.size, ink)
    }))
}

/// What happens to it, said before anybody has to ask.
fn consequences(app: &Installer, disk: &Disk, mode: Mode) -> Node<All> {
    let there = disk.contents();
    let gone = if there.is_empty() {
        note(
            Tone::Plain,
            t("Diskin tamamı kullanılır.", "The whole disk is used."),
            t(
                "Üzerinde gözden kaçan bir şey varsa o da silinir.",
                "If there is something on it that cannot be seen, it is erased as well.",
            ),
        )
    } else {
        let more = if disk.is_member() {
            t(
                "Geri getirilemez. Birlikte çalıştığı disklerdeki dosyalar da açılamaz hale gelebilir.",
                "It cannot be brought back. Files on the disks that work together with it may become unreadable, too.",
            )
        } else {
            t(
                "Geri getirilemez. Gereken dosyaları önce başka bir diske al.",
                "It cannot be brought back. Copy what you need to another disk first.",
            )
        };
        let what =
            t(format!("Silinecek: {}.", there.tr), format!("This will be erased: {}.", there.en));
        note(Tone::Care, what, more)
    };
    let Some(space) = disk.space() else {
        let has_hint = !there.is_empty() && !disk.is_member();
        let why = if has_hint { no_room(app) } else { Words::default() };
        return col![gone, text(why).size(14.0).ink(Ink::Text2)].gap(12.0).width(FILL);
    };
    let systems = disk.systems();
    let others = if systems.is_empty() { there.clone() } else { list(&systems) };
    let free = size(space.size);
    let rows = vec![
        item(t("Yanına kur", "Install next to it"))
            .detail(t(
                format!("{} boş yere kurulur; {} olduğu gibi kalır", free.tr, others.tr),
                format!("Goes into {} of free space and leaves {} as it is", free.en, others.en),
            ))
            .right(&free),
        item(t("Tüm diski kullan", "Use the whole disk"))
            .detail(t(format!("Silinir: {}", there.tr), format!("Erased: {}", there.en)))
            .right(size(disk.size)),
    ];
    let at = usize::from(mode == Mode::Erase);
    let picker = choice("mode", rows, Some(at), |row| All::Disk(Msg::Mode(row)));
    let after = if mode == Mode::Erase {
        gone
    } else {
        note(
            Tone::Good,
            t("Hiçbir şey silinmez.", "Nothing is erased."),
            t(
                "Bilgisayar açılırken hangi sistemin başlayacağını seçebilirsin.",
                "When the computer starts you can choose which system you want.",
            ),
        )
    };
    col![Node::from(picker), after].gap(16.0).width(FILL)
}

/// Why it cannot go next to what is there.
fn no_room(app: &Installer) -> Words {
    let least = size(hale_install::layout::MIN_SPACE);
    if app.machine().is_some_and(|m| m.firmware == "bios") {
        return t(
            "Bu bilgisayar eski yöntemle (BIOS) açıldığı için başka bir sistemin yanına kurulamaz.",
            "This computer starts the old way (BIOS), so Hale cannot go next to another system.",
        );
    }
    t(
        format!(
            "Yanına kurmak için diskte en az {} bölümlenmemiş yer gerekir. Windows’ta Disk Yönetimi’nden bir bölümü küçültüp geri gelebilirsin.",
            least.tr
        ),
        format!(
            "To install next to it, the disk needs {} that belong to no partition. In Windows you can shrink one in Disk Management and come back.",
            least.en
        ),
    )
}
