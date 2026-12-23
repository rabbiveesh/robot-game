# Robot Buddy Adventure

A math education RPG for kids (ages 4-10). Zelda-style top-down tile game where math IS the gameplay, not a pop quiz interrupting it.

## Project State

- **`main` branch**: Pure Rust. Domain crate + Bevy game crate, one WASM binary, no hand-written JS. Deployed at https://rabbiveesh.github.io/robot-game/. (The game ran on macroquad until the Bevy port; see ADR-005.)

- **`adaptive-learning-design` branch**: Design specs for the architecture (docs/ only, no code).
  - `docs/adaptive-learning-spec.md` — learner profiles, intake quiz, frustration detection, CRA progression
  - `docs/rpg-quest-spec.md` — math as gameplay, story-embedded puzzles, quest system
  - `docs/architecture-spec.md` — DDD architecture, domain model, reducer pattern, project layout

## Architecture Invariants

These are NOT optional. Every PR must respect these:

1. **The domain is Rust.** All game logic lives in `robot-buddy-domain/`. No browser APIs in domain code. `cargo test` must pass. Adding a field to a domain struct? The compiler finds every place that needs updating.

2. **State mutations happen ONLY through reducers.** `learner_reducer(state, event) → new_state`. Rust ownership enforces this — you can't mutate the old state. The event log is the source of truth.

3. **All randomness is seeded.** Domain functions take `&mut impl Rng`. In tests, `SmallRng::seed_from_u64(42)`. No global RNG state.

4. **The game must never time-pressure a child.** No countdown timers on challenges, ever. We measure response time silently for the adaptive system, but the child never sees a clock.

5. **Pass the Broccoli Test.** For every math interaction, ask: "Would this be more fun with the math removed?" If yes, the math is chocolate-covered broccoli and the design is wrong. The math must BE the gameplay.

6. **No labels shown to kids.** The child never sees "Easy", "Band 3", skill levels, or any indication they're being assessed. The adaptive system is invisible. Parent dashboard is the only place this is visible.

7. **Fail gracefully.** Wrong answers have natural in-game consequences (Sparky's battery drains, door doesn't open, merchant says "hmm that's not right"). Never a red X, never "WRONG!", never punishment.

8. **Tests express intent, not implementation.** Default to resilient tests that use helpers (`game.walk_to_npc("kid_1")`, `game.interact()`, `game.select_option("give")`, `game.answer_correctly()`). These break only when gameplay behavior changes. Use fragile tests (hardcoded coordinates, frame counts, pixel positions) ONLY when specifically protecting a layout or timing contract.

## Tech Stack

- **One language: Rust.** Domain crate + game crate on **Bevy 0.19** (`bevy_vector_shapes` for the procedural art, Bevy UI for panels), single WASM binary. Browser APIs go through `web-sys`.
- **Tests**: `cargo test` runs the domain unit tests and the headless story-style game integration tests (see ADR-002). Don't write test counts into docs; they go stale on the next PR.
- **Build**: `./build-wasm.sh` → cargo (`wasm-release` profile) + `wasm-bindgen` (version must match Cargo.lock) + `wasm-opt` → `robot-buddy-game/www/`. Bevy's cold build is slow (~10+ min); incremental builds are seconds.
- **CI**: GitHub Actions: `cargo test` + WASM build + deploy to Pages, with a cargo cache. No Node, no npm.

## Project Layout

```
Cargo.toml                       # workspace root

robot-buddy-domain/              # Pure Rust domain (no browser deps)
  src/
    lib.rs                       # pub mod types/learning/challenge/economy/logic/world/text/quest
    types.rs                     # Shared enums (Operation, SubSkill, CraStage, Phase,
                                 #   GamePace — parent-set arcade speed)
    learning/                    # Profile reducer, challenge gen, frustration, intake,
                                 #   attempt_log (every challenge in detail, saved, bounded)
                                 #   + attempt_analysis (the report `analyze` prints)
    challenge/                   # Lifecycle state machine
    economy/                     # Rewards, gifts, interaction options, shop, wardrobe
                                 #   (wardrobe = who wears which shop swag; swag given to a
                                 #    buddy leaves the kid and stays with that buddy)
                                 #   (shop = two counters: Bolt takes Dum Dums, Hermie in the
                                 #    trench takes pearls + runs a 3:1 trade desk)
                                 #   (toffee = caught at the wedding; Sparky swaps each for a Dum Dum)
    logic/                       # Puzzle + manipulative reducers (see ADR-003):
                                 #   kenken, patterns, balance, sudoku, shooter,
                                 #   manipulate_concrete, number_line, base_ten,
                                 #   descent (the dive shaft that gates the trench),
                                 #   pearl_hop (Shelly's slingshot number path: count,
                                 #   skip-count, X hops = divide, growing with the band)
                                 #   socks (Sockbot's Sock Shop in Robot Land: pairs of socks
                                 #   for robots' feet: odd/even, doubling, halving, by band)
                                 #   dance (the Robot Land wedding: steps to your partner on a
                                 #   number-line dance floor: count, gap, tens, jumps, by band)
    quest/                       # Quest data model + step reducer + micro-quest gen
    world/                       # movement resolver, random encounters
    text/                        # voice_parser (spoken-number → integer)
    bin/
      simulate.rs                # CLI learning simulator
      analyze.rs                 # "is it working?" report over exported attempt logs

robot-buddy-game/                # Bevy game (depends on domain)
  Cargo.toml
  index.html                     # WASM loader (source — copied into www/ by build)
  music/                         # the soundtrack: one bandstand .song (MML) per Track, compiled in
  src/
    lib.rs                       # re-exports modules so tests/ can use them
    main.rs                      # starts the Bevy app with a Game
    app.rs                       # Bevy plugins: capture FrameInput → Game::step → Game::render → paint
    draw.rs                      # immediate-mode drawing (draw_rectangle, draw_text…) recorded as a
                                 #   Cmd list; app.rs paints it (ShapePainter + pooled Text2d);
                                 #   draw::art paints into a panel's art slot
    game/                        # Game struct + step (pure logic) + render (records draws) + GameEvent
    input.rs                     # FrameInput — single input boundary (+ the game's KeyCode)
    trace.rs                     # opt-in input trace (ROBOT_TRACE=1): per-frame input, drag decisions
    web.rs                       # browser APIs via web-sys: localStorage, speech, download, clock,
                                 #   the see-through <input> over a text box (phone keyboards)
    save.rs                      # SaveBackend trait + LocalStorageBackend (prod) + InMemoryBackend (tests)
    tilemap.rs, npc.rs, session.rs, settings.rs
    npc/voice.rs                 # each Buddy's voice card (body, what they call the kid, their noises;
                                 #   exhaustive match) + `Say`: scene lines any buddy might speak
                                 #   (secret-map entries, fuel/toll nudges, chests, joining/leaving)
                                 #   are templates in that voice. Only Sparky says "boss".
                                 #   `on_the_road`: each buddy's own chatter + what they say when
                                 #   you talk to them while they follow (not their at-home lines).
    sprites/                     # player, robot, npcs, robots (Robot Land's broken residents),
                                 #   swag (cosmetics, per-body fit),
                                 #   attract (the "game here!" beacon over minigame hosts),
                                 #   dressed (THE way a character is drawn: body + swag, posed)
    ui/                          # challenge, concrete (hands-on "Show me" workspace), dance, descent, dialogue, hud, interaction_menu, pearl_hop, shop, socks, swag, swatches, title_screen, settings_overlay, visuals
                                 #   Panels are Bevy UI (ADR-006): Game::ui_views → UiViews (views.rs)
                                 #   → each panel's bundle; taps come back as UiAction in FrameInput
      kit.rs                     # Panel trait, taps, Shrink (text that fits), art slots, scroll lists
      probe.rs                   # UiProbe: headless Bevy layout of the panels + Snapshot::problems
      metrics.rs, rect.rs        # headless font widths; UiRect for the hand-drawn boards
    visuals/                     # math visualization renderers
    audio/                       # TTS (browser speechSynthesis via web.rs) + music: Game::music picks a
                                 #   Track by place/activity; bandstand (Veesh's NES-style engine, git rev
                                 #   pinned) plays it through kira, as written (web and native; Linux builds
                                 #   need libasound2-dev). Game::music_cue steers the band: each Buddy's
                                 #   style (exhaustive match: a new NpcKind needs one), a battery misses
                                 #   run down (thinner mix), a gentle arrangement on frustration; counts
                                 #   ring scale notes (music/notes.rs).
    net/                         # AI dialogue fetch
  tests/                         # headless integration tests — plain `cargo test`, no window
    common/mod.rs                # Harness + story helpers (walk_to_npc, interact, tap(UiAction))
    headless.rs, story.rs        # player-flow tests; assertions read GameEvent log
    panels.rs                    # every panel × 5 screens (360×640 phone up) × awkward data, via UiProbe
  www/                           # build output (gitignored except index.html)
```

## Architecture Decision Records

ADRs document key design decisions, their context, and consequences. Read these before proposing alternatives — the "why not" is usually in the Alternatives Considered section.

- **[ADR-001: Band Blending](docs/adr/001-band-blending.md)** — Bands are distribution centers, not hard levels. Accuracy-based promotion replaces streaks. Spread width tightens on frustration, widens on confidence. Streak is display-only.
- **[ADR-002: Headless Test Harness](docs/adr/002-headless-test-harness.md)** — `Game::step` (pure) / `Game::render` (records draw calls) split, `FrameInput` boundary, `SaveBackend` trait with `InMemoryBackend` for tests, `GameEvent` log as the assertion surface. Story-style integration tests run as plain `cargo test` with no window.
- **[ADR-003: Logic-Puzzle, Manipulative & Quest Domain Layer](docs/adr/003-logic-puzzle-and-manipulative-domain-layer.md)** — Every new feature (extra logic puzzles, CRA manipulatives, quests, shop, encounters, voice parser) is built as a pure, headlessly-tested domain module first; the conflict-prone `game.rs` wiring is the only serial step. The ADR lists what's wired end-to-end vs. domain-only and gives the turnkey wiring recipe.
- **[ADR-004: UI Layout](docs/adr/004-ui-layout.md)** — *Superseded by ADR-006.* Our own declarative layout (node tree → taffy → `Frame` read by draw and click) with `assert_sane` sweeps. Its Alternatives section still explains why hit rects must come from the same layout as the drawing.
- **[ADR-005: Bevy Port](docs/adr/005-bevy-port.md)** — The game runs on Bevy, keeping `Game` as a pure core: `step` stays headless, `render` records macroquad-shaped draw calls that Bevy paints, browser APIs go through `web-sys`.
- **[ADR-006: Panels on Bevy UI](docs/adr/006-bevy-ui-panels.md)** — Panels are Bevy UI built from plain views; taps come back as named `UiAction`s, never coordinates; panel art draws into per-panel art slots. Our layout engine is gone; `UiProbe` lays panels out headlessly so story-test taps and a 5-screen sweep catch off-screen, overlapping and spilling layouts. Supersedes ADR-004.

## Key Domain Concepts

- **LearnerProfile**: Aggregate root. Dials (pace, scaffolding, etc.) + per-operation CRA stages + math band. Immutable, event-sourced.
- **CRA Progression**: Concrete → Representational → Abstract. Tracked per math operation. A kid can be abstract for addition but concrete for division.
- **Frustration Detection**: Analyzes rolling window of last 20 attempts + behavioral signals. Produces recommendations (drop band, encourage, switch to chat).
- **Stealth Assessment**: Every interaction is a data point. The child never feels tested. Assessment happens through gameplay.
- **Event Sourcing with Snapshots**: Events accumulate during a session. On save, snapshot the state + keep last 5 session logs. Bounded growth: the profile part stays small; the attempt log (`attempt_log::MAX_ATTEMPTS` records, a few hundred bytes each) is the bulk, a few hundred KB per slot when full.

## Commands

```bash
# Test
cargo test                                                    # domain + game integration tests

# Run natively
cargo run -p robot-buddy-game

# Build WASM and assemble www/ (needs wasm-bindgen-cli at Cargo.lock's version; wasm-opt optional)
./build-wasm.sh

# Serve locally
cd robot-buddy-game/www && npx serve .

# Screenshot every migrated UI panel natively (real draw code, real game state).
# In the cloud: prefix with xvfb-run -a -s "-screen 0 1920x1080x24" (needs mesa-vulkan-drivers)
SHOT_W=960 SHOT_H=720 SHOT_DIR=/tmp/shots cargo run -p robot-buddy-game --example screenshots --features screenshots

# Debug how input feels on a real device (off by default; zero cost when off).
# Native: per-frame FrameInput and each drag decision → stderr.
ROBOT_TRACE=1 ./target/release/robot-buddy-game 2> input.log
# Web: baked in at build time, lines go to the browser console
ROBOT_TRACE=1 ./build-wasm.sh

# Demo video with the game's real soundtrack (bandstand rendered without a device, muxed in)
DEMO_MP4=/tmp/music-tour.mp4 cargo run --release -p robot-buddy-game --example music_tour --features screenshots
# …and the music answering play (buddy styles, tired/gentle band, counting notes)
DEMO_MP4=/tmp/score-tour.mp4 cargo run --release -p robot-buddy-game --example score_tour --features screenshots

# Simulate adaptive learning
cargo run -p robot-buddy-domain --bin simulate -- --profile gifted

# Is it working? Report over parent exports (Settings → Parent options → Export session data;
# each export carries the whole saved attempt log, overlaps are de-duplicated)
cargo run -p robot-buddy-domain --bin analyze -- exports/*.json
```

## For Implementers

Read these specs before writing code:
1. `docs/architecture-spec.md` — start here.
2. `docs/adaptive-learning-spec.md` — how the learning system works
3. `docs/challenge-lifecycle-spec.md` — challenge state machine + CRA feedback loop
4. `docs/rpg-quest-spec.md` — how quests and story-embedded math work (future)

Domain changes go in `robot-buddy-domain/` (logic, no rendering). Game changes go in `robot-buddy-game/` (rendering, input, state machine). Run `cargo test` before committing.
