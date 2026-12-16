#![cfg_attr(all(not(debug_assertions), windows), windows_subsystem = "windows")]

use dnsflip::platform::{self, Platform, Target};
use dnsflip::providers::{identify, PROVIDERS};
use eframe::egui;
use std::net::IpAddr;
use std::sync::mpsc::{channel, Receiver, Sender};

enum Msg {
    /// Résultat d'une application (message, succès)
    Done(Result<String, String>),
    /// DNS détectés
    Current(Vec<IpAddr>),
}

struct App {
    platform: Platform,
    ipv6: bool,
    busy: bool,
    current: Vec<IpAddr>,
    status: Option<Result<String, String>>,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
}

impl App {
    fn new() -> Self {
        let (tx, rx) = channel();
        let app = Self {
            platform: platform::detect_platform(),
            ipv6: false,
            busy: false,
            current: vec![],
            status: None,
            tx,
            rx,
        };
        app.refresh();
        app
    }

    fn refresh(&self) {
        let (tx, p) = (self.tx.clone(), self.platform);
        std::thread::spawn(move || {
            let targets: Vec<Target> = platform::discover(p).unwrap_or_default();
            let _ = tx.send(Msg::Current(platform::current_dns(p, &targets)));
        });
    }

    /// `None` = DNS automatique.
    fn apply(&mut self, label: String, servers: Option<Vec<IpAddr>>) {
        self.busy = true;
        self.status = None;
        let (tx, p) = (self.tx.clone(), self.platform);
        std::thread::spawn(move || {
            let res = platform::discover(p)
                .and_then(|t| platform::run(p, &platform::build(p, &t, servers.as_deref())))
                .map(|_| format!("DNS réglé sur {label}"));
            let _ = tx.send(Msg::Done(res));
            let targets = platform::discover(p).unwrap_or_default();
            let _ = tx.send(Msg::Current(platform::current_dns(p, &targets)));
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Done(r) => {
                    self.busy = false;
                    self.status = Some(r);
                }
                Msg::Current(c) => self.current = c,
            }
        }
        egui::Frame::new().inner_margin(16.0).show(ui, |ui| self.content(ui));
    }
}

impl App {
    fn content(&mut self, ui: &mut egui::Ui) {
        let active = identify(&self.current).map(|p| p.name);

        ui.heading("DNS en un clic");
        let now = match (active, self.current.is_empty()) {
            (Some(n), _) => n.to_string(),
            (None, true) => "automatique".into(),
            (None, false) => "personnalisé".into(),
        };
        ui.label(format!("Actuel : {now}"));
        ui.add_space(8.0);

        ui.add_enabled_ui(!self.busy, |ui| {
            let mut chosen = None;
            for p in PROVIDERS {
                let is_active = active == Some(p.name);
                let text = egui::RichText::new(format!(
                    "{}{}\n{}",
                    p.name,
                    if is_active { "  (actif)" } else { "" },
                    p.tagline
                ));
                let b = egui::Button::new(text)
                    .min_size(egui::vec2(ui.available_width(), 48.0))
                    .selected(is_active);
                if ui.add(b).clicked() {
                    chosen = Some(p);
                }
            }
            if let Some(p) = chosen {
                self.apply(p.name.to_string(), Some(p.servers(self.ipv6)));
            }
            ui.add_space(4.0);
            if ui
                .add(egui::Button::new("Automatique (DHCP)").min_size(egui::vec2(ui.available_width(), 32.0)))
                .clicked()
            {
                self.apply("automatique".into(), None);
            }
            ui.add_space(4.0);
            ui.checkbox(&mut self.ipv6, "Inclure les serveurs IPv6");
        });

        ui.add_space(6.0);
        if self.busy {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Application…");
            });
        } else {
            match &self.status {
                Some(Ok(m)) => { ui.colored_label(egui::Color32::from_rgb(60, 170, 90), m.clone()); }
                Some(Err(e)) => { ui.colored_label(egui::Color32::from_rgb(220, 70, 70), e.clone()); }
                None => {}
            }
        }
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([340.0, 520.0])
            .with_resizable(false)
            .with_title("dnsflip"),
        ..Default::default()
    };
    eframe::run_native("dnsflip", options, Box::new(|_| Ok(Box::new(App::new()))))
}
