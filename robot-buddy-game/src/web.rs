//! Browser APIs the game uses, via `web-sys`: localStorage, tab visibility,
//! speech synthesis, file download, the wall clock, and the text input laid
//! over the game's text box (so a phone's keyboard opens). WASM-only; native
//! builds have their own stand-ins at each call site.

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

use crate::input::TextField;

fn window() -> Option<web_sys::Window> {
    web_sys::window()
}

fn storage() -> Option<web_sys::Storage> {
    window()?.local_storage().ok().flatten()
}

pub fn storage_get(key: &str) -> Option<String> {
    storage()?.get_item(key).ok().flatten()
}

pub fn storage_set(key: &str, value: &str) {
    if let Some(s) = storage() {
        let _ = s.set_item(key, value);
    }
}

pub fn page_is_hidden() -> bool {
    window()
        .and_then(|w| w.document())
        .is_some_and(|d| d.hidden() || d.visibility_state() == web_sys::VisibilityState::Hidden)
}

/// Speak `text`, cutting off whatever was being said.
pub fn speak(text: &str, pitch: f32, rate: f32) {
    let Some(synth) = window().and_then(|w| w.speech_synthesis().ok()) else { return };
    synth.cancel();
    let Ok(u) = web_sys::SpeechSynthesisUtterance::new_with_text(text) else { return };
    u.set_pitch(pitch);
    u.set_rate(rate);
    u.set_volume(0.8);
    synth.speak(&u);
}

pub fn cancel_speech() {
    if let Some(synth) = window().and_then(|w| w.speech_synthesis().ok()) {
        synth.cancel();
    }
}

/// Offer `data` to the user as a file download named `filename`.
pub fn download(data: &str, filename: &str, mime: &str) {
    let Some(document) = window().and_then(|w| w.document()) else { return };
    let parts = js_sys::Array::of1(&wasm_bindgen::JsValue::from_str(data));
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type(mime);
    let Ok(blob) = web_sys::Blob::new_with_str_sequence_and_options(&parts, &opts) else { return };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else { return };
    if let Some(a) = document.create_element("a").ok().and_then(|e| e.dyn_into::<web_sys::HtmlAnchorElement>().ok()) {
        a.set_href(&url);
        a.set_download(filename);
        a.click();
    }
    let _ = web_sys::Url::revoke_object_url(&url);
}

/// Seconds since the Unix epoch.
pub fn now_secs() -> u64 {
    (js_sys::Date::now() / 1000.0) as u64
}

/// Today's date as `YYYY-MM-DDTHH:MM:SS.sssZ`.
pub fn iso_date() -> String {
    js_sys::Date::new_0().to_iso_string().into()
}

// ─── Text field ─────────────────────────────────────────
//
// A phone only opens its keyboard when a real text input is tapped; a canvas
// never gets one. So while the game shows a text box (`Game::text_field`), a
// see-through <input> sits exactly over it: the game still draws the box, the
// letters and the cursor, the input only catches the tap and the typing.
// Edits go back into the game as `FrameInput::text_edit` (the whole text, so
// autocorrect and word-at-a-time keyboards work), and the game's own value is
// written back into the input, so desktop typing on the canvas and the
// input never disagree.

/// What the input saw since the game last looked.
#[derive(Default)]
struct Typed {
    text: Option<String>,
    submit: bool,
    /// An IME is mid-word (Android keyboards compose whole words); writing
    /// the value back now would throw the word away.
    composing: bool,
}

struct Overlay {
    input: web_sys::HtmlInputElement,
    typed: Rc<RefCell<Typed>>,
    shown: bool,
    _listeners: Vec<Closure<dyn FnMut(web_sys::Event)>>,
}

thread_local! {
    static OVERLAY: RefCell<Option<Overlay>> = const { RefCell::new(None) };
}

const OVERLAY_STYLE: &str = "position:fixed;display:none;z-index:1;margin:0;border:0;padding:0 12px;\
    box-sizing:border-box;background:transparent;color:transparent;caret-color:transparent;outline:none;\
    font-size:16px;-webkit-tap-highlight-color:transparent;-webkit-user-select:text;user-select:text;";

fn make_overlay() -> Option<Overlay> {
    let document = window()?.document()?;
    let input: web_sys::HtmlInputElement = document.create_element("input").ok()?.dyn_into().ok()?;
    for (k, v) in [
        ("type", "text"),
        ("autocomplete", "off"),
        ("autocapitalize", "words"),
        ("autocorrect", "off"),
        ("spellcheck", "false"),
        ("enterkeyhint", "go"),
        ("aria-label", "Your name"),
        ("style", OVERLAY_STYLE),
    ] {
        let _ = input.set_attribute(k, v);
    }
    document.body()?.append_child(&input).ok()?;

    let typed = Rc::new(RefCell::new(Typed::default()));
    let mut listeners = Vec::new();
    let mut listen = |event: &str, f: Box<dyn FnMut(web_sys::Event)>| {
        let c = Closure::wrap(f);
        let _ = input.add_event_listener_with_callback(event, c.as_ref().unchecked_ref());
        listeners.push(c);
    };
    let (t, el) = (typed.clone(), input.clone());
    listen("input", Box::new(move |_| t.borrow_mut().text = Some(el.value())));
    let t = typed.clone();
    listen("compositionstart", Box::new(move |_| t.borrow_mut().composing = true));
    let (t, el) = (typed.clone(), input.clone());
    listen("compositionend", Box::new(move |_| {
        let mut t = t.borrow_mut();
        t.composing = false;
        t.text = Some(el.value());
    }));
    let (t, el) = (typed.clone(), input.clone());
    listen("keydown", Box::new(move |e| {
        let Some(k) = e.dyn_ref::<web_sys::KeyboardEvent>() else { return };
        if k.key() == "Enter" && !k.is_composing() {
            e.prevent_default();
            t.borrow_mut().submit = true;
            // Put the keyboard away; keys go back to the game.
            let _ = el.blur();
            focus_canvas();
        }
    }));
    Some(Overlay { input, typed, shown: false, _listeners: listeners })
}

fn focus_canvas() {
    let canvas = window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id("bevy"));
    if let Some(c) = canvas.and_then(|c| c.dyn_into::<web_sys::HtmlElement>().ok()) {
        let _ = c.focus();
    }
}

/// Where the game's logical pixels land on the page: the canvas's top-left
/// and CSS pixels per logical pixel. Usually 1, but the canvas and the game
/// can disagree on high-DPI screens, and the input must sit on the drawn box.
fn canvas_mapping(screen: (f32, f32)) -> (f32, f32, f32) {
    let canvas = window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id("bevy"));
    match canvas {
        Some(c) if screen.0 > 0.0 => {
            let r = c.get_bounding_client_rect();
            (r.left() as f32, r.top() as f32, r.width() as f32 / screen.0)
        }
        _ => (0.0, 0.0, 1.0),
    }
}

/// Put the input over `field` (in the game's logical pixels on a `screen`
/// that size), or take it away when there's no text box.
pub fn text_field_sync(field: Option<&TextField>, screen: (f32, f32)) {
    OVERLAY.with_borrow_mut(|overlay| {
        if field.is_none() && overlay.as_ref().is_none_or(|o| !o.shown) {
            return;
        }
        if overlay.is_none() {
            *overlay = make_overlay();
        }
        let Some(o) = overlay.as_mut() else { return };
        let style = o.input.style();
        match field {
            Some(f) => {
                let (left, top, scale) = canvas_mapping(screen);
                let (x, y, w, h) = f.rect;
                let (x, y, w, h) = (left + x * scale, top + y * scale, w * scale, h * scale);
                let _ = style.set_property("left", &format!("{x}px"));
                let _ = style.set_property("top", &format!("{y}px"));
                let _ = style.set_property("width", &format!("{w}px"));
                let _ = style.set_property("height", &format!("{h}px"));
                o.input.set_max_length(f.max_chars as i32);
                if !o.typed.borrow().composing && o.input.value() != f.value {
                    o.input.set_value(&f.value);
                }
                if !o.shown {
                    let _ = style.set_property("display", "block");
                    o.shown = true;
                }
            }
            None => {
                let _ = style.set_property("display", "none");
                let _ = o.input.blur();
                *o.typed.borrow_mut() = Typed::default();
                o.shown = false;
            }
        }
    });
}

/// What was typed into the input since last frame: the whole new text, if it
/// changed, and whether Enter / "Go" was pressed.
pub fn text_field_take() -> (Option<String>, bool) {
    OVERLAY.with_borrow(|overlay| {
        let Some(o) = overlay else { return (None, false) };
        let mut t = o.typed.borrow_mut();
        (t.text.take(), std::mem::take(&mut t.submit))
    })
}

thread_local! {
    /// Every AudioContext the page has made (cpal makes the music's), to resume on a gesture.
    static AUDIO_CONTEXTS: RefCell<Vec<web_sys::AudioContext>> = const { RefCell::new(Vec::new()) };
}

/// Autoplay policy: an AudioContext made before the kid has tapped or pressed a key
/// starts suspended. Wrap the page's `AudioContext` constructor so we remember every
/// context made from now on, and resume them all on the first tap, click or key.
/// Call before the music makes its context; idempotent.
pub fn resume_audio_on_gesture() {
    use js_sys::{Array, Function, Object, Proxy, Reflect};
    use wasm_bindgen::JsValue;
    thread_local!(static DONE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
    if DONE.replace(true) {
        return;
    }
    let Some(win) = window() else { return };
    let Ok(orig) = Reflect::get(&win, &"AudioContext".into()) else { return };
    let Ok(orig) = orig.dyn_into::<Function>() else { return };
    let construct = Closure::<dyn FnMut(JsValue, Array) -> Result<JsValue, JsValue>>::new(|target: JsValue, args: Array| {
        let ctx = Reflect::construct(target.unchecked_ref::<Function>(), &args)?;
        if let Ok(c) = ctx.clone().dyn_into::<web_sys::AudioContext>() {
            AUDIO_CONTEXTS.with_borrow_mut(|cs| cs.push(c));
        }
        Ok(ctx)
    });
    let handler = Object::new();
    let _ = Reflect::set(&handler, &"construct".into(), construct.as_ref());
    construct.forget();
    let proxy = Proxy::new(&orig, &handler);
    let _ = Reflect::set(&win, &"AudioContext".into(), &proxy);
    let _ = Reflect::set(&win, &"webkitAudioContext".into(), &proxy);

    let resume = Closure::<dyn FnMut(web_sys::Event)>::new(|_| {
        AUDIO_CONTEXTS.with_borrow(|cs| {
            for c in cs {
                if c.state() != web_sys::AudioContextState::Running {
                    let _ = c.resume();
                }
            }
        });
    });
    if let Some(doc) = win.document() {
        for ev in ["pointerdown", "keydown", "touchend"] {
            let _ = doc.add_event_listener_with_callback_and_bool(ev, resume.as_ref().unchecked_ref(), true);
        }
    }
    resume.forget();
}
