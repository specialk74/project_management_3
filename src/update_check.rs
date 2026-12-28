//! Avviso di una versione più recente su GitHub.
//!
//! All'avvio, e poi ogni [`EVERY`], un thread di background chiede a GitHub qual è
//! l'ultima release; se è più recente di [`crate::VERSION`] la lascia in una casella
//! che la UI preleva con [`take_newer`]. Il programma non scarica e non installa nulla.
//!
//! Best-effort come `git_autosync`: senza rete o senza `curl` (c'è su macOS, su
//! Windows 10+ e su quasi tutti i Linux) non succede nulla e non compare niente.
//! Vale solo per le versioni pubblicate: una build locale ha il numero di
//! `Cargo.toml`, sempre più vecchio dell'ultima release, e avviserebbe a ogni avvio.

use std::process::Command;
use std::sync::Mutex;
use std::time::Duration;

/// Pagina che GitHub reindirizza all'ultima release (`…/releases/tag/v0.38.6`).
pub const LATEST_URL: &str = "https://github.com/specialk74/project_management_3/releases/latest";

/// Ogni quanto ricontrollare: il programma può restare aperto per giorni.
const EVERY: Duration = Duration::from_secs(12 * 60 * 60);

/// Versione più recente trovata, in attesa di essere mostrata.
static NEWER: Mutex<Option<String>> = Mutex::new(None);

/// Avvia i controlli in background (niente nelle build locali). `on_found` serve a
/// ridisegnare la finestra, che altrimenti aspetterebbe un movimento del mouse.
pub fn start(on_found: impl Fn() + Send + 'static) {
    if option_env!("PJM_VERSION").is_none() {
        return;
    }
    std::thread::spawn(move || {
        loop {
            if let Some(v) = fetch_latest().filter(|v| is_newer(v, crate::VERSION)) {
                if let Ok(mut slot) = NEWER.lock() {
                    *slot = Some(v);
                }
                on_found();
            }
            std::thread::sleep(EVERY);
        }
    });
}

/// Preleva (azzerandola) la versione più recente trovata.
pub fn take_newer() -> Option<String> {
    NEWER.lock().ok().and_then(|mut slot| slot.take())
}

/// Chiede a GitHub l'ultima versione pubblicata: solo le intestazioni della
/// risposta, senza inviare nulla sul programma o sui dati.
fn fetch_latest() -> Option<String> {
    let out = Command::new("curl")
        .args(["--silent", "--head", "--max-time", "20", LATEST_URL])
        .output()
        .ok()?;
    version_in_redirect(&String::from_utf8_lossy(&out.stdout))
}

/// La versione nell'intestazione `location: …/releases/tag/vX.Y.Z`.
fn version_in_redirect(headers: &str) -> Option<String> {
    let tag = headers.lines().find_map(|l| {
        let (name, value) = l.split_once(':')?;
        name.eq_ignore_ascii_case("location")
            .then(|| value.trim().rsplit_once("/releases/tag/v"))?
    })?;
    parse(tag.1).map(|_| tag.1.to_string())
}

/// `X.Y.Z` in numeri: come testo, 0.38.10 verrebbe prima di 0.38.9.
fn parse(v: &str) -> Option<[u32; 3]> {
    let parts: Vec<u32> = v.split('.').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    parts.try_into().ok()
}

fn is_newer(latest: &str, current: &str) -> bool {
    matches!((parse(latest), parse(current)), (Some(l), Some(c)) if l > c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_as_numbers() {
        assert!(is_newer("0.38.10", "0.38.9"));
        assert!(is_newer("0.39.0", "0.38.12"));
        assert!(!is_newer("0.38.6", "0.38.6"));
        assert!(!is_newer("0.38.5", "0.38.6"));
        assert!(!is_newer("0.39", "0.38.6"), "formato inatteso: nessun avviso");
    }

    #[test]
    fn version_is_read_from_the_redirect() {
        let h = |loc: &str| format!("HTTP/2 302\r\nserver: github.com\r\n{loc}\r\n\r\n");
        let url = "https://github.com/a/b/releases/tag/v0.38.6";
        assert_eq!(version_in_redirect(&h(&format!("location: {url}"))).as_deref(), Some("0.38.6"));
        assert_eq!(version_in_redirect(&h(&format!("Location: {url}"))).as_deref(), Some("0.38.6"));
        // Nessuna release, pagina diversa (es. accesso alla rete aziendale), nessuna risposta.
        assert_eq!(version_in_redirect(&h("location: https://github.com/a/b/releases")), None);
        assert_eq!(version_in_redirect(&h("location: https://x/releases/tag/v<b>")), None);
        assert_eq!(version_in_redirect(""), None);
    }

    /// Risposta vera di GitHub: `cargo test latest_release -- --ignored`.
    #[test]
    #[ignore = "usa la rete"]
    fn latest_release_is_readable_from_github() {
        let v = fetch_latest().expect("ultima versione");
        assert!(is_newer(&v, "0.38.0"), "{v}");
    }
}
