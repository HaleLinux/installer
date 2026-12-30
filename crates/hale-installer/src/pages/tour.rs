//! While the system goes onto the disk there is time: what is worth knowing on the first day, slowly,
//! one thing after the other. Where something is depends on the desktop that was chosen.

use hale_ui::prelude::*;
use hale_ui::tokens::MOTION_SLOW;

use super::desktop::Desktop;
use crate::app::Msg;

/// How long one thing stays, in milliseconds.
const STAY: f64 = 14_000.0;

struct Card {
    head: Words,
    words: Words,
    keys: &'static [&'static str],
}

/// Where everything begins on the desktop that was chosen.
fn first(desktop: Desktop) -> [Card; 2] {
    let keys = &["Meta"];
    let search = t("Bir tuşla her şey", "Everything with one key");
    match desktop {
        Desktop::Tan => [
            Card {
                head: t("İşlerin solda durur", "Your work stands on the left"),
                words: t(
                    "Birlikte açtığın pencereler bir iş olur; birine basınca hepsi gelir. Uygulamaların onların altında. Gökyüzündeki halka günün: takvimindekiler saatinin yerinde durur.",
                    "Windows you use together become one piece of work, and one press brings all of them. Your applications are below. The ring in the sky is your day, with your appointments at their hours.",
                ),
                keys: &[],
            },
            Card {
                head: search,
                words: t(
                    "Bu tuşa bas ve yaz: uygulama, dosya, ayar ya da Memo’ya bir soru. Aynı yer sol sütunun en üstünde. Tuşun üzerinde Windows işareti olabilir.",
                    "Press this key and type: an application, a file, a setting or a question for Memo. The same place is at the top of the left column. The key may show the Windows logo.",
                ),
                keys,
            },
        ],
        Desktop::Ada => [
            Card {
                head: t("Uygulamaların altta", "Your applications are at the bottom"),
                words: t(
                    "Öndeki pencerenin menüleri üstteki ince çubuktadır. Çubuğun ortasındaki ada bir iş sürerken büyür: çalan müzik, süren bir yedekleme.",
                    "The menus of the window in front are in the thin bar at the top. The island in its middle grows while something is going on, such as music or a backup.",
                ),
                keys: &[],
            },
            Card {
                head: search,
                words: t(
                    "Bu tuşa bas ve yaz: uygulama, dosya, ayar ya da Memo’ya bir soru. Klavyende üzerinde Windows ya da Command işareti olabilir.",
                    "Press this key and type: an application, a file, a setting or a question for Memo. On your keyboard it may show the Windows or the Command sign.",
                ),
                keys,
            },
        ],
        Desktop::Pano => [
            Card {
                head: t("Başlat sol altta", "Start is at the bottom left"),
                words: t(
                    "Açık pencerelerin adları yanında sıralanır, saat ve bildirimler sağ altta. Dosyalarını masaüstüne de koyabilirsin.",
                    "The names of your open windows stand beside it; clock and notifications are at the bottom right. Files can lie on the desktop, too.",
                ),
                keys: &[],
            },
            Card {
                head: search,
                words: t(
                    "Bu tuş Başlat menüsünü açar. Hemen yazmaya başla: uygulama, dosya, ayar ya da Memo’ya bir soru. Tuşun üzerinde Windows işareti olabilir.",
                    "This key opens the start menu. Just begin to type: an application, a file, a setting or a question for Memo. The key may show the Windows logo.",
                ),
                keys,
            },
        ],
    }
}

fn cards(desktop: Desktop) -> Vec<Card> {
    let mut all = Vec::from(first(desktop));
    all.extend([
        Card {
            head: t("Memo hep yanında", "Memo is always beside you"),
            words: t(
                "Bu tuşlar ekranın kenarında bir sohbet açar. Yaptığın işi bırakmadan sorabilirsin.",
                "These keys open a chat at the edge of the screen. Ask without leaving what you are doing.",
            ),
            keys: &["Meta", "M"],
        },
        Card {
            head: t("Beğendiğin gibi olsun", "Make it look like yours"),
            words: t(
                "Memo’ya nasıl bir masaüstü istediğini anlat ya da beğendiğin bir ekran görüntüsünü ver. Renkleri, yazıyı ve duvar kağıdını ona göre değiştirir; istersen hepsi geri gelir. Masaüstünün kendisini de Hale Merkezi’nden değiştirebilirsin.",
                "Tell Memo what kind of desktop you want, or give it a screenshot you like. It changes colours, letters and wallpaper to match, and all of it can be undone. The desktop itself can be changed in Hale Center.",
            ),
            keys: &[],
        },
        Card {
            head: t("Önemli işler sana sorulur", "Important things ask you first"),
            words: t(
                "Memo uygulama kurar, sesi ve ekranı ayarlar. Güvenliği ilgilendiren işler için Enter’ı basılı tutman, geri alınamayanlar için parolan gerekir.",
                "Memo installs applications and sets sound and display by itself. For anything about security you hold Enter, and what cannot be undone needs your password.",
            ),
            keys: &[],
        },
        Card {
            head: t("Ne olduysa akışta", "Activity shows what happened"),
            words: t(
                "Sistemin ve Memo’nun yaptıkları orada sırayla durur. Çoğunu oradan geri alabilirsin.",
                "What the system and Memo did is listed there in order. Most of it can be undone from there.",
            ),
            keys: &["Meta", "A"],
        },
        Card {
            head: t("Gerçek onay ekranı", "The real approval screen"),
            words: t(
                "Bir istek beklerken bu tuşlar gerçek onay ekranını açar. Hiçbir uygulama onun yerine geçemez.",
                "When a request is waiting, these keys open the real approval screen. No application can take its place.",
            ),
            keys: &["Ctrl", "Alt", "Shift", "Esc"],
        },
        Card {
            head: t("Güncellemeler seni bekletmez", "Updates do not keep you waiting"),
            words: t(
                "Yeni sürüm sen çalışırken hazırlanır, yeniden başlatınca devreye girer. Bir şey ters giderse açılışta öncekine dönersin.",
                "The new version is prepared while you work and used after a restart. If something is wrong, you go back to the one before.",
            ),
            keys: &[],
        },
    ]);
    all
}

/// The card that is on since `begin`, beside its keys.
#[must_use]
pub fn view(desktop: Desktop, begin: f64, env: &Env) -> Node<Msg> {
    let since = (env.now - begin).max(0.0);
    let (turn, at) = ((since / STAY) as usize, since % STAY);
    let fade = f64::from(MOTION_SLOW);
    env.again_in(STAY - at + 1.0);
    // In and out, so that nothing jumps while somebody reads.
    let seen = if env.still { 1.0 } else { (at / fade).min((STAY - at) / fade).clamp(0.0, 1.0) };
    if seen < 1.0 {
        env.again_in(16.0);
    } else if !env.still {
        env.again_in(STAY - fade - at + 1.0);
    }
    let mut all = cards(desktop);
    let count = all.len();
    let Card { head, words, keys } = all.swap_remove(turn % count);
    let told = col![heading(head).size(22.0), text(words).size(16.0).ink(Ink::Text2),]
        .gap(6.0)
        .width(FILL);
    let mut parts = vec![told];
    if !keys.is_empty() {
        parts.push(row(keys.iter().map(|k| Node::from(key_cap(*k)))).gap(8.0));
    }
    // As high as the longest one, so that nothing moves when the next one comes.
    row(parts)
        .gap(28.0)
        .items(Align::Center)
        .width(FILL)
        .height(env.pick(100.0, 104.0))
        .opacity(seen as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_desktop_is_told_in_every_language() {
        for code in ["de", "fr", "es", "az"] {
            let tongue = crate::tongues::of(Some(code)).unwrap();
            for card in Desktop::ALL.into_iter().flat_map(cards) {
                for words in [card.head, card.words] {
                    assert_ne!(tongue.say(&words.en), words.en, "{code}");
                }
            }
        }
    }
}
