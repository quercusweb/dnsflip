#![cfg_attr(all(not(debug_assertions), windows), windows_subsystem = "windows")]

use dnsflip::platform::{self, Platform};
use dnsflip::providers::{identify, Kind, PROVIDERS};
use gpui::{
    div, ease_out_quint, prelude::*, pulsating_between, px, rgb, size, Animation, AnimationExt, App, Bounds, Context, FontWeight, Rgba, SharedString,
    Stateful, Window, WindowBounds, WindowOptions,
};
use gpui_platform::application;
use std::time::Duration;
use std::net::IpAddr;

// Palette (mode clair : fond crème, cartes noires, accent orange)
const BG: u32 = 0xF1F0EE;
const INK: u32 = 0x111111;
const MUTED: u32 = 0x9A9895;
const CARD: u32 = 0xFAF9F8;
const LINE: u32 = 0xECEBE9;
const ORANGE: u32 = 0xFF4F1F;
const PEACH: u32 = 0xFFEDE6;
const RED: u32 = 0xD94B3B;
const GREEN: u32 = 0x35C46A;

struct DnsApp {
    platform: Platform,
    ipv6: bool,
    busy: bool,
    current: Vec<IpAddr>,
    expanded: Option<usize>,
    filter: Option<Kind>,
    status: Option<Result<String, String>>,
}

impl DnsApp {
    fn new(cx: &mut Context<Self>) -> Self {
        let mut app = Self {
            platform: platform::detect_platform(),
            ipv6: false,
            busy: false,
            current: vec![],
            expanded: None,
            filter: None,
            status: None,
        };
        app.refresh(cx);
        app
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        let p = self.platform;
        let task = cx.background_spawn(async move {
            let targets = platform::discover(p).unwrap_or_default();
            platform::current_dns(p, &targets)
        });
        cx.spawn(async move |this, cx| {
            let current = task.await;
            this.update(cx, |this, cx| {
                this.current = current;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// `servers = None` : retour au DNS automatique.
    fn apply(&mut self, label: String, servers: Option<Vec<IpAddr>>, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.status = None;
        cx.notify();
        let p = self.platform;
        let task = cx.background_spawn(async move {
            let res = platform::discover(p)
                .and_then(|t| platform::run(p, &platform::build(p, &t, servers.as_deref())))
                .map(|_| format!("DNS réglé sur {label}"));
            let targets = platform::discover(p).unwrap_or_default();
            (res, platform::current_dns(p, &targets))
        });
        cx.spawn(async move |this, cx| {
            let (res, current) = task.await;
            this.update(cx, |this, cx| {
                this.busy = false;
                this.status = Some(res);
                this.current = current;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

fn pill(id: impl Into<gpui::ElementId>, label: &str, bg: u32, fg: u32) -> Stateful<gpui::Div> {
    div()
        .id(id)
        .px_3()
        .py(px(6.))
        .rounded_full()
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .child(label.to_string())
}

fn dim(c: u32, a: f32) -> Rgba {
    let mut c = rgb(c);
    c.a = a;
    c
}

impl Render for DnsApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let active = identify(&self.current);

        // ---- Titre
        let header = div()
            .flex_none()
            .flex()
            .text_size(px(30.))
            .font_weight(FontWeight::SEMIBOLD)
            .child(div().text_color(rgb(INK)).child("DNS"))
            .child(div().text_color(rgb(ORANGE)).child("flip"));

        // ---- Carte noire : DNS actuel
        let (name, variant) = match active {
            Some((i, j)) => {
                let p = &PROVIDERS[i];
                let v = (p.variants.len() > 1).then(|| p.variants[j].name);
                (p.name.to_string(), v)
            }
            None if self.current.is_empty() => ("Automatique".to_string(), None),
            None => ("Personnalisé".to_string(), None),
        };
        let ips = if self.current.is_empty() {
            "Fourni par votre réseau (DHCP)".to_string()
        } else {
            self.current.iter().map(|i| i.to_string()).collect::<Vec<_>>().join("  ·  ")
        };
        let lit = if active.is_some() { 9 } else { 0 };
        let dots = div().flex().gap(px(5.)).children((0..30).map(move |n| {
            div().size(px(5.)).rounded_full().bg(if n < lit { rgb(ORANGE) } else { rgb(0x3A3A3A) })
        }));
        // LED verte : s'allume doucement quand un DNS connu est appliqué.
        let led = if active.is_some() {
            div()
                .flex_none()
                .size(px(18.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(dim(GREEN, 0.18))
                .child(div().size(px(8.)).rounded_full().bg(rgb(GREEN)))
                .with_animation(
                    "led-on",
                    Animation::new(Duration::from_millis(2400))
                        .repeat()
                        .with_easing(pulsating_between(0.55, 1.0)),
                    |el, t| el.opacity(t),
                )
                .into_any_element()
        } else {
            div()
                .flex_none()
                .size(px(18.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(dim(0xFFFFFF, 0.06))
                .child(div().size(px(8.)).rounded_full().bg(rgb(0x3A3A3A)))
                .into_any_element()
        };
        let hero_key = format!("hero-{name}-{}", variant.unwrap_or(""));
        let hero = div()
            .flex_none()
            .flex()
            .flex_col()
            .gap_3()
            .p(px(18.))
            .rounded(px(26.))
            .bg(rgb(INK))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(div().text_size(px(12.)).text_color(rgb(0x8A8885)).child("DNS actuel"))
                    .child(
                        div()
                            .px_2()
                            .py(px(3.))
                            .rounded_full()
                            .bg(if active.is_some() { dim(ORANGE, 0.2) } else { dim(0xFFFFFF, 0.12) })
                            .text_size(px(11.))
                            .text_color(if active.is_some() { rgb(ORANGE) } else { rgb(0xBDBBB8) })
                            .child(if active.is_some() { "Actif" } else { "Non détecté" }),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(led)
                    .child(
                        div()
                            .flex()
                            .items_end()
                            .gap_2()
                            .child(div().text_size(px(32.)).font_weight(FontWeight::MEDIUM).text_color(rgb(0xFFFFFF)).child(name))
                            .children(variant.map(|v| div().pb(px(5.)).text_size(px(17.)).text_color(rgb(0x6F6D6A)).child(v)))
                            // Le nom apparaît en fondu quand le DNS change.
                            .with_animation(
                                SharedString::from(hero_key),
                                Animation::new(Duration::from_millis(450)).with_easing(ease_out_quint()),
                                |el, t| el.opacity(t).mt(px(8. * (1. - t))),
                            ),
                    ),
            )
            .child(dots)
            .child(div().text_size(px(11.)).text_color(rgb(0x8A8885)).child(ips));

        // ---- Liste des fournisseurs (accordéon des variantes)
        let mut list = div().flex_none().flex().flex_col().rounded(px(22.)).bg(rgb(CARD)).overflow_hidden();
        let filter = self.filter;
        let mut shown = 0;
        for (i, p) in PROVIDERS.iter().enumerate() {
            let visible: Vec<usize> = (0..p.variants.len())
                .filter(|&j| filter.is_none_or(|k| p.variants[j].kind == k))
                .collect();
            if visible.is_empty() {
                continue;
            }
            shown += 1;
            let is_active = matches!(active, Some((a, _)) if a == i);
            let open = self.expanded == Some(i);
            let mut block = div().flex().flex_col();
            if shown > 1 {
                block = block.border_t_1().border_color(rgb(LINE));
            }
            let row = div()
                .id(("prov", i))
                .flex()
                .items_center()
                .gap_3()
                .px_4()
                .py_3()
                .cursor_pointer()
                .hover(|s| s.bg(rgb(0xF4F3F1)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.expanded = if this.expanded == Some(i) { None } else { Some(i) };
                    cx.notify();
                }))
                .child(
                    div()
                        .size(px(38.))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .bg(if is_active { rgb(ORANGE) } else { rgb(INK) })
                        .text_color(rgb(0xFFFFFF))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(p.name.chars().next().unwrap_or('?').to_string()),
                )
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .child(div().text_size(px(14.)).font_weight(FontWeight::MEDIUM).text_color(rgb(INK)).child(p.name))
                        .child(div().text_size(px(11.)).text_color(rgb(MUTED)).child(p.tagline)),
                )
                .child(
                    div()
                        .flex_none()
                        .size(px(22.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .bg(rgb(LINE))
                        .text_size(px(11.))
                        .text_color(rgb(INK))
                        .child(visible.len().to_string()),
                )
                .child(div().flex_none().w(px(14.)).text_color(rgb(MUTED)).child(if open { "−" } else { "+" }));
            block = block.child(row);

            if open {
                for j in visible.iter().copied() {
                    let v = &p.variants[j];
                    let is_cur = active == Some((i, j));
                    let label = if p.variants.len() > 1 { format!("{} · {}", p.name, v.name) } else { p.name.to_string() };
                    let ipv6 = self.ipv6;
                    let servers = v.servers(ipv6);
                    let ips: SharedString = v.servers(false).iter().map(|s| s.to_string()).collect::<Vec<_>>().join(" · ").into();
                    let mut btn = if is_cur {
                        pill(("var", i * 10 + j), "Actif", PEACH, ORANGE)
                    } else {
                        pill(("var", i * 10 + j), "Appliquer", INK, 0xFFFFFF)
                    };
                    if !is_cur {
                        btn = btn.on_click(cx.listener(move |this, _, _, cx| {
                            this.apply(label.clone(), Some(servers.clone()), cx);
                        }));
                    }
                    block = block.child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .pl(px(66.))
                            .pr_4()
                            .py_2()
                            .border_t_1()
                            .border_color(rgb(LINE))
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .child(div().text_size(px(13.)).text_color(rgb(INK)).child(v.name))
                                            .child(
                                                div()
                                                    .px(px(6.))
                                                    .rounded_full()
                                                    .bg(match v.kind {
                                                        Kind::Open => rgb(LINE),
                                                        Kind::Protection => rgb(PEACH),
                                                        Kind::Family => rgb(INK),
                                                    })
                                                    .text_size(px(9.))
                                                    .text_color(match v.kind {
                                                        Kind::Open => rgb(MUTED),
                                                        Kind::Protection => rgb(ORANGE),
                                                        Kind::Family => rgb(0xFFFFFF),
                                                    })
                                                    .child(v.kind.label()),
                                            ),
                                    )
                                    .child(div().text_size(px(10.)).text_color(rgb(MUTED)).child(v.desc))
                                    .child(div().text_size(px(10.)).text_color(rgb(0xBDBBB8)).child(ips)),
                            )
                            .child(btn)
                            .with_animation(
                                ("open", i * 10 + j),
                                Animation::new(Duration::from_millis(180 + 50 * j as u64)).with_easing(ease_out_quint()),
                                |el, t| el.opacity(t),
                            ),
                    );
                }
            }
            list = list.child(block);
        }

        // ---- Filtres par catégorie
        let mut chips = div().flex_none().flex().gap_2();
        for (n, (label, kind)) in [("Tous", None)]
            .into_iter()
            .chain(Kind::ALL.iter().map(|k| (k.label(), Some(*k))))
            .enumerate()
        {
            let sel = self.filter == kind;
            chips = chips.child(
                div()
                    .id(("chip", n))
                    .px_3()
                    .py(px(5.))
                    .rounded_full()
                    .cursor_pointer()
                    .text_size(px(12.))
                    .bg(if sel { rgb(INK) } else { rgb(CARD) })
                    .text_color(if sel { rgb(0xFFFFFF) } else { rgb(MUTED) })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.filter = kind;
                        this.expanded = None;
                        cx.notify();
                    }))
                    .child(label),
            );
        }

        // ---- Interrupteur IPv6
        let on = self.ipv6;
        let toggle = div()
            .id("ipv6")
            .flex_none()
            .flex()
            .items_center()
            .justify_between()
            .px_4()
            .py_3()
            .rounded(px(22.))
            .bg(rgb(CARD))
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                this.ipv6 = !this.ipv6;
                cx.notify();
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(div().text_size(px(14.)).font_weight(FontWeight::MEDIUM).text_color(rgb(INK)).child("Inclure IPv6"))
                    .child(div().text_size(px(11.)).text_color(rgb(MUTED)).child("Ajoute les serveurs IPv6 du fournisseur")),
            )
            .child(
                div()
                    .w(px(46.))
                    .h(px(28.))
                    .p(px(3.))
                    .rounded_full()
                    .flex()
                    .bg(if on { rgb(ORANGE) } else { rgb(0xD8D6D3) })
                    .when(on, |d| d.justify_end())
                    .child(div().size(px(22.)).rounded_full().bg(rgb(0xFFFFFF))),
            );

        // ---- Bandeau de statut
        let busy = self.busy;
        let status = if self.busy {
            Some((PEACH, ORANGE, "Application en cours…".to_string()))
        } else {
            match &self.status {
                Some(Ok(m)) => Some((PEACH, ORANGE, m.clone())),
                Some(Err(e)) => Some((0xFBE3DF, RED, e.clone())),
                None => None,
            }
        };

        // ---- Bouton « Automatique »
        let auto = div()
            .id("auto")
            .flex()
            .items_center()
            .gap_3()
            .p(px(6.))
            .rounded_full()
            .bg(rgb(INK))
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| this.apply("automatique (DHCP)".into(), None, cx)))
            .child(
                div()
                    .size(px(40.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(rgb(ORANGE))
                    .text_color(rgb(0xFFFFFF))
                    .child("↺"),
            )
            .child(div().text_size(px(14.)).text_color(rgb(0xFFFFFF)).child("Revenir au DNS automatique"));

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(BG))
            .text_color(rgb(INK))
            .child(
                div()
                    .id("scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .p(px(20.))
                    .child(header)
                    .child(hero)
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .child(div().text_size(px(14.)).font_weight(FontWeight::MEDIUM).child("Fournisseurs"))
                            .child(div().text_size(px(12.)).text_color(rgb(MUTED)).child(PROVIDERS.len().to_string())),
                    )
                    .child(chips)
                    .child(list)
                    .child(toggle),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .px(px(20.))
                    .pb(px(20.))
                    .pt_2()
                    .children(status.map(|(bg, fg, msg)| {
                        let base = div().px_3().py_2().rounded(px(14.)).bg(rgb(bg)).text_size(px(12.)).text_color(rgb(fg));
                        if busy {
                            // Pulsation douce pendant l'application.
                            base.child(msg)
                                .with_animation(
                                    "busy",
                                    Animation::new(Duration::from_millis(1100)).repeat().with_easing(pulsating_between(0.45, 1.0)),
                                    |el, t| el.opacity(t),
                                )
                                .into_any_element()
                        } else {
                            // Le résultat apparaît en fondu.
                            base.child(msg.clone())
                                .with_animation(
                                    SharedString::from(format!("status-{msg}")),
                                    Animation::new(Duration::from_millis(300)).with_easing(ease_out_quint()),
                                    |el, t| el.opacity(t).mb(px(6. * (1. - t))),
                                )
                                .into_any_element()
                        }
                    }))
                    .child(auto),
            )
    }
}

fn main() {
    if !platform::ensure_elevated() {
        return;
    }
    application().run(|cx: &mut App| {
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let bounds = Bounds::centered(None, size(px(400.), px(860.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("dnsflip".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |_, cx| cx.new(DnsApp::new),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
