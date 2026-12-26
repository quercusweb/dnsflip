#![cfg_attr(all(not(debug_assertions), windows), windows_subsystem = "windows")]

use dnsflip::i18n::{tr, Lang, Msg};
use dnsflip::platform::{self, Platform};
use dnsflip::providers::{identify, is_automatic, is_local, relevant, Kind, PROVIDERS};
use gpui::{
    div, svg, ease_out_quint, prelude::*, pulsating_between, px, rgb, size, Animation, AnimationExt, App, Bounds, Context, FontWeight, Rgba, SharedString,
    ElementId, ScrollHandle, Stateful, Window, WindowBounds, WindowOptions,
};
use gpui::{linear_color_stop, linear_gradient};
use gpui_platform::application;
use std::time::Duration;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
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

/// Icônes embarquées dans l'exécutable (aucun fichier externe).
struct Assets;

macro_rules! icons {
    ($($n:literal),+ $(,)?) => {
        fn icon_bytes(path: &str) -> Option<&'static [u8]> {
            match path {
                $(concat!("icons/", $n, ".svg") => Some(include_bytes!(concat!("../assets/icons/", $n, ".svg"))),)+
                _ => None,
            }
        }
    };
}
icons!(
    "cloud", "globe", "shield", "shield-check", "umbrella", "sparkle", "leaf", "search", "bolt",
    "sliders", "server", "eye", "wind", "lock", "arrow-down", "chevron-down", "check", "reset"
);

impl gpui::AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<std::borrow::Cow<'static, [u8]>>> {
        Ok(icon_bytes(path).map(std::borrow::Cow::Borrowed))
    }
    fn list(&self, _path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(vec![])
    }
}

fn icon(name: &str, size: f32, color: impl Into<gpui::Hsla>) -> gpui::Svg {
    svg().path(format!("icons/{name}.svg")).size(px(size)).flex_none().text_color(color)
}

struct DnsApp {
    platform: Platform,
    ipv6: bool,
    busy: bool,
    current: Vec<IpAddr>,
    expanded: Option<usize>,
    filter: Option<Kind>,
    /// Dernier DNS appliqué par l'app (affiché même si la détection système est ambiguë).
    selected: Option<(usize, usize)>,
    ipv6_touched: bool,
    scroll: ScrollHandle,
    lang: Lang,
    lang_open: bool,
    status: Option<Result<String, String>>,
    /// Latence mesurée par (fournisseur, variante) : `None` = pas de réponse ; absent = en cours.
    pings: HashMap<(usize, usize), Option<u32>>,
    /// Dernière version publiée sur GitHub, si plus récente que celle-ci.
    update: Option<String>,
    /// Icône de la zone de notification (Windows) ; doit rester vivante.
    #[cfg(windows)]
    _tray: Option<tray_icon::TrayIcon>,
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
            selected: None,
            ipv6_touched: false,
            scroll: ScrollHandle::new(),
            lang: Lang::detect(),
            lang_open: false,
            status: None,
            pings: HashMap::new(),
            update: None,
            #[cfg(windows)]
            _tray: dnsflip::tray::create(Lang::detect()),
        };
        app.refresh(cx);
        app.measure_pings(cx);
        #[cfg(windows)]
        app.watch_tray(cx);
        let task = cx.background_spawn(async { dnsflip::update::check(env!("CARGO_PKG_VERSION")) });
        cx.spawn(async move |this, cx| {
            if let Some(tag) = task.await {
                this.update(cx, |this, cx| {
                    this.update = Some(tag);
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
        app
    }

    /// Mesure la latence de chaque variante en parallèle ; chaque résultat s'affiche dès qu'il arrive.
    fn measure_pings(&mut self, cx: &mut Context<Self>) {
        self.pings.clear();
        for (i, p) in PROVIDERS.iter().enumerate() {
            for (j, v) in p.variants.iter().enumerate() {
                let Some(ip) = v.v4.first().and_then(|s| s.parse::<IpAddr>().ok()) else { continue };
                let task = cx.background_spawn(async move { dnsflip::ping::measure(ip) });
                cx.spawn(async move |this, cx| {
                    let ms = task.await;
                    this.update(cx, |this, cx| {
                        this.pings.insert((i, j), ms);
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
            }
        }
    }

    /// Écoute le menu de l'icône de notification (sondage léger toutes les 200 ms).
    #[cfg(windows)]
    fn watch_tray(&mut self, cx: &mut Context<Self>) {
        use dnsflip::tray::{poll, Action};
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_millis(200)).await;
            let actions = poll();
            if actions.is_empty() {
                continue;
            }
            let alive = this
                .update(cx, |this, cx| {
                    for a in actions {
                        match a {
                            Action::Automatic => this.apply("automatique (DHCP)".into(), None, None, cx),
                            Action::Variant(i, j) => {
                                let (p, v) = (&PROVIDERS[i], &PROVIDERS[i].variants[j]);
                                let label = if p.variants.len() > 1 { format!("{} · {}", p.name, v.name.get(this.lang)) } else { p.name.to_string() };
                                this.apply(label, Some(v.servers(this.ipv6)), Some((i, j)), cx);
                            }
                        }
                    }
                })
                .is_ok();
            if !alive {
                break;
            }
        })
        .detach();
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
    fn apply(&mut self, label: String, servers: Option<Vec<IpAddr>>, sel: Option<(usize, usize)>, cx: &mut Context<Self>) {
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
                if res.is_ok() {
                    this.selected = sel;
                }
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
        .flex_none()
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

fn ease(t: f32) -> f32 {
    1. - (1. - t).powi(3)
}

/// Entrée en fondu + glissement vers le haut, avec un délai (ms) pour l'effet d'escalier.
/// Interface en miroir pour les langues droite-à-gauche (positionné à chaque rendu).
static RTL: AtomicBool = AtomicBool::new(false);

trait Dir: Styled + Sized {
    /// Lignes inversées en RTL (une colonne déclarée ensuite garde la priorité).
    fn dir(self) -> Self {
        if RTL.load(Ordering::Relaxed) { self.flex_row_reverse() } else { self }
    }
    /// Marge « de départ » : à gauche en LTR, à droite en RTL.
    fn shift(self, v: gpui::Pixels) -> Self {
        if RTL.load(Ordering::Relaxed) { self.mr(v) } else { self.ml(v) }
    }
    /// Retrait des variantes (sous l'icône du fournisseur).
    fn when_rtl_pad(self) -> Self {
        if RTL.load(Ordering::Relaxed) { self.pr(px(66.)).pl_4() } else { self.pl(px(66.)).pr_4() }
    }
    fn map_text_align(self) -> Self {
        if RTL.load(Ordering::Relaxed) { self.text_right() } else { self }
    }
    /// Ancrage au bord « de fin » : à droite en LTR, à gauche en RTL.
    fn edge(self, v: gpui::Pixels) -> Self {
        if RTL.load(Ordering::Relaxed) { self.left(v) } else { self.right(v) }
    }
}
impl<T: Styled + Sized> Dir for T {}

/// Pastille de latence : « … » en cours, « — » sans réponse, vert pour le plus rapide.
fn ping_badge(state: Option<Option<u32>>, best: bool) -> gpui::Div {
    let (text, fg, bg) = match state {
        None => ("…".to_string(), MUTED, LINE),
        Some(None) => ("—".to_string(), MUTED, LINE),
        Some(Some(ms)) => (format!("{ms} ms"), if best { 0xFFFFFF } else { INK }, if best { GREEN } else { LINE }),
    };
    div()
        .flex_none()
        .px(px(7.))
        .py(px(2.))
        .rounded_full()
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .text_size(px(10.))
        .font_weight(FontWeight::MEDIUM)
        .child(text)
}

fn rise<E: Styled + IntoElement + 'static>(el: E, key: impl Into<ElementId>, delay: u64) -> impl IntoElement {
    let dur = 420u64;
    let total = delay + dur;
    el.with_animation(
        key,
        Animation::new(Duration::from_millis(total)),
        move |el, t| {
            let local = ((t * total as f32 - delay as f32) / dur as f32).clamp(0., 1.);
            let e = ease(local);
            el.opacity(e).mt(px(14. * (1. - e)))
        },
    )
}

fn mix(a: u32, b: u32, t: f32) -> Rgba {
    let (a, b) = (rgb(a), rgb(b));
    Rgba { r: a.r + (b.r - a.r) * t, g: a.g + (b.g - a.g) * t, b: a.b + (b.b - a.b) * t, a: 1. }
}

fn dots(color: impl Fn(usize) -> Rgba) -> gpui::Div {
    div().flex().dir().gap(px(5.)).children((0..30).map(move |n| div().size(px(5.)).rounded_full().bg(color(n))))
}

impl Render for DnsApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let active = identify(&self.current).or(self.selected);
        let lang = self.lang;
        RTL.store(lang.is_rtl(), Ordering::Relaxed);
        let best_ms = self.pings.values().flatten().copied().min();

        // ---- Titre + sélecteur de langue
        let title = div()
            .flex()
            .text_size(px(30.))
            .font_weight(FontWeight::SEMIBOLD)
            .child(div().text_color(rgb(INK)).child("DNS"))
            .child(div().text_color(rgb(ORANGE)).child("flip"));
        let lang_btn = div()
            .id("lang")
            .flex().dir()
            .items_center()
            .gap(px(6.))
            .px_3()
            .py(px(7.))
            .rounded_full()
            .bg(rgb(CARD))
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                this.lang_open = !this.lang_open;
                cx.notify();
            }))
            .child(icon("globe", 15., rgb(MUTED)))
            .child(div().text_size(px(12.)).font_weight(FontWeight::MEDIUM).text_color(rgb(INK)).child(lang.code()))
            .child(icon("chevron-down", 12., rgb(MUTED)));
        let update_banner = self.update.clone().map(|tag| {
            rise(
                div()
                    .id("update")
                    .flex_none()
                    .flex().dir()
                    .items_center()
                    .justify_center()
                    .gap(px(8.))
                    .w_full()
                    .py(px(7.))
                    .rounded_full()
                    .bg(rgb(PEACH))
                    .text_color(rgb(ORANGE))
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .cursor_pointer()
                    .on_click(|_, _, _| dnsflip::update::open_releases())
                    .child(icon("arrow-down", 13., rgb(ORANGE)))
                    .child(format!("{} · {tag}", tr(lang, Msg::UpdateAvail))),
                "update-in",
                0,
            )
        });
        let header = rise(
            div().flex_none().flex().dir().items_center().justify_between().child(title).child(lang_btn),
            "header-in",
            0,
        );

        // ---- Carte noire : DNS actuel
        let (name, variant) = match active {
            Some((i, j)) => {
                let p = &PROVIDERS[i];
                let v = (p.variants.len() > 1).then(|| p.variants[j].name.get(lang));
                (p.name.to_string(), v)
            }
            None if is_automatic(&self.current) => (tr(lang, Msg::Automatic).to_string(), None),
            None => (tr(lang, Msg::Custom).to_string(), None),
        };
        let ips = match active {
            Some((i, j)) => PROVIDERS[i].variants[j].servers(false).iter().map(|x| x.to_string()).collect::<Vec<_>>().join("  ·  "),
            None => {
                let mut r = relevant(&self.current);
                if r.is_empty() {
                    r = self.current.iter().copied().filter(|ip| !is_local(ip) || ip.is_ipv4()).collect();
                }
                if r.is_empty() {
                    tr(lang, Msg::FromNetwork).to_string()
                } else {
                    r.iter().map(|i| i.to_string()).collect::<Vec<_>>().join("  ·  ")
                }
            }
        };
        let name_chars = name.chars().count() + variant.map_or(0, |v| v.chars().count());
        let name_size = match name_chars {
            0..=14 => 32.,
            15..=19 => 26.,
            _ => 21.,
        };
        let hero_key = format!("hero-{name}-{}", variant.unwrap_or(""));
        let lit = if active.is_some() { 9 } else { 0 };
        let dots_row: gpui::AnyElement = if self.busy {
            // Balayage pendant l'application.
            dots(|_| rgb(0x3A3A3A))
                .with_animation(
                    "scan",
                    Animation::new(Duration::from_millis(1100)).repeat(),
                    |_, t| {
                        let pos = t * 34.;
                        dots(move |n| {
                            let d = (n as f32 - pos).abs();
                            mix(0x3A3A3A, ORANGE, (1. - d / 4.).clamp(0., 1.))
                        })
                    },
                )
                .into_any_element()
        } else if lit > 0 {
            // Les points s'allument un à un quand un DNS est appliqué.
            dots(|_| rgb(0x3A3A3A))
                .with_animation(
                    SharedString::from(format!("fill-{hero_key}")),
                    Animation::new(Duration::from_millis(900)),
                    move |_, t| {
                        let n = (ease(t) * lit as f32).ceil() as usize;
                        dots(move |i| if i < n { rgb(ORANGE) } else { rgb(0x3A3A3A) })
                    },
                )
                .into_any_element()
        } else {
            dots(|_| rgb(0x3A3A3A)).into_any_element()
        };

        // LED verte avec halo et onde qui se propage quand un DNS connu est actif.
        let led = if active.is_some() {
            div()
                .flex_none()
                .relative()
                .size(px(30.))
                .flex().dir()
                .items_center()
                .justify_center()
                .child(
                    // Éclat unique quand un nouveau DNS est appliqué.
                    div()
                        .absolute()
                        .size(px(12.))
                        .top(px(9.))
                        .left(px(9.))
                        .rounded_full()
                        .border_2()
                        .border_color(rgb(GREEN))
                        .with_animation(
                            SharedString::from(format!("burst-{hero_key}")),
                            Animation::new(Duration::from_millis(900)),
                            |el, t| {
                                let e = ease(t);
                                let size = 12. + 52. * e;
                                let off = (30. - size) / 2.;
                                el.size(px(size)).top(px(off)).left(px(off)).opacity((1. - e) * 0.9)
                            },
                        ),
                )
                .child(
                    div()
                        .absolute()
                        .size(px(12.))
                        .top(px(9.))
                        .left(px(9.))
                        .rounded_full()
                        .border_2()
                        .border_color(rgb(GREEN))
                        .with_animation(
                            "led-ping",
                            Animation::new(Duration::from_millis(2200)).repeat(),
                            |el, t| {
                                let e = ease(t);
                                let size = 12. + 18. * e;
                                let off = (30. - size) / 2.;
                                el.size(px(size)).top(px(off)).left(px(off)).opacity((1. - e) * 0.7)
                            },
                        ),
                )
                .child(
                    div()
                        .size(px(18.))
                        .flex().dir()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .bg(dim(GREEN, 0.2))
                        .child(div().size(px(8.)).rounded_full().bg(rgb(GREEN)))
                        .with_animation(
                            "led-glow",
                            Animation::new(Duration::from_millis(1800))
                                .repeat()
                                .with_easing(pulsating_between(0.5, 1.0)),
                            |el, t| el.opacity(t),
                        ),
                )
                .into_any_element()
        } else {
            div()
                .flex_none()
                .size(px(30.))
                .flex().dir()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .size(px(18.))
                        .flex().dir()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .bg(dim(0xFFFFFF, 0.06))
                        .child(div().size(px(8.)).rounded_full().bg(rgb(0x3A3A3A))),
                )
                .into_any_element()
        };
        let pill_text = if active.is_some() {
            tr(lang, Msg::Active)
        } else if is_automatic(&self.current) {
            "DHCP"
        } else {
            tr(lang, Msg::Manual)
        };
        // ---- Interrupteur IPv6 (dans la carte noire, la pastille glisse)
        let on = self.ipv6;
        let knob = div().size(px(18.)).rounded_full().bg(rgb(0xFFFFFF));
        let knob: gpui::AnyElement = if self.ipv6_touched {
            knob.with_animation(
                ("knob", on as usize),
                Animation::new(Duration::from_millis(240)),
                move |el, t| {
                    let e = ease(t);
                    el.shift(px(if on { 16. * e } else { 16. * (1. - e) }))
                },
            )
            .into_any_element()
        } else {
            knob.shift(px(if on { 16. } else { 0. })).into_any_element()
        };
        let ipv6_row = div()
            .id("ipv6")
            .flex().dir()
            .items_center()
            .justify_between()
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                this.ipv6 = !this.ipv6;
                this.ipv6_touched = true;
                cx.notify();
            }))
            .child(div().text_size(px(12.)).text_color(rgb(0xBDBBB8)).child(tr(lang, Msg::IncludeIpv6)))
            .child(
                div()
                    .w(px(40.))
                    .h(px(24.))
                    .p(px(3.))
                    .rounded_full()
                    .flex().dir()
                    .bg(if on { rgb(ORANGE) } else { rgb(0x3A3A3A) })
                    .child(knob),
            );
        let hero_card = div()
            .flex_none()
            .w_full()
            .overflow_hidden()
            .flex().dir()
            .flex_col()
            .gap_3()
            .p(px(18.))
            .rounded(px(26.))
            .bg(rgb(INK))
            .child(
                div()
                    .flex().dir()
                    .justify_between()
                    .items_center()
                    .child(div().text_size(px(12.)).text_color(rgb(0x8A8885)).child(tr(lang, Msg::CurrentDns)))
                    .child(
                        div()
                            .px_2()
                            .py(px(3.))
                            .rounded_full()
                            .bg(if active.is_some() { dim(ORANGE, 0.2) } else { dim(0xFFFFFF, 0.12) })
                            .text_size(px(11.))
                            .text_color(if active.is_some() { rgb(ORANGE) } else { rgb(0xBDBBB8) })
                            .child(pill_text),
                    ),
            )
            .child(
                div()
                    .flex().dir()
                    .items_center()
                    .gap_2()
                    .child(led)
                    .child(
                        div()
                            .flex().dir()
                            .items_end()
                            .gap_2()
                            .child(div().text_size(px(name_size)).font_weight(FontWeight::MEDIUM).text_color(rgb(0xFFFFFF)).child(name))
                            .children(variant.map(|v| div().pb(px(5.)).text_size(px(17.)).text_color(rgb(0x6F6D6A)).child(v)))
                            // Le nom apparaît en fondu quand le DNS change.
                            .with_animation(
                                SharedString::from(hero_key.clone()),
                                Animation::new(Duration::from_millis(500)),
                                |el, t| {
                                    let e = ease(t);
                                    el.opacity(e).shift(px(36. * (1. - e)))
                                },
                            ),
                    ),
            )
            .child(dots_row)
            .child(div().text_size(px(11.)).text_color(rgb(0x8A8885)).child(ips))
            .child(div().h(px(1.)).bg(dim(0xFFFFFF, 0.08)))
            .child(ipv6_row)
            // Flash vert discret quand un nouveau DNS est appliqué.
            .with_animation(
                SharedString::from(format!("flash-{hero_key}")),
                Animation::new(Duration::from_millis(1200)),
                move |el, t| {
                    let from = if lit > 0 { 0x1D4D35 } else { 0x2E2E2E };
                    el.bg(mix(from, INK, ease(t)))
                },
            );
        let hero = rise(div().flex_none().w_full().child(hero_card), "hero-in", 70);

        // ---- Liste des fournisseurs (accordéon des variantes)
        let mut list = div().flex_none().w_full().flex().dir().flex_col().rounded(px(22.)).overflow_hidden();
        let filter = self.filter;
        let mut shown = 0;
        let total_shown = PROVIDERS
            .iter()
            .filter(|p| p.variants.iter().any(|v| filter.is_none_or(|k| v.kind == k)))
            .count();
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
            let mut block = div().flex().dir().flex_col().w_full().bg(rgb(CARD));
            if shown == 1 {
                block = block.rounded_tl(px(22.)).rounded_tr(px(22.));
            }
            if shown == total_shown {
                block = block.rounded_bl(px(22.)).rounded_br(px(22.));
            }
            if shown > 1 {
                block = block.border_t_1().border_color(rgb(LINE));
            }
            let row = div()
                .id(("prov", i))
                .flex().dir()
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
                .child({
                    let circle = div()
                        .size(px(38.))
                        .flex_none()
                        .flex().dir()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .bg(if is_active { rgb(ORANGE) } else { rgb(INK) })
                        .text_color(rgb(0xFFFFFF))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(icon(p.icon, 20., rgb(0xFFFFFF)));
                    if is_active {
                        // Le fournisseur actif passe du noir à l'orange.
                        circle
                            .with_animation(
                                SharedString::from(format!("act-{hero_key}-{i}")),
                                Animation::new(Duration::from_millis(600)),
                                |el, t| el.bg(mix(INK, ORANGE, ease(t))),
                            )
                            .into_any_element()
                    } else {
                        circle.into_any_element()
                    }
                })
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex().dir()
                        .flex_col()
                        .child(div().text_size(px(14.)).font_weight(FontWeight::MEDIUM).text_color(rgb(INK)).child(p.name))
                        .child(div().text_size(px(11.)).text_color(rgb(MUTED)).child(p.tagline.get(lang))),
                )
                .child({
                    let done: Vec<Option<u32>> = (0..p.variants.len()).filter_map(|j| self.pings.get(&(i, j)).copied()).collect();
                    let min = done.iter().flatten().copied().min();
                    let st = if min.is_some() { Some(min) } else if done.len() == p.variants.len() { Some(None) } else { None };
                    ping_badge(st, min.is_some() && min == best_ms)
                })
                .child(
                    div()
                        .flex_none()
                        .size(px(22.))
                        .flex().dir()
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
                    let label = if p.variants.len() > 1 { format!("{} · {}", p.name, v.name.get(lang)) } else { p.name.to_string() };
                    let ipv6 = self.ipv6;
                    let servers = v.servers(ipv6);
                    let ips: SharedString = v.servers(false).iter().map(|s| s.to_string()).collect::<Vec<_>>().join(" · ").into();
                    let mut btn = if is_cur {
                        pill(("var", i * 10 + j), tr(lang, Msg::Active), PEACH, ORANGE)
                    } else {
                        pill(("var", i * 10 + j), tr(lang, Msg::Apply), INK, 0xFFFFFF)
                    };
                    if !is_cur {
                        btn = btn.on_click(cx.listener(move |this, _, _, cx| {
                            this.apply(label.clone(), Some(servers.clone()), Some((i, j)), cx);
                        }));
                    }
                    block = block.child(
                        div()
                            .flex().dir()
                            .items_center()
                            .gap_3()
                            .when_rtl_pad()
                            .py_2()
                            .border_t_1()
                            .border_color(rgb(LINE))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex().dir()
                                    .flex_col()
                                    .child(
                                        div()
                                            .flex().dir()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_2()
                                            .child(div().text_size(px(13.)).text_color(rgb(INK)).child(v.name.get(lang)))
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
                                                    .child(v.kind.label(lang)),
                                            ),
                                    )
                                    .child(div().text_size(px(10.)).text_color(rgb(MUTED)).child(v.desc.get(lang)))
                                    .child(div().text_size(px(10.)).text_color(rgb(0xBDBBB8)).child(ips)),
                            )
                            .child({
                                let st = self.pings.get(&(i, j)).copied();
                                ping_badge(st, st.flatten().is_some() && st.flatten() == best_ms)
                            })
                            .child(btn)
                            .with_animation(
                                ("open", i * 10 + j),
                                Animation::new(Duration::from_millis(260 + 70 * j as u64)),
                                |el, t| {
                                    let e = ease(t);
                                    el.opacity(e).mt(px(10. * (1. - e)))
                                },
                            ),
                    );
                }
            }
            list = list.child(rise(block, ("row-in", i), 220 + 45 * shown as u64));
        }

        // ---- Filtres par catégorie
        let mut chips = div().flex_none().flex().dir().flex_wrap().gap_2();
        for (n, (label, kind)) in [(tr(lang, Msg::All), None)]
            .into_iter()
            .chain(Kind::ALL.iter().map(|k| (k.label(lang), Some(*k))))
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

        // ---- Message d'erreur (les succès sont déjà visibles dans la carte noire)
        let error = match (&self.status, self.busy) {
            (Some(Err(e)), false) => Some(e.clone()),
            _ => None,
        };

        // ---- Bouton « Automatique »
        let auto = div()
            .id("auto")
            .flex().dir()
            .items_center()
            .gap_3()
            .p(px(6.))
            .rounded_full()
            .bg(rgb(INK))
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| this.apply("automatique (DHCP)".into(), None, None, cx)))
            .child(
                div()
                    .size(px(40.))
                    .flex().dir()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(rgb(ORANGE))
                    .text_color(rgb(0xFFFFFF))
                    .child(icon("reset", 20., rgb(0xFFFFFF))),
            )
            .child(div().text_size(px(14.)).text_color(rgb(0xFFFFFF)).child(tr(lang, Msg::Revert)));

        let max = self.scroll.max_offset();
        let off = self.scroll.offset();
        let more = max.y > px(1.) && -off.y < max.y - px(6.);

        let menu = self.lang_open.then(|| {
            let mut panel = div()
                .id("lang-panel")
                .absolute()
                .top(px(64.))
                .edge(px(20.))
                .w(px(190.))
                .max_h(px(720.))
                .overflow_y_scroll()
                .p(px(6.))
                .flex().dir()
                .flex_col()
                .rounded(px(18.))
                .bg(rgb(0xFFFFFF))
                .shadow_lg();
            for l in Lang::ALL {
                let sel = l == lang;
                panel = panel.child(
                    div()
                        .id(("lang-opt", l.idx()))
                        .flex().dir()
                        .items_center()
                        .justify_between()
                        .px_3()
                        .py(px(7.))
                        .rounded(px(12.))
                        .cursor_pointer()
                        .hover(|s| s.bg(rgb(LINE)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.lang = l;
                            this.lang_open = false;
                            cx.notify();
                        }))
                        .child(
                            div()
                                .text_size(px(13.))
                                .font_weight(if sel { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
                                .text_color(rgb(INK))
                                .child(l.native()),
                        )
                        .children(sel.then(|| icon("check", 14., rgb(ORANGE)))),
                );
            }
            div()
                .absolute()
                .size_full()
                .child(
                    div()
                        .id("lang-backdrop")
                        .absolute()
                        .size_full()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.lang_open = false;
                            cx.notify();
                        })),
                )
                .child(panel.with_animation(
                    "lang-menu",
                    Animation::new(Duration::from_millis(180)),
                    |el, t| {
                        let e = ease(t);
                        el.opacity(e).mt(px(-8. * (1. - e)))
                    },
                ))
        });

        div()
            .relative()
            .size_full()
            .flex().dir()
            .flex_col()
            .bg(rgb(BG))
            .text_color(rgb(INK))
            .map_text_align()
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .flex().dir()
                    .flex_col()
                    .child(
                        div()
                            .id("scroll")
                            .track_scroll(&self.scroll)
                            .on_scroll(cx.listener(|_, _, _, cx| cx.notify()))
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .flex().dir()
                            .flex_col()
                            .gap_4()
                            .p(px(20.))
                            .child(header)
                            .children(update_banner)
                            .child(hero)
                            .child(rise(
                                div()
                                    .flex().dir()
                                    .justify_between()
                                    .child(div().text_size(px(14.)).font_weight(FontWeight::MEDIUM).child(tr(lang, Msg::Providers)))
                                    .child(div().text_size(px(12.)).text_color(rgb(MUTED)).child(PROVIDERS.len().to_string())),
                                "title-in",
                                140,
                            ))
                            .child(rise(chips, "chips-in", 180))
                            .child(list),
                    )
                    .children(more.then(|| {
                        // Fondu + flèche : il reste du contenu sous la zone visible.
                        div()
                            .absolute()
                            .bottom_0()
                            .left_0()
                            .right_0()
                            .h(px(70.))
                            .flex().dir()
                            .items_end()
                            .justify_center()
                            .bg(linear_gradient(
                                180.,
                                linear_color_stop(dim(BG, 0.), 0.),
                                linear_color_stop(rgb(BG), 1.),
                            ))
                            .child(
                                div()
                                    .size(px(24.))
                                    .flex().dir()
                                    .items_center()
                                    .justify_center()
                                    .rounded_full()
                                    .bg(dim(0xFFFFFF, 0.85))
                                    .text_size(px(13.))
                                    .text_color(rgb(MUTED))
                                    .child(icon("arrow-down", 13., rgb(MUTED)))
                                    .with_animation(
                                        "scroll-hint",
                                        Animation::new(Duration::from_millis(1400)).repeat(),
                                        |el, t| el.mb(px(6. * (1. - (2. * t - 1.).abs()))),
                                    ),
                            )
                    })),
            )
            .child(
                div()
                    .flex().dir()
                    .flex_col()
                    .gap_3()
                    .px(px(20.))
                    .pb(px(20.))
                    .pt_2()
                    .children(error.map(|msg| {
                        div()
                            .px_3()
                            .py_2()
                            .rounded(px(14.))
                            .bg(rgb(0xFBE3DF))
                            .text_size(px(12.))
                            .text_color(rgb(RED))
                            .child(msg.clone())
                            .with_animation(
                                SharedString::from(format!("error-{msg}")),
                                Animation::new(Duration::from_millis(300)).with_easing(ease_out_quint()),
                                |el, t| el.opacity(t).mb(px(6. * (1. - t))),
                            )
                    }))
                    .child(auto),
            )
            .children(menu)
    }
}

fn main() {
    if !platform::ensure_elevated() {
        return;
    }
    application().with_assets(Assets).run(|cx: &mut App| {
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
