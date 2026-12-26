//! Icône dans la zone de notification Windows : changer de DNS sans ouvrir la fenêtre.
use crate::i18n::{tr, Lang, Msg};
use crate::providers::PROVIDERS;
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

pub enum Action {
    Automatic,
    Variant(usize, usize),
}

fn esc(s: &str) -> String {
    s.replace('&', "&&")
}

/// Crée l'icône (à appeler depuis le thread principal, qui pompe les messages Windows).
/// Retourne `None` si la création échoue : l'application fonctionne alors sans.
pub fn create(lang: Lang) -> Option<TrayIcon> {
    let menu = Menu::new();
    for (i, p) in PROVIDERS.iter().enumerate() {
        if p.variants.len() == 1 {
            menu.append(&MenuItem::with_id(format!("v{i}_0"), esc(p.name), true, None)).ok()?;
        } else {
            let sub = Submenu::new(esc(p.name), true);
            for (j, v) in p.variants.iter().enumerate() {
                sub.append(&MenuItem::with_id(format!("v{i}_{j}"), esc(v.name.get(lang)), true, None)).ok()?;
            }
            menu.append(&sub).ok()?;
        }
    }
    menu.append(&PredefinedMenuItem::separator()).ok()?;
    menu.append(&MenuItem::with_id("auto", esc(tr(lang, Msg::Revert)), true, None)).ok()?;
    // Ressource n°1 : l'icône embarquée dans l'exécutable (build.rs).
    let icon = Icon::from_resource(1, None).ok()?;
    TrayIconBuilder::new().with_menu(Box::new(menu)).with_tooltip("DNSflip").with_icon(icon).build().ok()
}

/// Actions demandées via le menu depuis le dernier appel.
pub fn poll() -> Vec<Action> {
    let mut out = vec![];
    while let Ok(ev) = MenuEvent::receiver().try_recv() {
        let id = ev.id().0.as_str();
        if id == "auto" {
            out.push(Action::Automatic);
        } else if let Some((i, j)) = id.strip_prefix('v').and_then(|r| r.split_once('_')) {
            if let (Ok(i), Ok(j)) = (i.parse(), j.parse()) {
                out.push(Action::Variant(i, j));
            }
        }
    }
    out
}
