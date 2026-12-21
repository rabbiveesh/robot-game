//! The Bevy app around the pure game core.
//!
//! ```text
//!  PreUpdate (after Bevy's input)   Update                         PostUpdate
//!  ──────────────────────────────   ──────                         ──────────
//!  capture: Bevy input ──► FrameInput ──► Game::step(input, dt, screen)
//!   + the panel tapped                    Game::render ──► draw::Cmd list ──► paint: ShapePainter
//!   + art slot sizes                                                             + pooled Text2d
//!                                         Game::ui_views ──► UiViews ──► panels (Bevy UI, ui::kit)
//!   + text typed in the web text input ◄── Game::text_field ──► web.rs lays an <input> over it
//! ```
//!
//! `Game` holds `Rc`s (the save backend), so it lives as a non-send
//! resource and every system touching it runs on the main thread.

use bevy::camera::visibility::RenderLayers;
use bevy::camera::ScalingMode;
use bevy::input::keyboard::KeyboardInput;
use bevy::input::touch::Touches;
use bevy::prelude::*;
use bevy::sprite::Anchor;
use bevy::text::{FontSmoothing, LineHeight};
use bevy::window::PrimaryWindow;
use bevy_vector_shapes::prelude::*;

use crate::draw::{self, Cmd};
use crate::game::{Game, GAME_H, GAME_W};
use crate::input::{FrameInput, KeyCode as GameKey};
use crate::ui::kit::{ArtSizes, PanelSystems, Pressed};
use crate::ui::metrics::{FontMetrics, TextMetrics};
use crate::ui::views::UiViews;
use crate::ui::{self, ArtId};

/// The input `capture` built this frame, read by `run_frame`.
#[derive(Resource, Default)]
pub struct CurrentInput(pub FrameInput);

/// Draw commands for this frame (recorded by `run_frame`), consumed by
/// `paint`. Anything may fill it: the screenshots example paints lists it
/// recorded headlessly.
#[derive(Resource, Default)]
pub struct DrawList(pub Vec<Cmd>);

/// A reusable `Text2d` for one `Cmd::Text` per frame.
#[derive(Component)]
struct PooledText;

/// Paints the [`DrawList`] every frame: camera, default font, shapes, text.
pub struct DrawPlugin;

impl Plugin for DrawPlugin {
    fn build(&self, app: &mut App) {
        // The bundled Unifont becomes Bevy's default font, so every text gets
        // −, ×, ÷, ★ and emoji without naming a font.
        app.world_mut()
            .resource_mut::<Assets<Font>>()
            .insert(AssetId::default(), Font::from_bytes(crate::text::FONT_BYTES.to_vec()))
            .expect("default font slot");
        app.add_plugins((Shape2dPlugin::default(), ui::PanelsPlugin))
            .insert_resource(ClearColor(Color::srgb_u8(10, 10, 26)))
            .init_resource::<DrawList>()
            .add_systems(Startup, spawn_camera)
            // Before Bevy lays out Text2d (PostUpdate), so a pooled text
            // that moves and changes words does both in the same frame.
            .add_systems(Update, paint.after(PanelSystems));
    }
}

/// Wires the `Game` (a non-send resource the app inserts) into Bevy: input
/// capture, step, render into the [`DrawList`].
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(DrawPlugin)
            .init_resource::<CurrentInput>()
            // After picking, so a panel tap Bevy hit-tests this frame rides
            // in the same FrameInput as the click that made it. Unordered,
            // the two can land a frame apart (they did on the web build).
            .add_systems(
                PreUpdate,
                capture.after(bevy::input::InputSystems).after(bevy::picking::PickingSystems::Last),
            )
            .add_systems(Update, run_frame.before(PanelSystems));
    }
}

/// The window the game opens in on desktop; the web build fills its page.
pub fn primary_window() -> Window {
    Window {
        title: "Robot Buddy Adventure".into(),
        resolution: (GAME_W as u32, GAME_H as u32).into(),
        canvas: Some("#bevy".into()),
        fit_canvas_to_parent: true,
        prevent_default_event_handling: true,
        ..default()
    }
}

/// Unix seconds, for stamping records.
fn wall_clock() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        js_sys::Date::now() / 1000.0
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
    }
}

/// A seed from the wall clock, so each launch plays differently.
pub fn clock_seed() -> u64 {
    #[cfg(target_arch = "wasm32")]
    {
        js_sys::Date::now() as u64 ^ (js_sys::Math::random() * u32::MAX as f64) as u64
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(42)
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        IsDefaultUiCamera,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::WindowSize,
            ..OrthographicProjection::default_2d()
        }),
    ));
}

/// Screen size in logical pixels (what the game lays out in).
fn screen_of(window: &Window) -> (f32, f32) {
    (window.width(), window.height())
}

fn capture(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    mut typed: MessageReader<KeyboardInput>,
    window: Query<&Window, With<PrimaryWindow>>,
    mut pressed: ResMut<Pressed>,
    art: Res<ArtSizes>,
    mut out: ResMut<CurrentInput>,
) {
    let mut input = FrameInput::empty();
    input.ui_press = pressed.action.take();
    input.click_on_ui = std::mem::take(&mut pressed.on_ui);
    input.art.clone_from(&art.0);
    for k in keys.get_just_pressed().filter_map(|&k| GameKey::from_bevy(k)) {
        input = input.with_key_pressed(k);
    }
    for k in keys.get_pressed().filter_map(|&k| GameKey::from_bevy(k)) {
        input = input.with_key_down(k);
    }
    for ev in typed.read() {
        if ev.state.is_pressed() {
            for c in ev.text.iter().flat_map(|t| t.chars()).filter(|c| !c.is_control()) {
                input = input.with_char(c);
            }
        }
    }
    // A finger landing counts as a click where it landed; between taps the
    // pointer stays where the last one was.
    let last = out.0.mouse_pos;
    let cursor = window.single().ok().and_then(|w| w.cursor_position());
    input.mouse_pos = cursor.map_or(last, |p| (p.x, p.y));
    input.mouse_clicked = mouse.just_pressed(MouseButton::Left);
    input.mouse_down = mouse.pressed(MouseButton::Left);
    input.mouse_released = mouse.just_released(MouseButton::Left);
    // The first finger down is the pointer: it presses, drags and lets go.
    if let Some(t) = touches.iter_just_pressed().next() {
        input.mouse_pos = (t.position().x, t.position().y);
        input.mouse_clicked = true;
        input.mouse_down = true;
    } else if let Some(t) = touches.iter().next() {
        input.mouse_pos = (t.position().x, t.position().y);
        input.mouse_down = true;
    } else if let Some(t) = touches.iter_just_released().next() {
        input.mouse_pos = (t.position().x, t.position().y);
        input.mouse_released = true;
    }
    #[cfg(target_arch = "wasm32")]
    {
        (input.text_edit, input.text_submit) = crate::web::text_field_take();
    }
    input.now = wall_clock();
    crate::trace::next_frame();
    if crate::trace::enabled() {
        trace_frame_input(&out.0, &input);
    }
    out.0 = input;
}

/// One line whenever the pointer part of the frame's input is interesting:
/// a press, a release, the held state flipping, or movement while held.
fn trace_frame_input(prev: &FrameInput, now: &FrameInput) {
    let moved_while_down = now.mouse_down && now.mouse_pos != prev.mouse_pos;
    if now.mouse_clicked || now.mouse_released || now.mouse_down != prev.mouse_down || moved_while_down {
        crate::trace!(
            "frame clicked={} down={} released={} pos=({:.0},{:.0}) ui={:?}",
            now.mouse_clicked, now.mouse_down, now.mouse_released, now.mouse_pos.0, now.mouse_pos.1, now.ui_press,
        );
    }
}

fn run_frame(
    mut game: NonSendMut<Game>,
    input: Res<CurrentInput>,
    time: Res<Time>,
    window: Query<&Window, With<PrimaryWindow>>,
    mut list: ResMut<DrawList>,
    mut views: ResMut<UiViews>,
    mut music: Local<crate::audio::music::Player>,
) {
    let Ok(window) = window.single() else { return };
    let screen = screen_of(window);
    game.step(&input.0, time.delta_secs(), screen);
    let counts = game.take_score_notes();
    music.sync(game.music_cue(), &counts, crate::settings::music_enabled());
    draw::begin_frame(screen, time.elapsed_secs_f64());
    game.render(screen, &input.0);
    *views = game.ui_views(screen);
    views.draw_all_art(&input.0.art);
    list.0 = draw::take_commands();
    // A phone keyboard needs a real text input to open; lay one over the box.
    #[cfg(target_arch = "wasm32")]
    crate::web::text_field_sync(game.text_field(screen).as_ref(), screen);
}

/// Painter's order: each command sits a hair in front of the one before.
const Z_START: f32 = -900.0;
const Z_STEP: f32 = 0.01;

fn paint(
    mut commands: Commands,
    mut painter: ShapePainter,
    mut list: ResMut<DrawList>,
    art: Res<ArtSizes>,
    window: Query<&Window, With<PrimaryWindow>>,
    mut pool: Query<
        (Entity, &mut Text2d, &mut TextFont, &mut TextColor, &mut Transform, &mut Visibility, &mut RenderLayers),
        With<PooledText>,
    >,
    mut retouch: Local<Vec<Entity>>,
) {
    let Ok(window) = window.single() else { return };
    let screen = screen_of(window);
    // Which surface commands go to: the screen (layer 0), or an art slot.
    let mut layer = 0u8;
    let mut size = screen;
    let metrics = FontMetrics::bundled();

    // Bevy lays a Text2d out only for a camera that saw sprites last frame,
    // and drops the change otherwise: a slot that just moved into an art
    // slot's layer (or came back from hidden) would keep its old words. So
    // whatever changed this frame is marked changed again next frame.
    let last = std::mem::take(&mut *retouch);
    let cmds = std::mem::take(&mut list.0);
    let mut slots = pool.iter_mut();
    let mut z = Z_START;
    for cmd in &cmds {
        // Top-left, y-down pixels → Bevy world (origin at the surface's
        // center, y up).
        let (sw, sh) = size;
        let to_world = |x: f32, y: f32| Vec2::new(x - sw / 2.0, sh / 2.0 - y);
        z += Z_STEP;
        painter.reset();
        painter.cap = Cap::None;
        painter.render_layers = (layer > 0).then(|| RenderLayers::layer(layer as usize));
        match cmd {
            Cmd::Layer(n) => {
                layer = *n;
                size = match ArtId::ALL.iter().find(|a| a.layer() == layer) {
                    Some(&id) => art.0.iter().find(|(a, _)| *a == id).map_or((1.0, 1.0), |&(_, r)| (r.w, r.h)),
                    None => screen,
                };
            }
            Cmd::Rect { x, y, w, h, color } => {
                painter.set_translation(to_world(x + w / 2.0, y + h / 2.0).extend(z));
                painter.set_color(bevy_color(*color));
                painter.rect(Vec2::new(*w, *h));
            }
            Cmd::RectLines { x, y, w, h, thickness, color } => {
                painter.set_translation(to_world(x + w / 2.0, y + h / 2.0).extend(z));
                painter.set_color(bevy_color(*color));
                painter.hollow = true;
                painter.thickness = *thickness;
                painter.rect(Vec2::new(*w, *h));
            }
            Cmd::Circle { x, y, r, color } => {
                painter.set_translation(to_world(*x, *y).extend(z));
                painter.set_color(bevy_color(*color));
                painter.circle(*r);
            }
            Cmd::CircleLines { x, y, r, thickness, color } => {
                // The ring straddles the radius, as macroquad drew it.
                painter.set_translation(to_world(*x, *y).extend(z));
                painter.set_color(bevy_color(*color));
                painter.hollow = true;
                painter.thickness = *thickness;
                painter.circle(r + thickness / 2.0);
            }
            Cmd::Ellipse { x, y, rx, ry, rotation, color } => {
                if *rx <= 0.0 || *ry <= 0.0 {
                    continue;
                }
                painter.set_translation(to_world(*x, *y).extend(z));
                painter.set_rotation(Quat::from_rotation_z(-rotation.to_radians()));
                painter.set_scale(Vec3::new(1.0, ry / rx, 1.0));
                painter.set_color(bevy_color(*color));
                painter.circle(*rx);
            }
            Cmd::Line { x1, y1, x2, y2, thickness, color } => {
                painter.set_translation(Vec3::new(0.0, 0.0, z));
                painter.set_color(bevy_color(*color));
                painter.thickness = *thickness;
                painter.line(to_world(*x1, *y1).extend(0.0), to_world(*x2, *y2).extend(0.0));
            }
            Cmd::Triangle { a, b, c, color } => {
                painter.set_translation(Vec3::new(0.0, 0.0, z));
                painter.set_color(bevy_color(*color));
                painter.triangle(to_world(a.x, a.y), to_world(b.x, b.y), to_world(c.x, c.y));
            }
            Cmd::Text { text, x, y, size, color } => {
                // Anchored at the top-left of a one-em line box, so the
                // baseline lands `ascent` below it, where macroquad put it.
                let top = to_world(*x, y - metrics.ascent(*size));
                let font = TextFont::from_font_size(*size as f32).with_font_smoothing(FontSmoothing::AntiAliased);
                let tf = Transform::from_translation(top.extend(z));
                let layers = RenderLayers::layer(layer as usize);
                match slots.next() {
                    Some((e, mut t, mut f, mut c, mut transform, mut vis, mut rl)) => {
                        let mut touched = t.0 != *text;
                        if touched {
                            t.0.clone_from(text);
                        } else if last.contains(&e) {
                            t.set_changed();
                        }
                        touched |= rl.set_if_neq(layers);
                        touched |= *vis == Visibility::Hidden;
                        if touched {
                            retouch.push(e);
                        }
                        f.set_if_neq(font);
                        c.set_if_neq(TextColor(bevy_color(*color)));
                        transform.set_if_neq(tf);
                        vis.set_if_neq(Visibility::Inherited);
                    }
                    None => {
                        commands.spawn((
                            PooledText,
                            Text2d::new(text.clone()),
                            font,
                            LineHeight::RelativeToFont(1.0),
                            TextColor(bevy_color(*color)),
                            Anchor::TOP_LEFT,
                            tf,
                            layers,
                        ));
                    }
                }
            }
        }
    }
    for (_, _, _, _, _, mut vis, _) in slots {
        vis.set_if_neq(Visibility::Hidden);
    }
}

fn bevy_color(c: draw::Color) -> Color {
    Color::srgba(c.r, c.g, c.b, c.a)
}
