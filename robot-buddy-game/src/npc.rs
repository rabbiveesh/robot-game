use crate::prelude::*;
use ::rand::{Rng, rngs::SmallRng};
use robot_buddy_domain::world::movement::{Direction, MoveIntent};
use crate::follower::Pathing;
use crate::game::Entity;
use crate::sprites::{self, Dir};

mod dialogue;
pub mod voice;

/// Whoever's tagging along: Sparky, or a character the kid recruited with a Dum Dum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Buddy {
    Sparky,
    Npc(NpcKind),
}

impl Buddy {
    /// From a stable id: "sparky", or an `NpcKind::as_str()`.
    pub fn from_id(id: &str) -> Option<Buddy> {
        if id == "sparky" { return Some(Buddy::Sparky); }
        NpcKind::from_id(id).map(Buddy::Npc)
    }

    pub fn name(self) -> &'static str {
        match self {
            Buddy::Sparky => "Sparky",
            Buddy::Npc(kind) => kind.display_name(),
        }
    }
}
pub(crate) use dialogue::npc_dialogue_lines;
use voice::Body;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NpcKind {
    Sage,
    SageLab,
    DreamSage,
    Mommy,
    Kid1,
    Kid2,
    Shopkeeper,
    GlitchDog,
    GroveSpirit,
    Pip,
    /// The signpost by the main house. Looks like scenery, but gift it a Dum
    /// Dum and it cheerfully uproots itself to follow you around. For the lolz.
    Signpost,
    // Reef creatures
    ReefShark,
    SeaTurtle,
    Dolphin,
    Crab,
    Jelly,
    Octopus,
    /// Shelly, the pearl clam — one on the reef, one in the trench. Talk to
    /// her and she runs Pearl Hop (`GameState::PearlHop`).
    Clam,
    // Trench creatures
    Anglerfish,
    Eel,
    /// Grandma Myrtle, the reef village's cottage resident.
    TurtleElder,
    /// Hermie, the hermit crab who runs the deep stall in the trench. Carries
    /// his whole shop on his back and takes pearls, not Dum Dums.
    HermitCrab,
    // Space creatures
    MoonAlien,
    FuelBot,
    MarsGuardian,
    StarKeeper,
    StationAlien,
    /// Blaster Bubbe — runs the arcade cabinet on the Goyish Map. Interacting
    /// launches the number-bond space shooter (`GameState::Shooter`).
    ArcadeAlien,
    // Robot Land — every robot is broken in exactly one funny way.
    /// Toasty, a toaster who launches toast whenever he gets excited (always).
    Toaster,
    /// Clank, whose head is on a spring and will not stay on.
    SpringBot,
    /// Sir Vacuums-a-Lot, a crowned robot vacuum with a magnificent moustache.
    Roomba,
    /// Beep, who can only say "beep" and somehow gets the point across.
    TinyBot,
    /// Grandpa Gearbox, rusty, squeaky, full of stories about the old days.
    RustyBot,
    /// Sockbot, who sorts socks into pairs and is always one sock short.
    SockBot,
    // Robot Land's houses — more robots, each broken in one funny way.
    /// Lampy, a desk lamp who is scared of the dark, so he never turns off.
    LampBot,
    /// Hic, a round little robot with the hiccups that never stop.
    HiccupBot,
    /// Fridgey, a fridge who tells cold jokes; his door keeps swinging open.
    FridgeBot,
    /// Bubbles, a washing machine forever mid-spin; everything comes out pink.
    WashBot,
    /// Ding-Dong, a doorbell who rings himself whenever he's excited.
    BellBot,
    /// Mopsy, a mop who is terrified of puddles.
    MopBot,
    // Robot Land's wedding.
    /// Boombox, the bandleader: a boom box on legs who calls the dances.
    Boombox,
    /// Sprocket, the bride: a gear-shaped robot in a veil.
    Sprocket,
    /// Rivet, the groom: a riveted tin robot in a top hat.
    Rivet,
    CtrlBand,
    CtrlKenkenLevel,
    CtrlCraReset,
    CtrlIntroReset,
    CtrlTriggerKenken,
    CtrlTriggerPattern,
    CtrlTriggerBalance,
    CtrlTriggerSudoku,
    CtrlTriggerChallenge,
    /// The manipulatives bench: each visit opens the next hands-on
    /// "Show me" workspace (see `ui::concrete::BENCH`).
    CtrlManipulatives,
    CtrlToggleEncounters,
    CtrlTriggerEncounter,
    CtrlToggleQuest,
    CtrlStartQuest,
}

impl NpcKind {
    /// Stable string token used by save data, dialogue keys, and menu_target_id.
    /// Matches the legacy id strings exactly so existing saves keep working.
    pub fn as_str(self) -> &'static str {
        match self {
            NpcKind::Sage => "sage",
            NpcKind::SageLab => "sage_lab",
            NpcKind::DreamSage => "dream_sage",
            NpcKind::Mommy => "mommy",
            NpcKind::Kid1 => "kid_1",
            NpcKind::Kid2 => "kid_2",
            NpcKind::Shopkeeper => "shopkeeper",
            NpcKind::GlitchDog => "glitch_dog",
            NpcKind::GroveSpirit => "grove_spirit",
            NpcKind::Pip => "pip",
            NpcKind::Signpost => "signpost",
            NpcKind::ReefShark => "reef_shark",
            NpcKind::SeaTurtle => "sea_turtle",
            NpcKind::Dolphin => "dolphin",
            NpcKind::Crab => "crab",
            NpcKind::Jelly => "jelly",
            NpcKind::Octopus => "octopus",
            NpcKind::Clam => "clam",
            NpcKind::Anglerfish => "anglerfish",
            NpcKind::Eel => "eel",
            NpcKind::TurtleElder => "turtle_elder",
            NpcKind::HermitCrab => "hermit_crab",
            NpcKind::MoonAlien => "moon_alien",
            NpcKind::FuelBot => "fuel_bot",
            NpcKind::MarsGuardian => "mars_guardian",
            NpcKind::StarKeeper => "star_keeper",
            NpcKind::StationAlien => "station_alien",
            NpcKind::ArcadeAlien => "arcade_alien",
            NpcKind::Toaster => "toaster",
            NpcKind::SpringBot => "spring_bot",
            NpcKind::Roomba => "roomba",
            NpcKind::TinyBot => "tiny_bot",
            NpcKind::RustyBot => "rusty_bot",
            NpcKind::SockBot => "sock_bot",
            NpcKind::LampBot => "lamp_bot",
            NpcKind::HiccupBot => "hiccup_bot",
            NpcKind::FridgeBot => "fridge_bot",
            NpcKind::WashBot => "wash_bot",
            NpcKind::BellBot => "bell_bot",
            NpcKind::MopBot => "mop_bot",
            NpcKind::Boombox => "boombox",
            NpcKind::Sprocket => "sprocket",
            NpcKind::Rivet => "rivet",
            NpcKind::CtrlBand => "ctrl_band",
            NpcKind::CtrlKenkenLevel => "ctrl_kenken_level",
            NpcKind::CtrlCraReset => "ctrl_cra_reset",
            NpcKind::CtrlIntroReset => "ctrl_intro_reset",
            NpcKind::CtrlTriggerKenken => "ctrl_trigger_kenken",
            NpcKind::CtrlTriggerPattern => "ctrl_trigger_pattern",
            NpcKind::CtrlTriggerBalance => "ctrl_trigger_balance",
            NpcKind::CtrlTriggerSudoku => "ctrl_trigger_sudoku",
            NpcKind::CtrlTriggerChallenge => "ctrl_trigger_challenge",
            NpcKind::CtrlManipulatives => "ctrl_manipulatives",
            NpcKind::CtrlToggleEncounters => "ctrl_toggle_encounters",
            NpcKind::CtrlTriggerEncounter => "ctrl_trigger_encounter",
            NpcKind::CtrlToggleQuest => "ctrl_toggle_quest",
            NpcKind::CtrlStartQuest => "ctrl_start_quest",
        }
    }

    /// The counter this NPC runs, if any. The one place that decides it: the
    /// menu offers "shop" from this and opening the shop reads it back, so a
    /// new shopkeeper can't quietly open someone else's counter.
    pub fn shop(self) -> Option<robot_buddy_domain::economy::shop::ShopKind> {
        use robot_buddy_domain::economy::shop::ShopKind;
        match self {
            NpcKind::Shopkeeper => Some(ShopKind::Bolt),
            NpcKind::HermitCrab => Some(ShopKind::Hermie),
            _ => None,
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            NpcKind::Sage | NpcKind::SageLab => "Professor Gizmo",
            NpcKind::DreamSage => "???",
            NpcKind::Mommy => "Mommy",
            NpcKind::Kid1 => "Tali",
            NpcKind::Kid2 => "Noa",
            NpcKind::Shopkeeper => "Bolt the Shopkeeper",
            NpcKind::GlitchDog => "B0RK.exe",
            NpcKind::GroveSpirit => "Old Oak",
            NpcKind::Pip => "Pip",
            NpcKind::Signpost => "Old Signy",
            NpcKind::ReefShark => "Chompy",
            NpcKind::SeaTurtle => "Shelldon",
            NpcKind::Dolphin => "Echo",
            NpcKind::Crab => "Pinchy",
            NpcKind::Jelly => "Wobble",
            NpcKind::Octopus => "Inkwell",
            NpcKind::Clam => "Shelly",
            NpcKind::Anglerfish => "Glimmer",
            NpcKind::Eel => "Wiggles",
            NpcKind::TurtleElder => "Grandma Myrtle",
            NpcKind::HermitCrab => "Hermie",
            NpcKind::MoonAlien => "Zorp",
            NpcKind::FuelBot => "Tank",
            NpcKind::MarsGuardian => "Rok",
            NpcKind::StarKeeper => "Cassi",
            NpcKind::StationAlien => "Bleep",
            NpcKind::ArcadeAlien => "Blaster Bubbe",
            NpcKind::Toaster => "Toasty",
            NpcKind::SpringBot => "Clank",
            NpcKind::Roomba => "Sir Vacuums-a-Lot",
            NpcKind::TinyBot => "Beep",
            NpcKind::RustyBot => "Grandpa Gearbox",
            NpcKind::SockBot => "Sockbot",
            NpcKind::LampBot => "Lampy",
            NpcKind::HiccupBot => "Hic",
            NpcKind::FridgeBot => "Fridgey",
            NpcKind::WashBot => "Bubbles",
            NpcKind::BellBot => "Ding-Dong",
            NpcKind::MopBot => "Mopsy",
            NpcKind::Boombox => "Boombox",
            NpcKind::Sprocket => "Sprocket",
            NpcKind::Rivet => "Rivet",
            NpcKind::CtrlBand => "Band Knob",
            NpcKind::CtrlKenkenLevel => "KenKen Knob",
            NpcKind::CtrlCraReset => "CRA Reset",
            NpcKind::CtrlIntroReset => "Intro Reset",
            NpcKind::CtrlTriggerKenken => "Trigger KenKen",
            NpcKind::CtrlTriggerPattern => "Trigger Pattern",
            NpcKind::CtrlTriggerBalance => "Trigger Balance",
            NpcKind::CtrlTriggerSudoku => "Trigger Sudoku",
            NpcKind::CtrlTriggerChallenge => "Trigger Challenge",
            NpcKind::CtrlManipulatives => "Manipulatives Bench",
            NpcKind::CtrlToggleEncounters => "Encounters Flag",
            NpcKind::CtrlTriggerEncounter => "Trigger Encounter",
            NpcKind::CtrlToggleQuest => "Quest Flag",
            NpcKind::CtrlStartQuest => "Start Quest",
        }
    }

    /// Every kind, in declaration order. The single roster the string⇄kind
    /// inverse walks — add a variant and the `as_str`/`display_name` matches
    /// stop compiling until it's handled, which is the nudge to list it here.
    pub const ALL: &'static [NpcKind] = &[
        NpcKind::Sage, NpcKind::SageLab, NpcKind::DreamSage, NpcKind::Mommy,
        NpcKind::Kid1, NpcKind::Kid2, NpcKind::Shopkeeper, NpcKind::GlitchDog,
        NpcKind::GroveSpirit, NpcKind::Pip, NpcKind::Signpost,
        NpcKind::ReefShark, NpcKind::SeaTurtle, NpcKind::Dolphin, NpcKind::Crab, NpcKind::Jelly,
        NpcKind::Octopus, NpcKind::Clam, NpcKind::Anglerfish, NpcKind::Eel, NpcKind::TurtleElder,
        NpcKind::HermitCrab,
        NpcKind::MoonAlien, NpcKind::FuelBot, NpcKind::MarsGuardian, NpcKind::StarKeeper, NpcKind::StationAlien,
        NpcKind::ArcadeAlien,
        NpcKind::Toaster, NpcKind::SpringBot, NpcKind::Roomba, NpcKind::TinyBot,
        NpcKind::RustyBot, NpcKind::SockBot,
        NpcKind::LampBot, NpcKind::HiccupBot, NpcKind::FridgeBot, NpcKind::WashBot, NpcKind::BellBot, NpcKind::MopBot,
        NpcKind::Boombox, NpcKind::Sprocket, NpcKind::Rivet,
        NpcKind::CtrlBand, NpcKind::CtrlKenkenLevel,
        NpcKind::CtrlCraReset, NpcKind::CtrlIntroReset, NpcKind::CtrlTriggerKenken,
        NpcKind::CtrlTriggerPattern, NpcKind::CtrlTriggerBalance, NpcKind::CtrlTriggerSudoku,
        NpcKind::CtrlTriggerChallenge, NpcKind::CtrlManipulatives,
        NpcKind::CtrlToggleEncounters, NpcKind::CtrlTriggerEncounter,
        NpcKind::CtrlToggleQuest, NpcKind::CtrlStartQuest,
    ];

    /// Inverse of `as_str`. Resolves a stable id token back to its kind without
    /// caring which map the NPC lives on — so a buddy from any map (including a
    /// brand-new one) gets a real display name, not a raw id fallback.
    pub fn from_id(id: &str) -> Option<NpcKind> {
        NpcKind::ALL.iter().copied().find(|k| k.as_str() == id)
    }

    pub fn is_dev_control(self) -> bool {
        matches!(self,
            NpcKind::CtrlBand | NpcKind::CtrlKenkenLevel | NpcKind::CtrlCraReset
            | NpcKind::CtrlIntroReset | NpcKind::CtrlTriggerKenken
            | NpcKind::CtrlTriggerPattern | NpcKind::CtrlTriggerBalance
            | NpcKind::CtrlTriggerSudoku | NpcKind::CtrlTriggerChallenge | NpcKind::CtrlManipulatives
            | NpcKind::CtrlToggleEncounters | NpcKind::CtrlTriggerEncounter
            | NpcKind::CtrlToggleQuest | NpcKind::CtrlStartQuest)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SpriteType {
    Mommy,
    Sage,
    Shopkeeper,
    Dog,
    Kid1,
    Kid2,
    OldOak,
    Shark,
    SeaTurtle,
    Dolphin,
    Crab,
    Jellyfish,
    Octopus,
    Clam,
    HermitShell,
    Anglerfish,
    Eel,
    AlienGreen,
    AlienRed,
    FuelDepot,
    StarTerminal,
    Signpost,
    Toaster,
    SpringBot,
    Roomba,
    TinyBot,
    RustyBot,
    SockBot,
    LampBot,
    HiccupBot,
    FridgeBot,
    WashBot,
    BellBot,
    MopBot,
    Boombox,
    Sprocket,
    Rivet,
}

impl SpriteType {
    /// Every sprite, so tests can sweep the lot. Add a variant and the
    /// `swag_fit` match stops compiling until it's handled — this list is the
    /// nudge to check the new body's anchors too.
    pub const ALL: &'static [SpriteType] = &[
        SpriteType::Mommy, SpriteType::Sage, SpriteType::Shopkeeper, SpriteType::Dog,
        SpriteType::Kid1, SpriteType::Kid2, SpriteType::OldOak,
        SpriteType::Shark, SpriteType::SeaTurtle, SpriteType::Dolphin, SpriteType::Crab,
        SpriteType::Jellyfish, SpriteType::Octopus, SpriteType::Clam, SpriteType::HermitShell,
        SpriteType::Anglerfish, SpriteType::Eel,
        SpriteType::AlienGreen, SpriteType::AlienRed, SpriteType::FuelDepot,
        SpriteType::StarTerminal, SpriteType::Signpost,
        SpriteType::Toaster, SpriteType::SpringBot, SpriteType::Roomba,
        SpriteType::TinyBot, SpriteType::RustyBot, SpriteType::SockBot,
        SpriteType::LampBot, SpriteType::HiccupBot, SpriteType::FridgeBot, SpriteType::WashBot, SpriteType::BellBot, SpriteType::MopBot,
        SpriteType::Boombox, SpriteType::Sprocket, SpriteType::Rivet,
    ];

    /// Where this body's head, collar and ground line sit, so a piece of swag
    /// lands on the wearer instead of near them. Measured off the sprite
    /// functions themselves — see `sprites::swag`.
    pub fn swag_fit(self) -> sprites::swag::SwagFit {
        use sprites::swag::SwagFit;
        match self {
            SpriteType::Shark | SpriteType::Dolphin => SwagFit::SWIMMER,
            SpriteType::SeaTurtle => SwagFit::TURTLE,
            SpriteType::Octopus => SwagFit::OCTOPUS,
            SpriteType::Anglerfish | SpriteType::Eel => SwagFit::DEEP_FISH,
            SpriteType::Jellyfish => SwagFit::JELLY,
            SpriteType::Crab => SwagFit::CRAB,
            SpriteType::Clam => SwagFit::CLAM,
            SpriteType::HermitShell => SwagFit::HERMIT,
            // A robot vacuum is all floor and no head.
            SpriteType::Roomba => SwagFit::ROOMBA,
            SpriteType::TinyBot => SwagFit::CRAB,
            // Everyone else stands upright in the tile like the kid does.
            _ => SwagFit::KID,
        }
    }
}

/// Manhattan radius an NPC may wander away from its home tile. Keeps wanderers
/// from drifting across the whole map; small enough that the player can find
/// them reliably.
pub const WANDER_RADIUS: i32 = 3;
pub const WANDER_COOLDOWN_MIN: f32 = 1.5;
pub const WANDER_COOLDOWN_MAX: f32 = 3.0;

/// Roll a tethered wander intent. Returns `Stay` if `moving` is true, the
/// cooldown is still warm, the random direction would go off-grid, or it
/// would exceed `radius` from `home`. When it returns `Move`, also returns
/// the matching facing direction so the caller can update the entity's
/// sprite (we always set facing even on blocked rolls — feels alive).
///
/// Shared by stationary-roster NPCs (via `Npc::next_intent`) and by parked
/// Sparky idling near Professor Gizmo. The two only differ in where their
/// cooldown and entity live; the dice-roll itself is identical.
pub fn next_wander_intent(
    at: (usize, usize),
    moving: bool,
    home: (usize, usize),
    radius: i32,
    cooldown: &mut f32,
    dt: f32,
    rng: &mut SmallRng,
) -> (MoveIntent, Option<Dir>) {
    if moving { return (MoveIntent::Stay, None); }
    *cooldown -= dt;
    if *cooldown > 0.0 { return (MoveIntent::Stay, None); }
    *cooldown = WANDER_COOLDOWN_MIN
        + rng.gen::<f32>() * (WANDER_COOLDOWN_MAX - WANDER_COOLDOWN_MIN);

    let dirs = [Direction::Up, Direction::Down, Direction::Left, Direction::Right];
    let dir = dirs[rng.gen_range(0..4)];
    let (dx, dy) = dir.delta();
    let nx = at.0 as i32 + dx;
    let ny = at.1 as i32 + dy;
    if nx < 0 || ny < 0 { return (MoveIntent::Stay, None); }

    if (nx - home.0 as i32).abs() > radius || (ny - home.1 as i32).abs() > radius {
        return (MoveIntent::Stay, None);
    }

    let face = match dir {
        Direction::Up => Dir::Up,
        Direction::Down => Dir::Down,
        Direction::Left => Dir::Left,
        Direction::Right => Dir::Right,
    };
    (MoveIntent::Move(dir), Some(face))
}

#[derive(Clone)]
pub struct Npc {
    pub kind: NpcKind,
    pub entity: Entity,
    pub sprite: SpriteType,
    pub can_receive_gifts: bool,
    pub never_challenge: bool,
    pub is_puzzler: bool,
    /// If true, this NPC emits random `Move` intents on a cooldown. The
    /// resolver decides whether each move actually happens; blocked moves
    /// turn into a Stay for that frame.
    pub wanders: bool,
    /// Map this NPC belongs to. When the player gives them a dum dum they
    /// detach from their map roster and follow; when swapped out, they go
    /// home — back to (`home_tx`, `home_ty`) on `home_map`.
    pub home_map: &'static str,
    pub home_tx: usize,
    pub home_ty: usize,
    /// Time until the next wander attempt. Counts down only while stationary.
    pub wander_cooldown: f32,
    /// `Some` while this NPC is the player's companion follower. Wander and
    /// stationary behaviors yield to the path queue when this is set.
    pub pathing: Option<Pathing>,
    /// True while this NPC is a *closed* gate blocking a passage. Interacting
    /// forces a challenge; solving it clears `gate` (the guardian steps aside
    /// and becomes pushable). A reusable hazard any map can drop in a chokepoint.
    pub gate: bool,
    /// Stable id for a gate guardian, used to persist "this gate is solved"
    /// across saves. `Some` only for gate NPCs.
    pub gate_id: Option<&'static str>,
    /// True for a fuel depot: interacting always poses a puzzle that, when
    /// solved, refills the rocket's fuel. Like `gate`, it short-circuits the
    /// normal interaction menu.
    pub refuel: bool,
    /// True for the NPC who runs a dive shaft (Inkwell). Interacting opens the
    /// descent minigame instead of the normal menu — she IS the way down.
    pub dive: bool,
    /// True for the arcade operator: interacting launches the number-bond space
    /// shooter (`GameState::Shooter`) directly, short-circuiting the normal
    /// interaction menu. Like `gate`/`refuel`, a reusable minigame-launch hook.
    pub launch_shooter: bool,
    /// Runs Pearl Hop: talking to her opens the slingshot minigame (Shelly).
    pub pearl_hop: bool,
    /// Runs the Sock Shop (Sockbot): "Talk" opens it.
    pub sock_shop: bool,
    /// At the wedding (Boombox, the bride, the groom): "Talk" opens the dance.
    pub wedding: bool,
    /// True while this NPC is strolling back to its home tile after being
    /// swapped out as the player's buddy (on the same map). It walks a
    /// precomputed route stored in `pathing` via `next_route_intent`; when the
    /// route runs out it clears this flag and resumes wander/stationary life.
    pub homing: bool,
    /// True for a swapped-out buddy whose home is on *another* map: it walks
    /// (via `homing`) toward the nearest exit portal, and gets whisked offstage
    /// to its real home the moment it leaves the screen or reaches the doorway —
    /// so it heads out a door rather than blinking away on the spot.
    pub leaving_map: bool,
}

impl Npc {
    pub fn name(&self) -> &'static str { self.kind.display_name() }
    pub fn id_str(&self) -> &'static str { self.kind.as_str() }

    /// Pixel-level interpolation. No movement decisions here -- those go
    /// through `next_intent` and the resolver. Returns true on the frame the
    /// NPC's pixel position catches up to its tile target — game.rs uses that
    /// signal to fire portal teleports without re-triggering on subsequent
    /// frames the NPC sits on the same tile.
    pub fn animate(&mut self, dt: f32) -> bool {
        self.entity.move_toward_target(dt)
    }

    /// True if the player has chosen this NPC as their travel companion. A
    /// companion ignores wander/stationary behavior and follows the player's
    /// path queue instead — see `next_follower_intent`.
    pub fn is_following(&self) -> bool { self.pathing.is_some() && !self.homing }

    /// Some sea buddies are mounts, not trailing followers: while one is the
    /// buddy the kid rides it, so it locks onto the player's tile each frame
    /// instead of retracing a path queue. See the rideable handling in game.rs.
    pub fn is_rideable(&self) -> bool {
        matches!(self.kind, NpcKind::ReefShark | NpcKind::Dolphin)
    }

    /// Vertical offset for the rider sitting on this mount, including the
    /// mount's own swim-bob so kid and buddy move as one body. Only meaningful
    /// when `is_rideable()`.
    pub fn rider_offset(&self, time: f32) -> f32 {
        match self.sprite {
            // Echo arcs harder than Chompy and rides a little lower.
            SpriteType::Dolphin => -12.0 + (time * 2.0).sin() * 3.0,
            _ => -14.0 + (time * 1.5).sin() * 1.5,
        }
    }

    /// Mark this NPC as the player's companion. The path queue starts empty —
    /// it fills as the player moves. Idempotent.
    pub fn start_following(&mut self) {
        if self.pathing.is_none() {
            self.pathing = Some(Pathing::new());
        }
    }

    /// Drop the follower role. After this the NPC resumes its normal wander or
    /// stationary behavior, anchored to whatever tile it's standing on.
    pub fn stop_following(&mut self) { self.pathing = None; }

    /// Snap this NPC back to its home tile and clear any follower state.
    /// Used when a companion is swapped out — the caller still has to decide
    /// which bucket (current map roster vs `npcs_offstage`) to place them in.
    /// Pure transformation on the NPC's own state.
    pub fn reset_to_home(&mut self) {
        self.stop_following();
        self.entity.tile_x = self.home_tx;
        self.entity.tile_y = self.home_ty;
        self.entity.x = self.home_tx as f32 * crate::tilemap::TILE_SIZE;
        self.entity.y = self.home_ty as f32 * crate::tilemap::TILE_SIZE;
        self.entity.target_x = self.entity.x;
        self.entity.target_y = self.entity.y;
        self.entity.moving = false;
        self.wander_cooldown = 0.0;
    }

    /// Ask the path queue what the follower wants to do this frame. Caller
    /// must clear `pathing` first if the NPC isn't following.
    pub fn next_follower_intent(&mut self, player_tx: usize, player_ty: usize) -> MoveIntent {
        let p = self.pathing.as_mut().expect("next_follower_intent on non-follower NPC");
        let d = p.next_intent(
            (self.entity.tile_x, self.entity.tile_y),
            self.entity.moving,
            (player_tx, player_ty),
        );
        if let Some(face) = d.face { self.entity.dir = face; }
        d.intent
    }

    /// Called when the resolver grants this follower's move so the path
    /// queue advances. No-op when not following.
    pub fn on_follower_move_granted(&mut self) {
        if let Some(p) = self.pathing.as_mut() {
            p.on_move_granted();
        }
    }

    /// Begin strolling back home along a precomputed `route` (tiles from the
    /// NPC's current position up to and including the home tile). The NPC stays
    /// exactly where it is and walks the route; an empty route just clears any
    /// follower state and leaves it put. See `homing`.
    pub fn start_homing(&mut self, route: Vec<(usize, usize)>) {
        if route.is_empty() {
            self.homing = false;
            self.pathing = None;
            return;
        }
        let mut p = Pathing::new();
        for tile in route {
            p.record_player_pos(tile.0, tile.1);
        }
        self.pathing = Some(p);
        self.homing = true;
    }

    /// One frame of homing movement. When the route is spent, drops the homing
    /// state (resuming normal wander/stationary behavior) and stays put. Caller
    /// must only invoke this while `homing` is true.
    pub fn next_homing_intent(&mut self) -> MoveIntent {
        let spent = self.pathing.as_ref().map(|p| p.is_empty()).unwrap_or(true);
        if spent {
            self.homing = false;
            self.pathing = None;
            // Settle before the first wander roll so it doesn't twitch on arrival.
            self.wander_cooldown = WANDER_COOLDOWN_MIN;
            return MoveIntent::Stay;
        }
        let p = self.pathing.as_mut().expect("next_homing_intent with no route");
        let d = p.next_route_intent((self.entity.tile_x, self.entity.tile_y), self.entity.moving);
        if let Some(f) = d.face { self.entity.dir = f; }
        d.intent
    }

    /// Decide what this NPC wants to do this frame.
    ///
    /// Stationary, non-wandering NPCs always Stay. Wanderers tick down a
    /// cooldown; when it expires, they roll a random direction. The resolver
    /// (run after this) decides whether the move actually happens; blocks
    /// just mean the NPC stays put and rolls again on the next cooldown.
    ///
    /// Sets `entity.dir` to face the rolled direction so the NPC visibly
    /// "looks where it's going" even if the move ends up blocked.
    pub fn next_intent(&mut self, dt: f32, rng: &mut SmallRng) -> MoveIntent {
        if !self.wanders { return MoveIntent::Stay; }
        let (intent, face) = next_wander_intent(
            (self.entity.tile_x, self.entity.tile_y),
            self.entity.moving,
            (self.home_tx, self.home_ty),
            WANDER_RADIUS,
            &mut self.wander_cooldown,
            dt, rng,
        );
        if let Some(f) = face { self.entity.dir = f; }
        intent
    }

    /// Builder: mark this NPC as a wanderer. Sets the initial cooldown so
    /// wanderers don't all twitch on frame 1.
    pub fn wandering(mut self) -> Self {
        self.wanders = true;
        self.wander_cooldown = WANDER_COOLDOWN_MIN;
        self
    }

    /// Builder: mark this NPC as a closed gate guardian with a stable id.
    /// Blocks its tile until the player solves its puzzle.
    pub fn gating(mut self, id: &'static str) -> Self {
        self.gate = true;
        self.gate_id = Some(id);
        self
    }

    /// Builder: mark this NPC as a fuel depot — interacting refuels the rocket
    /// after a puzzle.
    pub fn refueling(mut self) -> Self {
        self.refuel = true;
        self
    }

    /// Builder: mark this NPC as the keeper of a dive shaft — interacting
    /// opens the descent instead of the normal menu.
    pub fn diving(mut self) -> Self {
        self.dive = true;
        self
    }

    /// Builder: mark this NPC as the arcade operator — interacting launches the
    /// number-bond space shooter instead of opening the normal menu.
    pub fn launching_shooter(mut self) -> Self {
        self.launch_shooter = true;
        self
    }

    /// Builder: this NPC runs Pearl Hop — "Talk" opens the minigame. She
    /// keeps the rest of her menu (gifts, swag), so she's still a buddy.
    pub fn hopping(mut self) -> Self {
        self.pearl_hop = true;
        self
    }

    /// Builder: this NPC runs the Sock Shop — "Talk" opens it.
    pub fn sock_shop(mut self) -> Self {
        self.sock_shop = true;
        self
    }

    /// Builder: this NPC is at the wedding — "Talk" opens the dance.
    pub fn wedding(mut self) -> Self {
        self.wedding = true;
        self
    }

    /// Hosts a minigame (Inkwell's dive, Shelly's Pearl Hop) — the world draws
    /// an attract beacon over them so a kid can see there's a game here.
    pub fn hosts_minigame(&self) -> Option<crate::sprites::attract::Beacon> {
        use crate::sprites::attract::Beacon;
        if self.pearl_hop {
            Some(Beacon::Pearl)
        } else if self.sock_shop {
            Some(Beacon::Sock)
        } else if self.wedding && self.kind == NpcKind::Boombox {
            // One beacon for the wedding: on the bandleader.
            Some(Beacon::Dance)
        } else if self.dive {
            Some(Beacon::Dive)
        } else {
            None
        }
    }

    /// This NPC's body for `sprites::dressed` — the gate shark naps until
    /// his puzzle is solved.
    pub fn body(&self) -> crate::sprites::dressed::Body {
        crate::sprites::dressed::Body::Npc { sprite: self.sprite, asleep: self.gate }
    }
}

impl SpriteType {
    /// Paint this sprite anywhere. `asleep` only means anything to the gate
    /// shark (he naps until his puzzle is solved); everyone else ignores it.
    pub fn draw_sprite(self, x: f32, y: f32, dir: Dir, time: f32, asleep: bool) {
        match self {
            SpriteType::Mommy => sprites::npcs::draw_mommy(x, y, time),
            SpriteType::Sage => sprites::npcs::draw_sage(x, y, time),
            SpriteType::Shopkeeper => sprites::npcs::draw_shopkeeper(x, y, time),
            SpriteType::Dog => sprites::npcs::draw_dog(x, y, time),
            SpriteType::Kid1 => sprites::npcs::draw_kid(x, y,
                Color::from_rgba(255, 112, 67, 255),  // orange hair
                Color::from_rgba(253, 216, 53, 255),   // yellow shirt
                true, time),
            SpriteType::Kid2 => sprites::npcs::draw_kid(x, y,
                Color::from_rgba(109, 76, 65, 255),    // brown hair
                Color::from_rgba(102, 187, 106, 255),  // green shirt
                false, time),
            SpriteType::OldOak => sprites::npcs::draw_old_oak(x, y, time),
            // A gate shark naps (eyes shut) until its puzzle is solved; once
            // satisfied (`gate` cleared) it wakes up and grins.
            SpriteType::Shark => sprites::npcs::draw_shark(x, y, dir, time, asleep),
            SpriteType::SeaTurtle => sprites::npcs::draw_sea_turtle(x, y, time),
            SpriteType::Dolphin => sprites::npcs::draw_dolphin(x, y, dir, time),
            SpriteType::Crab => sprites::npcs::draw_crab(x, y, time),
            SpriteType::Jellyfish => sprites::npcs::draw_jellyfish(x, y, time),
            SpriteType::Octopus => sprites::npcs::draw_octopus(x, y, time),
            SpriteType::Clam => sprites::npcs::draw_clam(x, y, time),
            SpriteType::HermitShell => sprites::npcs::draw_hermit_crab(x, y, dir, time),
            SpriteType::Anglerfish => sprites::npcs::draw_anglerfish(x, y, dir, time),
            SpriteType::Eel => sprites::npcs::draw_eel(x, y, dir, time),
            SpriteType::AlienGreen => sprites::npcs::draw_alien(x, y, time,
                Color::from_rgba(124, 207, 120, 255)),
            SpriteType::AlienRed => sprites::npcs::draw_alien(x, y, time,
                Color::from_rgba(229, 130, 110, 255)),
            SpriteType::FuelDepot => sprites::npcs::draw_fuel_depot(x, y, time),
            SpriteType::StarTerminal => sprites::npcs::draw_star_terminal(x, y, time),
            SpriteType::Signpost => sprites::npcs::draw_signpost(x, y, time),
            SpriteType::Toaster => sprites::robots::draw_toaster(x, y, time),
            SpriteType::SpringBot => sprites::robots::draw_spring_bot(x, y, time),
            SpriteType::Roomba => sprites::robots::draw_roomba(x, y, dir, time),
            SpriteType::TinyBot => sprites::robots::draw_tiny_bot(x, y, time),
            SpriteType::RustyBot => sprites::robots::draw_rusty_bot(x, y, time),
            SpriteType::SockBot => sprites::robots::draw_sock_bot(x, y, time),
            SpriteType::LampBot => sprites::robots::draw_lamp_bot(x, y, time),
            SpriteType::HiccupBot => sprites::robots::draw_hiccup_bot(x, y, time),
            SpriteType::FridgeBot => sprites::robots::draw_fridge_bot(x, y, time),
            SpriteType::WashBot => sprites::robots::draw_wash_bot(x, y, time),
            SpriteType::BellBot => sprites::robots::draw_bell_bot(x, y, time),
            SpriteType::MopBot => sprites::robots::draw_mop_bot(x, y, time),
            SpriteType::Boombox => sprites::robots::draw_boombox(x, y, time),
            SpriteType::Sprocket => sprites::robots::draw_sprocket(x, y, time),
            SpriteType::Rivet => sprites::robots::draw_rivet(x, y, time),
        }
    }
}

/// Constructor helper -- keeps the per-map NPC tables tidy. Stationary by
/// default; chain `.wandering()` to opt in. `home_map` is the map id this
/// roster belongs to; passed by `npcs_for_map` so swapped-out companions
/// can find their way home.
fn npc(home_map: &'static str, kind: NpcKind, tx: usize, ty: usize, sprite: SpriteType,
       can_receive_gifts: bool, never_challenge: bool, is_puzzler: bool) -> Npc {
    Npc {
        kind,
        entity: Entity::new(tx, ty),
        sprite,
        can_receive_gifts,
        never_challenge,
        is_puzzler,
        wanders: false,
        home_map,
        home_tx: tx,
        home_ty: ty,
        wander_cooldown: 0.0,
        pathing: None,
        gate: false,
        gate_id: None,
        refuel: false,
        dive: false,
        launch_shooter: false,
        pearl_hop: false,
        sock_shop: false,
        wedding: false,
        homing: false,
        leaving_map: false,
    }
}

pub fn npcs_for_map(map_id: &'static str) -> Vec<Npc> {
    use NpcKind::*;
    use SpriteType as S;
    let n = |kind, tx, ty, sprite, can_gift, no_challenge, puzzler|
        npc(map_id, kind, tx, ty, sprite, can_gift, no_challenge, puzzler);
    match map_id {
        "overworld" => vec![
            n(Sage, 12, 12, S::Sage, true, false, true),
            // The signpost by the main house. Stationary scenery until you gift
            // it a Dum Dum — then it pulls itself out of the ground and tags
            // along like any other buddy. Never challenges; it's just a sign.
            n(Signpost, 5, 12, S::Signpost, true, true, false),
        ],
        "home" => vec![
            n(Mommy, 3, 3, S::Mommy, true, false, false),
            n(Kid1,  6, 5, S::Kid1,  true, true,  false).wandering(),
            n(Kid2,  8, 5, S::Kid2,  true, true,  false).wandering(),
        ],
        "lab" => vec![
            n(SageLab, 5, 3, S::Sage, true, false, true),
        ],
        "shop" => vec![
            n(Shopkeeper, 5, 2, S::Shopkeeper, true, false, false),
        ],
        "dream" => vec![
            n(DreamSage, 15, 8, S::Sage, false, false, false),
        ],
        "doghouse" => vec![
            n(GlitchDog, 7, 5, S::Dog, true, false, false),
        ],
        "grove" => vec![
            n(GroveSpirit, 6, 4, S::OldOak, true, false, false),
        ],
        // Dev-tier validation area, reachable from the dev map. Pip is a
        // wandering, gift-eligible critter whose only home is here — used to
        // prove the portal / wander / companion-swap systems work against a
        // freshly added map with no special-casing.
        "annex" => vec![
            n(Pip, 4, 3, S::Kid2, true, true, false).wandering(),
        ],
        // Coral reef. Chompy the shark naps in the one gap of the coral wall —
        // a gate guardian; solve his puzzle and he drifts aside. The rest are
        // friendly ambient sea folk in the lower lagoon and treasure cove.
        // Every reef critter is a potential buddy — gift any of them a Dum Dum
        // to recruit them. Chompy only opens up (literally) once his gate puzzle
        // is solved; after that he's giftable like the rest.
        "reef" => vec![
            n(ReefShark, 8, 5, S::Shark,     true, true,  false).gating("reef_gate_1"),
            n(SeaTurtle, 4, 7, S::SeaTurtle, true, false, false).wandering(),
            n(Dolphin,  11, 8, S::Dolphin,   true, false, false).wandering(),
            n(Crab,      3, 9, S::Crab,      true, true,  false).wandering(),
            n(Jelly,     5, 2, S::Jellyfish, true, true,  false).wandering(),
            // Shelly stays put on her perch — talk to her for Pearl Hop.
            n(Clam,      3, 13, S::Clam,     true, true,  false).hopping(),
            // Inkwell runs the dive shaft on the east edge — ask her for a
            // dive and the descent minigame opens. Still a giftable buddy.
            n(Octopus,  36, 7, S::Octopus,   true, true,  false).diving(),
        ],
        // The trench — deeper and stranger: Glimmer lights the pearl basin,
        // Wiggles winds around the east pocket, a jelly drifts the ledge, and
        // the trench's own Shelly runs a Pearl Hop whose pearls are worth double.
        "trench" => vec![
            n(Jelly,      16, 3, S::Jellyfish, true, true,  false).wandering(),
            n(Anglerfish, 10, 10, S::Anglerfish, true, false, false).wandering(),
            n(Eel,        22, 8, S::Eel,       true, true,  false).wandering(),
            n(Clam,       2, 8, S::Clam,       true, true,  false).hopping(),
            // Hermie's deep stall, tucked in the walled east pocket — you have
            // to find your way round the rock spur to spend a pearl. Never
            // challenges; he's a shopkeeper, not a puzzler.
            n(HermitCrab, 22, 6, S::HermitShell, true, true, false),
        ],
        // Myrtle's shell cottage, inside the reef village.
        "cove_home" => vec![
            n(TurtleElder, 3, 3, S::SeaTurtle, true, true, false),
        ],
        // Orbital hub — Tank the fuel droid tops up the rocket (solve to refuel).
        "space_hub" => vec![
            n(FuelBot, 12, 9, S::FuelDepot, false, true, false).refueling(),
        ],
        // The Moon — Zorp, a giftable green pal who bounces around the craters.
        "moon" => vec![
            n(MoonAlien, 3, 4, S::AlienGreen, true, false, false).wandering(),
        ],
        // Red Planet — Rok guards the only gap in the rock wall; solving his
        // navigation puzzle waves the rocket-kid through to the treasure.
        "mars" => vec![
            n(MarsGuardian, 5, 4, S::AlienRed, true, true, false).gating("mars_gate_1"),
        ],
        // Asteroid Base — Cassi runs the star-chart (pattern) console; Bleep is
        // a giftable station buddy.
        "asteroid_base" => vec![
            n(StarKeeper,   6, 4, S::StarTerminal, true, false, true),
            n(StationAlien, 9, 5, S::AlienGreen,   true, true,  false).wandering(),
        ],
        // The Goyish Map — Blaster Bubbe runs the arcade cabinet. Walk up and
        // interact to launch the number-bond space shooter. She stays put (she
        // IS the cabinet), so she's never giftable and never challenges.
        "goyish_map" => vec![
            n(ArcadeAlien, 6, 3, S::AlienRed, false, true, false).launching_shooter(),
        ],
        // Robot Land — every robot is a giftable buddy. Toasty and Grandpa
        // Gearbox stay put (one is plugged in, one is having a sit); the rest
        // potter about the factory floor.
        "robot_land" => vec![
            n(Toaster,   9, 6,   S::Toaster,   true, false, false),
            n(SpringBot, 17, 11, S::SpringBot, true, false, false).wandering(),
            n(Roomba,    15, 14, S::Roomba,    true, true,  false).wandering(),
            n(TinyBot,   23, 7,  S::TinyBot,   true, false, false).wandering(),
            n(RustyBot,  7, 16,  S::RustyBot,  true, false, false),
            n(SockBot,   21, 16, S::SockBot,   true, false, false).sock_shop(),
            // The wedding, on the dance floor in the east plaza: the couple
            // under their arch, Boombox's band beside them. Everyone stays put
            // (it's their wedding).
            n(Sprocket,  29, 15, S::Sprocket,  true, true,  false).wedding(),
            n(Rivet,     31, 15, S::Rivet,     true, true,  false).wedding(),
            n(Boombox,   36, 17, S::Boombox,   true, true,  false).wedding(),
        ],
        // The houses on Robot Land's village street, two robots in each.
        "bot_house_lamp" => vec![
            n(LampBot,   2, 2, S::LampBot,   true, false, false),
            n(HiccupBot, 6, 3, S::HiccupBot, true, false, false).wandering(),
        ],
        "bot_house_kitchen" => vec![
            n(FridgeBot, 7, 1, S::FridgeBot, true, false, false),
            n(WashBot,   2, 3, S::WashBot,   true, false, false),
        ],
        "bot_house_bell" => vec![
            n(BellBot, 2, 2, S::BellBot, true, false, false),
            n(MopBot,  6, 4, S::MopBot,  true, false, false).wandering(),
        ],
        "control" => vec![
            // Dev knob bay -- each NPC is one control. game.rs intercepts dev-control
            // kinds before the normal interaction flow and applies the effect.
            n(CtrlBand,             2,  2, S::Sage,       false, true, false),
            n(CtrlKenkenLevel,      5,  2, S::Shopkeeper, false, true, false),
            n(CtrlCraReset,         8,  2, S::OldOak,     false, true, false),
            n(CtrlIntroReset,      10,  2, S::Dog,        false, true, false),
            n(CtrlTriggerKenken,    3,  5, S::Kid1,       false, true, false),
            n(CtrlTriggerPattern,   5,  5, S::Sage,       false, true, false),
            n(CtrlTriggerBalance,   6,  5, S::OldOak,     false, true, false),
            n(CtrlTriggerSudoku,    7,  5, S::Kid1,       false, true, false),
            n(CtrlToggleEncounters, 2,  7, S::Dog,        false, true, false),
            n(CtrlTriggerEncounter, 4,  7, S::Sage,       false, true, false),
            n(CtrlToggleQuest,      10, 5, S::OldOak,     false, true, false),
            n(CtrlStartQuest,       10, 7, S::Sage,       false, true, false),
            n(CtrlTriggerChallenge, 8,  5, S::Kid2,       false, true, false),
            n(CtrlManipulatives,    6,  3, S::Kid1,       false, true, false),
        ],
        "dev" => vec![
            // Sprite gallery -- one of each NPC, lined up. Natural talk = TTS test.
            // Sage flagged as puzzler so dev/test flows can deterministically open a KenKen.
            n(Mommy,       2, 3, S::Mommy,      false, true, false),
            n(Sage,        4, 3, S::Sage,       false, true, true),
            n(Shopkeeper,  6, 3, S::Shopkeeper, false, true, false),
            n(Kid1,        8, 3, S::Kid1,       false, true, false),
            n(Kid2,       10, 3, S::Kid2,       false, true, false),
            n(GlitchDog,  12, 3, S::Dog,        false, true, false),
            n(GroveSpirit,13, 3, S::OldOak,     false, true, false),
        ],
        _ => vec![],
    }
}

/// Walk an NPC arriving at `(target_x, target_y)` to the closest non-blocking
/// tile. `is_solid` reports terrain walls; `is_occupied` reports player /
/// Sparky / other NPCs already on the destination map. Used after a portal
/// transfer so a teleporting NPC never lands on top of the player or another
/// entity. Falls back to the original target if nothing nearby is free.
pub fn find_npc_spawn_spot<S, O>(
    target_x: usize,
    target_y: usize,
    map_w: usize,
    map_h: usize,
    is_solid: S,
    is_occupied: O,
) -> (usize, usize)
where
    S: Fn(usize, usize) -> bool,
    O: Fn(usize, usize) -> bool,
{
    let blocked = |x: usize, y: usize| -> bool {
        x >= map_w || y >= map_h || is_solid(x, y) || is_occupied(x, y)
    };
    if !blocked(target_x, target_y) { return (target_x, target_y); }
    // Spiral outwards in Manhattan rings up to radius 5. Past that we just
    // give up and stack on the target — the wander step will naturally
    // de-stack on the next frame because tiles only carry one NPC.
    for radius in 1..=5_i32 {
        for dx in -radius..=radius {
            for dy in -radius..=radius {
                if dx.abs() + dy.abs() != radius { continue; }
                let nx = target_x as i32 + dx;
                let ny = target_y as i32 + dy;
                if nx < 0 || ny < 0 { continue; }
                let (nx, ny) = (nx as usize, ny as usize);
                if blocked(nx, ny) { continue; }
                return (nx, ny);
            }
        }
    }
    (target_x, target_y)
}

/// Check if the player is facing an NPC and return it
pub fn get_interact_target(
    player_tx: usize, player_ty: usize, dir: sprites::Dir, npcs: &[Npc],
) -> Option<&Npc> {
    let (tx, ty) = facing_tile(player_tx, player_ty, dir)?;
    npcs.iter().find(|n| n.entity.tile_x == tx && n.entity.tile_y == ty)
}

/// Same as `get_interact_target`, but also considers the player's companion
/// (which doesn't live in the map roster). The companion takes priority — when
/// it's standing on the facing tile, it answers; otherwise we fall back to the
/// roster lookup.
pub fn get_interact_target_with_companion<'a>(
    player_tx: usize, player_ty: usize, dir: sprites::Dir,
    npcs: &'a [Npc], companion: Option<&'a Npc>,
) -> Option<&'a Npc> {
    let (tx, ty) = facing_tile(player_tx, player_ty, dir)?;
    if let Some(c) = companion {
        if c.entity.tile_x == tx && c.entity.tile_y == ty {
            return Some(c);
        }
    }
    npcs.iter().find(|n| n.entity.tile_x == tx && n.entity.tile_y == ty)
}

fn facing_tile(player_tx: usize, player_ty: usize, dir: sprites::Dir) -> Option<(usize, usize)> {
    let (tx, ty) = match dir {
        sprites::Dir::Up    => (player_tx as i32, player_ty as i32 - 1),
        sprites::Dir::Down  => (player_tx as i32, player_ty as i32 + 1),
        sprites::Dir::Left  => (player_tx as i32 - 1, player_ty as i32),
        sprites::Dir::Right => (player_tx as i32 + 1, player_ty as i32),
    };
    if tx < 0 || ty < 0 { None } else { Some((tx as usize, ty as usize)) }
}

/// Check if facing Sparky (the robot)
pub fn is_facing_sparky(
    player_tx: usize, player_ty: usize, dir: sprites::Dir,
    sparky_tx: usize, sparky_ty: usize,
) -> bool {
    let (tx, ty) = match dir {
        sprites::Dir::Up => (player_tx as i32, player_ty as i32 - 1),
        sprites::Dir::Down => (player_tx as i32, player_ty as i32 + 1),
        sprites::Dir::Left => (player_tx as i32 - 1, player_ty as i32),
        sprites::Dir::Right => (player_tx as i32 + 1, player_ty as i32),
    };
    tx >= 0 && ty >= 0 && tx as usize == sparky_tx && ty as usize == sparky_ty
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_npc(home_map: &'static str, kind: NpcKind, tx: usize, ty: usize) -> Npc {
        npc(home_map, kind, tx, ty, SpriteType::Mommy, true, false, false)
    }

    #[test]
    fn start_following_installs_pathing() {
        let mut n = test_npc("home", NpcKind::Mommy, 3, 3);
        assert!(!n.is_following());
        n.start_following();
        assert!(n.is_following());
    }

    #[test]
    fn start_following_is_idempotent() {
        let mut n = test_npc("home", NpcKind::Mommy, 3, 3);
        n.start_following();
        // Seed a tile so we can tell if the queue got reset.
        n.pathing.as_mut().unwrap().record_player_pos(5, 5);
        n.start_following();
        assert!(!n.pathing.as_ref().unwrap().is_empty(),
            "second start_following should preserve the queue, not reset it");
    }

    #[test]
    fn reset_to_home_snaps_position_and_clears_following() {
        let mut n = test_npc("home", NpcKind::Mommy, 3, 3);
        n.entity.tile_x = 10;
        n.entity.tile_y = 10;
        n.entity.x = 480.0;
        n.entity.y = 480.0;
        n.start_following();

        n.reset_to_home();

        assert_eq!((n.entity.tile_x, n.entity.tile_y), (3, 3));
        assert_eq!(n.entity.x, 3.0 * crate::tilemap::TILE_SIZE);
        assert_eq!(n.entity.y, 3.0 * crate::tilemap::TILE_SIZE);
        assert!(!n.is_following());
        assert!(!n.entity.moving);
    }

    #[test]
    fn home_map_survives_a_round_trip_through_following() {
        let mut n = test_npc("home", NpcKind::Mommy, 3, 3);
        assert_eq!(n.home_map, "home");
        n.entity.tile_x = 5;
        n.entity.tile_y = 5;
        n.start_following();
        n.reset_to_home();
        assert_eq!(n.home_map, "home",
            "swap-out must not lose the NPC's home map — it's how they find their way back");
    }
}
