//! A moment of patience: the computer is being looked at.

use hale_ui::prelude::*;

use super::stage::{Foot, back, lead, on_sheet};
use crate::app::{Installer, Msg, Seen};

#[must_use]
pub fn view(app: &Installer, env: &Env) -> Node<Msg> {
    let failed = matches!(app.seen, Seen::Failed);
    let (asked, under) = if app.is_unattended() {
        (
            t("Hazırlanan plan bekleniyor", "Waiting for the prepared plan"),
            t(
                "Bu bilgisayar için bir kurulum planı verilmiş; gelince kurulum kendiliğinden başlar. Geri dönersen her şeyi kendin seçersin.",
                "A plan was given for this computer, and the installation starts by itself when it arrives. Go back to choose everything yourself.",
            ),
        )
    } else if failed {
        (
            t("Bilgisayara bakılamadı", "Your computer could not be checked"),
            t(
                "Diskler ve bağlantı okunamadı. Hiçbir şey değişmedi. Yeniden dene; yine olmazsa bilgisayarı yeniden başlat.",
                "The disks and the connection could not be read. Nothing was changed. Try again, and if that does not help, restart the computer.",
            ),
        )
    } else {
        (
            t("Bilgisayarına bakılıyor", "Checking your computer"),
            t(
                "Diskler, internet bağlantısı ve üzerindeki sistemler. Birkaç saniye sürer, hiçbir şey değişmez.",
                "The disks, the connection and the systems on it. This takes a few seconds and changes nothing.",
            ),
        )
    };
    let mut parts = vec![lead(env, under)];
    if !failed {
        parts.push(ring(RingState::Working).size(56.0).into());
    }
    let mut foot = if failed { Foot::plain(RingState::Failed) } else { Foot::beside(app) };
    foot = foot.left(back());
    if failed {
        foot = foot.right(action(t("Yeniden dene", "Try again"), Msg::Look));
    }
    on_sheet(app, env, foot, asked, column(parts).gap(env.pick(28.0, 40.0)))
}
