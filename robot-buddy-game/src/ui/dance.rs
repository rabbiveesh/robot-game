//! The wedding dance, as a Bevy UI panel: Boombox's call, the dance hall (an
//! [`ArtId::DanceFloor`] art slot: the couple and the guests at the back,
//! the numbered dance floor, the hero and their partner on it), the caption,
//! and the step buttons. The rules live in `robot_buddy_domain::logic::dance`.
//!
//! A floor of up to twenty tiles is drawn as tiles, every one numbered; a
//! bigger floor (the 0–100 one, the jumps) is drawn as a long number line
//! with the numbers the round shows.

use bevy::ecs::spawn::SpawnWith;
use bevy::prelude::{default, AlignItems, AlignSelf, Bundle, ChildSpawner, Children, JustifyContent, Node, SpawnRelated, UiRect};
use bevy::text::Justify;
use bevy::ui::{percent, px, BackgroundGradient, BorderColor, ColorStop, LinearGradient};

use crate::prelude::*;
use crate::sprites::Dir;
use robot_buddy_domain::logic::dance::{DancePhase, DanceRound, DanceSession, DanceStage, Landing, Partner};

use super::kit::{self, backdrop, button, col, fitted, Art, Panel};
use super::views::UiViews;
use super::{ArtId, UiAction};
use crate::input::FrameInput;

/// What the panel's nodes are built from. Changes only when a button, a
/// count or a line changes, so the panel isn't rebuilt every frame.
#[derive(Clone, PartialEq, Debug)]
pub struct DancePanelView {
    /// Boombox's call: "Dance to Sparky!"
    pub call: String,
    /// The line under the floor, for a grown-up reading along. The kid hears it.
    pub caption: String,
    /// The steps picked.
    pub steps: u16,
    /// "steps" or "jumps".
    pub jumps: bool,
    /// The step buttons (1, and 10 on the big floor).
    pub sizes: Vec<u16>,
    /// Mid-dance: the step buttons rest.
    pub dancing: bool,
}

/// What the dance shows this frame: the panel's view, plus the session the
/// hall animates from.
#[derive(Clone, Debug)]
pub struct DanceView {
    pub panel: DancePanelView,
    pub session: DanceSession,
    /// The hero is drawn as a girl (else a boy).
    pub girl: bool,
}

/// The panel only rebuilds when its nodes would change; the hall is art,
/// redrawn every frame from `session` regardless.
impl PartialEq for DanceView {
    fn eq(&self, other: &Self) -> bool {
        self.panel == other.panel
    }
}

impl DanceView {
    pub fn new(session: &DanceSession, caption: &str, girl: bool) -> DanceView {
        DanceView {
            panel: DancePanelView {
                call: call_line(&session.round),
                caption: caption.to_string(),
                steps: session.steps,
                jumps: session.round.stage == DanceStage::Jumps,
                sizes: session.round.step_sizes().to_vec(),
                dancing: session.phase != DancePhase::Choosing,
            },
            session: session.clone(),
            girl,
        }
    }
}

/// Boombox's call: who to dance to.
pub fn call_line(round: &DanceRound) -> String {
    match round.stage {
        DanceStage::Jumps => format!("Jumps of {}! Dance to {}!", round.jump, round.partner.name()),
        _ => format!("Dance to {}!", round.partner.name()),
    }
}

/// "1 step", "6 steps", "3 jumps".
pub fn steps_label(n: u16, jumps: bool) -> String {
    let word = if jumps { "jump" } else { "step" };
    if n == 1 { format!("1 {word}") } else { format!("{n} {word}s") }
}

/// The dance's buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DanceId {
    /// `n` more steps.
    More(u16),
    /// `n` fewer.
    Fewer(u16),
    /// Dance them!
    Go,
    Leave,
}

const WALL_TOP: Color = Color::new(0.20, 0.12, 0.32, 1.0);
const WALL_BOTTOM: Color = Color::new(0.42, 0.22, 0.45, 1.0);
const GOLD: Color = Color::new(1.0, 0.80, 0.35, 1.0);
const CREAM: Color = Color::new(1.0, 0.96, 0.88, 1.0);
const INK: Color = Color::new(0.13, 0.13, 0.16, 1.0);
const EDGE: Color = Color::new(1.0, 1.0, 1.0, 0.35);
const PINK: Color = Color::new(0.90, 0.30, 0.55, 1.0);

pub struct DancePanel;

impl Panel for DancePanel {
    type View = DanceView;
    const Z: i32 = 40;
    fn view(views: &UiViews) -> Option<&DanceView> {
        views.dance.as_ref()
    }
    fn bundle(v: &DanceView) -> impl Bundle {
        let v = v.panel.clone();
        (backdrop(0.55, 16.0), Children::spawn(SpawnWith(move |p: &mut ChildSpawner| spawn_panel(p, &v))))
    }
}

fn spawn_panel(p: &mut ChildSpawner, v: &DancePanelView) {
    let panel = Node {
        width: percent(100),
        max_width: px(820),
        height: percent(100),
        max_height: px(680),
        padding: UiRect::new(px(14), px(14), px(10), px(12)),
        row_gap: px(6),
        border: UiRect::all(px(4)),
        ..col()
    };
    let wall = LinearGradient::to_bottom(vec![ColorStop::auto(kit::color(WALL_TOP)), ColorStop::auto(kit::color(WALL_BOTTOM))]);
    p.spawn((panel, BackgroundGradient::from(wall), BorderColor::all(kit::color(GOLD)))).with_children(|p| {
        let top = Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, flex_shrink: 0.0, column_gap: px(8), ..default() };
        p.spawn(top).with_children(|p| {
            p.spawn(Node { flex_grow: 1.0, flex_shrink: 1.0, min_width: px(0), ..col() })
                .with_child(fitted(v.call.clone(), 28.0, 14.0, true, GOLD, Justify::Left));
            let leave = Node { width: px(100), height: px(40), flex_shrink: 0.0, ..kit::centered() };
            p.spawn(button(UiAction::Dance(DanceId::Leave), leave, Color::new(0.329, 0.431, 0.478, 1.0), EDGE))
                .with_child(fitted("Bye!", 22.0, 14.0, false, WHITE, Justify::Center));
        });
        // The hall takes whatever height is left.
        p.spawn((Art(ArtId::DanceFloor), Node { flex_grow: 1.0, min_height: px(0), width: percent(100), ..default() }));
        p.spawn(Node { flex_shrink: 0.0, ..col() }).with_child(fitted(v.caption.clone(), 22.0, 12.0, true, CREAM, Justify::Center));
        let row = Node {
            column_gap: px(8),
            row_gap: px(6),
            flex_wrap: bevy::ui::FlexWrap::Wrap,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            flex_shrink: 0.0,
            min_height: px(56),
            ..default()
        };
        p.spawn(row).with_children(|p| {
            let rest = |c: Color| if v.dancing { Color::new(c.r, c.g, c.b, 0.45) } else { c };
            for &n in v.sizes.iter().rev() {
                step(p, DanceId::Fewer(n), format!("-{n}"), rest(PINK));
            }
            let count = Node { width: px(124), height: px(56), flex_shrink: 1.0, min_width: px(74), ..kit::centered() };
            p.spawn(kit::boxed(count, CREAM, 2.0, GOLD))
                .with_child(fitted(steps_label(v.steps, v.jumps), 24.0, 13.0, false, INK, Justify::Center));
            for &n in &v.sizes {
                step(p, DanceId::More(n), format!("+{n}"), rest(PINK));
            }
            let go = Node { width: px(140), height: px(56), flex_shrink: 1.0, min_width: px(84), ..kit::centered() };
            p.spawn(button(UiAction::Dance(DanceId::Go), go, rest(Color::from_rgba(46, 160, 90, 255)), EDGE))
                .with_child(fitted("Dance!", 26.0, 13.0, false, WHITE, Justify::Center));
        });
    });
}

fn step(p: &mut ChildSpawner, id: DanceId, label: String, fill: Color) {
    let node = Node { width: px(62), height: px(56), min_width: px(44), flex_shrink: 1.0, align_self: AlignSelf::Center, ..kit::centered() };
    p.spawn(button(UiAction::Dance(id), node, fill, EDGE))
        .with_child(fitted(label, 26.0, 14.0, false, WHITE, Justify::Center));
}

/// What the kid asked for this frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DanceInput {
    Add(i32),
    Go,
    Leave,
}

pub fn handle_click(input: &FrameInput) -> Option<DanceInput> {
    let Some(UiAction::Dance(id)) = input.ui_press else { return None };
    Some(match id {
        DanceId::More(n) => DanceInput::Add(n as i32),
        DanceId::Fewer(n) => DanceInput::Add(-(n as i32)),
        DanceId::Go => DanceInput::Go,
        DanceId::Leave => DanceInput::Leave,
    })
}

/// Arrows pick steps (Shift: ten, on the big floor); Space or Enter dances;
/// Escape leaves.
pub fn handle_key(input: &FrameInput, session: &DanceSession) -> Option<DanceInput> {
    if input.pressed(KeyCode::Escape) {
        return Some(DanceInput::Leave);
    }
    if input.pressed(KeyCode::Space) || input.pressed(KeyCode::Enter) {
        return Some(DanceInput::Go);
    }
    let big = *session.round.step_sizes().last().unwrap_or(&1) as i32;
    let n = if input.down(KeyCode::LeftShift) || input.down(KeyCode::RightShift) { big } else { 1 };
    if input.pressed(KeyCode::Up) || input.pressed(KeyCode::Right) {
        return Some(DanceInput::Add(n));
    }
    if input.pressed(KeyCode::Down) || input.pressed(KeyCode::Left) {
        return Some(DanceInput::Add(-n));
    }
    None
}

// ─── The hall (art slot) ────────────────────────────────

/// Where the floor goes, in the slot's own coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FloorLayout {
    /// x of tile 0's centre, and the pixels from one tile's centre to the next.
    pub x0: f32,
    pub step: f32,
    /// The floor's top and bottom.
    pub top: f32,
    pub bottom: f32,
    /// Drawn as tiles (a small floor) or as a number line (a big one).
    pub tiles: bool,
    /// How big the dancers are drawn (1 = a world tile).
    pub scale: f32,
    /// The back row (the couple's arch and the guests): the top of their
    /// sprites, and how big they're drawn. They stand just above the
    /// dancers' heads, so nobody overlaps.
    pub back_top: f32,
    pub back_scale: f32,
}

impl FloorLayout {
    pub fn x(&self, tile: f32) -> f32 {
        self.x0 + tile * self.step
    }
}

pub fn floor_layout(round: &DanceRound, w: f32, h: f32) -> FloorLayout {
    let n = round.floor as f32 + 1.0;
    let margin = 18.0;
    let step = ((w - margin * 2.0) / n).max(1.0);
    let tiles = round.floor <= 20;
    let bottom = h - 6.0;
    let depth = if tiles { (step * 0.9).clamp(18.0, 60.0) } else { 34.0 };
    let top = bottom - depth;
    // Dancers stand on the floor, as big as the room allows: on a tile floor
    // up to about one and a half tiles wide. The back row stands above them
    // at three quarters the size, under the string lights.
    let room = (top - 30.0).max(40.0);
    let want = if tiles { (step * 1.5 / 48.0).clamp(1.4, 2.8) } else { 2.0 };
    let scale = want.min(room / (48.0 * 1.85)).max(0.5);
    let back_scale = scale * 0.75;
    let back_top = top - 48.0 * scale * 0.85 - 48.0 * back_scale;
    FloorLayout { x0: margin + step / 2.0, step, top, bottom, tiles, scale, back_top, back_scale }
}

/// Party colours, for the floor lights and the bunting.
const LIGHTS: [Color; 4] = [
    Color::new(0.94, 0.35, 0.63, 1.0),
    Color::new(1.0, 0.82, 0.24, 1.0),
    Color::new(0.35, 0.78, 1.0, 1.0),
    Color::new(0.47, 0.90, 0.47, 1.0),
];

/// Paint the hall into its `w`×`h` slot.
pub fn draw_art(v: &DanceView, w: f32, h: f32, time: f32) {
    let s = &v.session;
    let r = &s.round;
    let l = floor_layout(r, w, h);
    let beat = (time * 2.0).floor() as i32;

    // String lights across the top, blinking on the beat.
    for i in 0..14 {
        let x = 10.0 + i as f32 * (w - 20.0) / 13.0;
        let sag = ((i as f32 / 13.0) * std::f32::consts::PI).sin() * 14.0;
        let c = LIGHTS[(i as i32 + beat).rem_euclid(4) as usize];
        draw_circle(x, 10.0 + sag, 4.0, c);
    }
    draw_line(10.0, 10.0, w - 10.0, 10.0, 1.0, Color::new(1.0, 1.0, 1.0, 0.15));

    // The couple under their arch at the back, the guests either side, all
    // bobbing to the music. They clap when you land on your partner.
    let won = s.phase == DancePhase::Won;
    let back = l.back_top;
    let gs = l.back_scale;
    let mid = w / 2.0;
    let arch_w = 120.0 * gs;
    draw_arch(mid, back + 44.0 * gs, arch_w, 64.0 * gs, time);
    let couple = [(Partner::Sprocket, mid - 26.0 * gs), (Partner::Rivet, mid + 26.0 * gs)];
    for (who, x) in couple {
        if who == r.partner {
            continue; // dancing down on the floor
        }
        draw_partner(who, x, back, gs, time, won);
    }
    let guests = [
        (crate::sprites::robots::draw_toaster as fn(f32, f32, f32), mid - arch_w * 0.9),
        (crate::sprites::robots::draw_spring_bot, mid + arch_w * 0.9),
        (crate::sprites::robots::draw_boombox, mid + arch_w * 1.45),
        (crate::sprites::robots::draw_bell_bot, mid - arch_w * 1.45),
    ];
    for (draw, x) in guests {
        if x - 24.0 * gs < 0.0 || x + 24.0 * gs > w {
            continue;
        }
        let hop = if won { ((time * 8.0 + x).sin()).abs() * 6.0 } else { ((time * 2.0 * std::f32::consts::PI).sin()).abs() * 2.0 };
        at_scale(x, back - hop, gs, || draw(0.0, 0.0, time));
    }
    // Grandpa Gearbox watches from the side, unless he's dancing.
    if r.partner != Partner::Gearbox && mid - arch_w * 2.0 - 24.0 * gs > 0.0 {
        at_scale(mid - arch_w * 2.0, back, gs, || crate::sprites::robots::draw_rusty_bot(0.0, 0.0, time));
    }

    // The floor.
    if l.tiles {
        for t in 0..=r.floor {
            let x = l.x(t as f32) - l.step / 2.0;
            let k = (t as i32 + beat).rem_euclid(4) as usize;
            let lit = (t as i32 + beat).rem_euclid(3) == 0;
            let c = LIGHTS[k];
            draw_rectangle(x + 1.0, l.top, l.step - 2.0, l.bottom - l.top, Color::new(c.r * 0.35, c.g * 0.35, c.b * 0.35, 1.0));
            if lit {
                draw_rectangle(x + 3.0, l.top + 2.0, l.step - 6.0, l.bottom - l.top - 4.0, Color::new(c.r, c.g, c.b, 0.45));
            }
            draw_rectangle_lines(x + 1.0, l.top, l.step - 2.0, l.bottom - l.top, 1.5, Color::new(1.0, 1.0, 1.0, 0.25));
            if r.numbered(t) {
                label(&t.to_string(), l.x(t as f32), l.bottom - 6.0, ((l.step * 0.55).clamp(12.0, 28.0)).min((l.bottom - l.top) * 0.7), WHITE);
            }
        }
    } else {
        // A long glowing number line.
        let y = (l.top + l.bottom) / 2.0 - 4.0;
        draw_rectangle(l.x(0.0) - 8.0, y - 4.0, l.x(r.floor as f32) - l.x(0.0) + 16.0, 8.0, Color::new(0.25, 0.15, 0.35, 1.0));
        draw_line(l.x(0.0), y, l.x(r.floor as f32), y, 3.0, GOLD);
        for t in 0..=r.floor {
            let x = l.x(t as f32);
            let on_grid = t % r.jump.max(1) == 0;
            let big = t % 10 == 0 && r.jump == 1 || on_grid && r.jump > 1;
            let tick = if big { 9.0 } else if t % 5 == 0 { 6.0 } else { 3.0 };
            if r.jump == 1 || on_grid {
                draw_line(x, y - tick, x, y + tick, if big { 2.0 } else { 1.0 }, CREAM);
            }
            if r.numbered(t) {
                label(&t.to_string(), x, l.bottom + 2.0, 15.0, CREAM);
            }
        }
    }

    // The partner, waiting on their tile with their number over their head
    // when the floor doesn't show it, then twirling with you.
    let px_ = l.x(r.target as f32);
    let feet = l.top + (l.bottom - l.top) * 0.35;
    let ds = l.scale;
    let reach = s.phase == DancePhase::Reacting && matches!(s.landing, Some(Landing::Short { .. }));
    let partner_hop = if won { ((time * 9.0).sin()).abs() * 10.0 } else if reach { 3.0 } else { 0.0 };
    draw_partner(r.partner, px_, feet - 48.0 * ds - partner_hop, ds, time, won);
    if !r.numbered(r.target) {
        tag(&r.target.to_string(), px_ + 22.0 * ds, feet - 26.0 * ds, false);
    }

    // The hero: a hop each step (a big arc for a jump), a spin on the win.
    let pos = s.position();
    let hx = l.x(pos);
    let frac = pos.fract();
    let hop = match s.phase {
        DancePhase::Dancing => {
            let arc = if r.jump > 1 { 30.0 } else { 10.0 };
            (frac * std::f32::consts::PI).sin() * arc * ds.min(1.5)
        }
        DancePhase::Won => ((time * 9.0).sin()).abs() * 10.0,
        _ => (time * 2.0 * std::f32::consts::PI).sin().abs() * 2.0,
    };
    let dir = match s.phase {
        DancePhase::Won => [Dir::Down, Dir::Left, Dir::Up, Dir::Right][((time * 8.0) as usize) % 4],
        _ if (r.target as f32) < pos => Dir::Left,
        _ => Dir::Right,
    };
    let frame = if s.phase == DancePhase::Dancing { ((s.clock * 8.0) as u32) % 4 } else { 0 };
    // The jump's trail of arcs, so the kid can see the jumps they took.
    if r.jump > 1 && s.phase != DancePhase::Choosing {
        let taken = s.steps_taken();
        for k in 0..taken {
            let a = r.land(s.at, k) as f32;
            let b = r.land(s.at, k + 1) as f32;
            arc(l.x(a), l.x(b), (l.top + l.bottom) / 2.0 - 6.0, 26.0, GOLD);
        }
    }
    // Where you stand, when the floor doesn't say.
    if s.phase == DancePhase::Choosing && !r.numbered(s.at) {
        tag(&s.at.to_string(), hx - 20.0 * ds, feet - 26.0 * ds, true);
    }
    at_scale(hx, feet - 48.0 * ds - hop, ds, || {
        if v.girl {
            crate::sprites::player::draw_player_girl(0.0, 0.0, dir, frame, time);
        } else {
            crate::sprites::player::draw_player_boy(0.0, 0.0, dir, frame, time);
        }
    });

    // The toffee shower: toffees fly from the guests; one drops into the
    // hero's hands and floats up to the counter.
    if won {
        let t = s.clock;
        for i in 0..9 {
            let start = i as f32 * 0.12;
            let u = ((t - start) / 1.1).clamp(0.0, 1.0);
            if u <= 0.0 || u >= 1.0 {
                continue;
            }
            let fx = mid + (i as f32 - 4.0) * 30.0;
            let tx = hx + (i as f32 - 4.0) * 26.0;
            let x = fx + (tx - fx) * u;
            let y = back + (feet - back) * u - (u * std::f32::consts::PI).sin() * 70.0;
            crate::ui::hud::draw_toffee(x, y, 1.2);
        }
        // The one you catch.
        let u = ((t - 0.4) / 0.8).clamp(0.0, 1.0);
        if t > 0.4 {
            let (x0, y0) = (mid, back);
            let (x1, y1) = (hx + 10.0 * ds, feet - 30.0 * ds);
            let rise = ((t - 1.6) / 1.2).clamp(0.0, 1.0);
            let x = x0 + (x1 - x0) * u + (w - 30.0 - x1) * rise;
            let y = y0 + (y1 - y0) * u - (u * std::f32::consts::PI).sin() * 60.0 + (10.0 - y1) * rise;
            draw_circle(x, y, 14.0 * (1.0 - rise * 0.5), Color::new(1.0, 0.9, 0.5, 0.35));
            crate::ui::hud::draw_toffee(x, y, 1.6);
        }
    }

    // A miss: a little "?" for short ("a bit more!"), a wobble for past.
    if s.phase == DancePhase::Reacting {
        let (mark, x) = match s.landing {
            Some(Landing::Short { .. }) => ("...", (hx + px_) / 2.0),
            _ => ("whoa!", hx),
        };
        label(mark, x, feet - 60.0 * ds - 8.0, 22.0, CREAM);
    }
}

/// Draw `f` (a 48-px sprite whose top-left is at 0,0) centred at x, top y,
/// `s` times as big.
fn at_scale(x: f32, y: f32, s: f32, f: impl FnOnce()) {
    let xf = Affine2::from_scale_angle_translation(vec2(s, s), 0.0, vec2(x - 24.0 * s, y));
    crate::draw::with_transform(xf, f);
}

fn draw_partner(who: Partner, x: f32, y: f32, s: f32, time: f32, party: bool) {
    let hop = if party { ((time * 8.0 + x).sin()).abs() * 4.0 } else { 0.0 };
    at_scale(x, y - hop, s, || match who {
        Partner::Sparky => crate::sprites::robot::draw_robot(0.0, 0.0, Dir::Down, 0, time),
        Partner::Sprocket => crate::sprites::robots::draw_sprocket(0.0, 0.0, time),
        Partner::Rivet => crate::sprites::robots::draw_rivet(0.0, 0.0, time),
        Partner::Gearbox => crate::sprites::robots::draw_rusty_bot(0.0, 0.0, time),
    });
}

/// The wedding arch: two posts and a curve of flowers.
fn draw_arch(cx: f32, foot: f32, w: f32, h: f32, time: f32) {
    let post = Color::new(0.95, 0.92, 0.85, 1.0);
    let top = foot - h;
    draw_rectangle(cx - w / 2.0 - 3.0, top + h * 0.3, 6.0, h * 0.7, post);
    draw_rectangle(cx + w / 2.0 - 3.0, top + h * 0.3, 6.0, h * 0.7, post);
    for i in 0..=16 {
        let u = i as f32 / 16.0;
        let a = std::f32::consts::PI * (1.0 - u);
        let x = cx + a.cos() * w / 2.0;
        let y = top + h * 0.3 - a.sin() * h * 0.3;
        let c = LIGHTS[i % 4];
        let r = 4.5 + (time * 3.0 + i as f32).sin() * 0.6;
        draw_circle(x, y, r + 1.0, Color::new(0.2, 0.45, 0.25, 1.0));
        draw_circle(x, y, r, c);
    }
}

/// A number in a cream box beside a dancer, at (x, y): to its right, or
/// (`left`) ending at x.
fn tag(text: &str, x: f32, y: f32, left: bool) {
    let tw = measure_text(text, None, 20, 1.0).width;
    let bx = if left { x - tw - 10.0 } else { x };
    draw_rectangle(bx, y - 18.0, tw + 10.0, 22.0, CREAM);
    draw_rectangle_lines(bx, y - 18.0, tw + 10.0, 22.0, 2.0, GOLD);
    draw_text(text, bx + 5.0, y - 1.0, 20.0, INK);
}

/// A dotted arc from x0 to x1 at height y: one jump.
fn arc(x0: f32, x1: f32, y: f32, h: f32, c: Color) {
    for i in 0..=10 {
        let u = i as f32 / 10.0;
        draw_circle(x0 + (x1 - x0) * u, y - (u * std::f32::consts::PI).sin() * h, 1.8, c);
    }
}

fn label(s: &str, x: f32, baseline: f32, size: f32, c: Color) {
    let tw = measure_text(s, None, size as u16, 1.0).width;
    draw_text(s, x - tw / 2.0 + 1.0, baseline + 1.0, size, Color::new(0.0, 0.0, 0.0, 0.5));
    draw_text(s, x - tw / 2.0, baseline, size, c);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round(stage: DanceStage, start: u16, target: u16, floor: u16, jump: u16) -> DanceRound {
        DanceRound { stage, partner: Partner::Sparky, start, target, floor, jump, max_steps: 20 }
    }

    #[test]
    fn the_call_names_the_partner() {
        assert_eq!(call_line(&round(DanceStage::Count, 0, 4, 10, 1)), "Dance to Sparky!");
        assert_eq!(call_line(&round(DanceStage::Jumps, 0, 12, 36, 3)), "Jumps of 3! Dance to Sparky!");
        assert_eq!(steps_label(1, false), "1 step");
        assert_eq!(steps_label(4, true), "4 jumps");
    }

    #[test]
    fn the_whole_floor_fits_the_slot() {
        for r in [round(DanceStage::Count, 0, 4, 10, 1), round(DanceStage::Gap, 3, 15, 20, 1), round(DanceStage::Leap, 20, 61, 100, 1), round(DanceStage::Jumps, 0, 45, 108, 9)] {
            for (w, h) in [(320.0, 200.0), (760.0, 380.0)] {
                let l = floor_layout(&r, w, h);
                assert!(l.x(0.0) - l.step / 2.0 >= 0.0 && l.x(r.floor as f32) + l.step / 2.0 <= w, "{r:?} in {w}x{h}: {l:?}");
                assert!(l.top > 0.0 && l.bottom <= h, "{l:?}");
                assert!(l.back_top > 20.0, "the back row stands under the lights: {l:?}");
                assert!(l.back_top + 48.0 * l.back_scale <= l.top - 48.0 * l.scale * 0.6, "the back row stands behind the dancers: {l:?}");
            }
        }
    }

    #[test]
    fn keys_pick_steps_and_dance() {
        let s = DanceSession::new(round(DanceStage::Leap, 0, 40, 100, 1));
        assert_eq!(handle_key(&FrameInput::empty().with_key_pressed(KeyCode::Up), &s), Some(DanceInput::Add(1)));
        assert_eq!(handle_key(&FrameInput::empty().with_key_pressed(KeyCode::Left), &s), Some(DanceInput::Add(-1)));
        assert_eq!(handle_key(&FrameInput::empty().with_key_pressed(KeyCode::Enter), &s), Some(DanceInput::Go));
        assert_eq!(handle_key(&FrameInput::empty().with_key_pressed(KeyCode::Escape), &s), Some(DanceInput::Leave));
    }
}
