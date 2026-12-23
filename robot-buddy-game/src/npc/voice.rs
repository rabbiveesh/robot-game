//! How each buddy talks. Scene lines (stepping into a secret map, a fuel or
//! toll nudge, finding a chest, joining and leaving) are spoken by whoever is
//! tagging along, so they can't be written in Sparky's words: a shark doesn't
//! say "BEEP BOOP", and only Sparky calls the kid "boss".
//!
//! Each buddy has a small [`Voice`] card: what kind of body they have, what
//! they call the kid, and the noise they make when they're excited or
//! surprised. The scene lines in [`Say`] are templates filled in from that
//! card, so every buddy sounds like themselves without anyone writing a line
//! per buddy. Where one buddy deserves something of their own (Old Oak in the
//! grove, B0RK.exe in the doghouse), [`Say`] checks for that first.
//!
//! [`voice`] names every character with no catch-all, like the music's
//! `buddy_style`, so a new character doesn't compile until someone decides
//! how they talk.

use super::{Buddy, NpcKind};

/// What a buddy is made of, which decides the body words in their lines
/// ("my circuits" vs "my fins").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    /// Sparky and every robot: circuits, displays, rust.
    Robot,
    /// Reef and trench creatures: fins, and the water is home.
    Sea,
    /// People and land critters.
    Land,
    /// Tree spirits, dream sages, star keepers.
    Spirit,
    /// Space folk.
    Alien,
    /// Old Signy, the walking signpost.
    Post,
}

/// What a buddy calls the kid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Calls {
    /// "boss": Sparky's word, and only Sparky's.
    Boss,
    /// The kid's own name.
    Name,
    /// A word of their own: "sweetie", "pal", "Earthling".
    Pet(&'static str),
}

/// One buddy's voice card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Voice {
    pub body: Body,
    pub calls: Calls,
    /// Their happy noise, a whole exclamation: "BEEP BOOP!", "Eee-eee!".
    pub whee: &'static str,
    /// Their surprised noise: "BZZZT!", "Gulp!".
    pub huh: &'static str,
}

const fn v(body: Body, calls: Calls, whee: &'static str, huh: &'static str) -> Voice {
    Voice { body, calls, whee, huh }
}

/// Each buddy's voice. No catch-all: a new character must get a voice here.
pub fn voice(buddy: Buddy) -> Voice {
    use Body::*;
    use Buddy::{Npc, Sparky};
    use Calls::*;
    use NpcKind::*;
    const SPARKY: Voice = v(Robot, Boss, "BEEP BOOP!", "BZZZT!");
    match buddy {
        Sparky => SPARKY,
        // Home and the meadow.
        Npc(Sage | SageLab) => v(Land, Pet("young adventurer"), "Eureka!", "Great galloping gears!"),
        Npc(DreamSage) => v(Spirit, Pet("dreamer"), "Ooooooh...", "Hmmm?"),
        Npc(Mommy) => v(Land, Pet("sweetie"), "Oh, how wonderful!", "Oh my goodness!"),
        Npc(Kid1) => v(Land, Name, "Woo-hoo!", "Whoa!"),
        Npc(Kid2) => v(Land, Name, "Ooh...", "Um... whoa."),
        Npc(Shopkeeper) => v(Robot, Pet("my friend"), "Ka-ching!", "Well, I never!"),
        Npc(GlitchDog) => v(Robot, Name, "BORK BORK!", "*static* BORK?!"),
        Npc(GroveSpirit) => v(Spirit, Pet("little one"), "Rustle rustle!", "Oh, my roots!"),
        Npc(Pip) => v(Land, Name, "Squeak squeak!", "Squeak?!"),
        Npc(Signpost) => v(Post, Pet("partner"), "Yeehaw!", "Well, I'll be!"),
        // The reef and the trench.
        Npc(ReefShark) => v(Sea, Pet("pal"), "Chomp chomp!", "Gulp!"),
        Npc(SeaTurtle) => v(Sea, Pet("little diver"), "Ohhh, splendid.", "My, my."),
        Npc(Dolphin) => v(Sea, Name, "Eee-eee!", "Eee?!"),
        Npc(Crab) => v(Sea, Name, "Snip snap!", "Snip?!"),
        Npc(Jelly) => v(Sea, Name, "Wibble wobble!", "Wobble?!"),
        Npc(Octopus) => v(Sea, Name, "Blub blub!", "Eek, ink!"),
        Npc(Clam) => v(Sea, Name, "Clickety-clack!", "Oh, pearls!"),
        Npc(Anglerfish) => v(Sea, Name, "Glow glow!", "Flicker?!"),
        Npc(Eel) => v(Sea, Name, "Wiggle wiggle!", "Zzzap!"),
        Npc(TurtleElder) => v(Sea, Pet("dearie"), "Oh, how lovely!", "Goodness gracious!"),
        Npc(HermitCrab) => v(Sea, Pet("friend"), "Clickety click!", "Oh, my shell!"),
        // Space.
        Npc(MoonAlien) => v(Alien, Pet("Earthling"), "Zorp zorp!", "Glorp?!"),
        Npc(FuelBot) => v(Robot, Name, "Glug glug!", "Fuel alert!"),
        Npc(MarsGuardian) => v(Alien, Name, "ROK ON!", "Rumble?!"),
        Npc(StarKeeper) => v(Spirit, Pet("starlight"), "Twinkle twinkle!", "Oh, stars!"),
        Npc(StationAlien) => v(Alien, Name, "Bleep bloop!", "Bleep?!"),
        Npc(ArcadeAlien) => v(Alien, Pet("bubbeleh"), "Oy, what fun!", "Oy vey!"),
        // Robot Land.
        Npc(Toaster) => v(Robot, Name, "POP! Toast!", "Ding?!"),
        Npc(SpringBot) => v(Robot, Name, "BOING!", "Boi-oi-oing?!"),
        Npc(Roomba) => v(Robot, Pet("my good squire"), "Huzzah!", "Gadzooks!"),
        Npc(TinyBot) => v(Robot, Name, "Beep!", "Beep?!"),
        Npc(RustyBot) => v(Robot, Pet("kiddo"), "Squeak squeak!", "Rust and bolts!"),
        Npc(SockBot) => v(Robot, Name, "Pairs and pairs!", "One sock short?!"),
        Npc(LampBot) => v(Robot, Name, "Shine on!", "Eep, is it dark?!"),
        Npc(HiccupBot) => v(Robot, Name, "*hic* Yay!", "*HIC!*"),
        Npc(FridgeBot) => v(Robot, Name, "Cool cool cool!", "Brrr?!"),
        Npc(WashBot) => v(Robot, Name, "Swish swoosh!", "Spin cycle?!"),
        Npc(BellBot) => v(Robot, Name, "DING DONG!", "Ding?!"),
        Npc(MopBot) => v(Robot, Name, "Swish swish!", "Eek, a puddle?!"),
        Npc(Boombox) => v(Robot, Name, "Boom-chicka-boom!", "*record scratch*"),
        Npc(Sprocket) => v(Robot, Pet("darling"), "Oh, how romantic!", "Oh my gears!"),
        Npc(Rivet) => v(Robot, Name, "Hip hip hooray!", "Well, rivet me!"),
        // The dev control room's switches never tag along.
        Npc(CtrlBand | CtrlKenkenLevel | CtrlCraReset | CtrlIntroReset | CtrlTriggerKenken
            | CtrlTriggerPattern | CtrlTriggerBalance | CtrlTriggerSudoku | CtrlTriggerChallenge
            | CtrlManipulatives | CtrlToggleEncounters | CtrlTriggerEncounter | CtrlToggleQuest
            | CtrlStartQuest) => SPARKY,
    }
}

/// What a buddy says out on the road with the kid: random chatter, and what
/// they say when the kid turns and talks to them. Not their at-home small
/// talk (that's `npc::dialogue`): the shark following you around isn't
/// guarding his cove any more. `{kid}` becomes what they call the kid.
/// No catch-all: a new character needs road lines too.
pub fn on_the_road(buddy: Buddy) -> &'static [&'static str] {
    use Buddy::{Npc, Sparky};
    use NpcKind::*;
    match buddy {
        Sparky => &[
            "BEEP BOOP! I polished my antenna just for you, boss!",
            "Did you know robots dream about lollipops? I do! Every night!",
            "Beep bop boop! That's robot for 'you're awesome!'",
        ],
        Npc(Sage | SageLab) => &[
            "Fascinating! Every step we take is a little experiment, {kid}!",
            "Remind me to write this down. I never write it down.",
        ],
        Npc(DreamSage) => &[
            "Are we awake, {kid}? ...Does it matter, when the numbers are this pretty?",
            "I followed you out of a dream. Don't tell anyone.",
        ],
        Npc(Mommy) => &[
            "I packed snacks, {kid}! Adventurers need snacks.",
            "Hold my hand at the crossings, okay? Okay. I'm SO proud of you.",
        ],
        Npc(Kid1) => &[
            "Race you to that tree! ...Okay, YOU win. This time.",
            "This is the best day EVER, {kid}! Wait till I tell everyone!",
        ],
        Npc(Kid2) => &[
            "I found a shiny pebble. You can have it. If you want.",
            "Um... I like adventuring with you, {kid}.",
        ],
        Npc(Shopkeeper) => &[
            "Who's minding the shop? ...Oh no. Nobody's minding the shop.",
            "Out here, everything's free! What a strange idea.",
        ],
        Npc(GlitchDog) => &[
            "walk.exe running! BORK! This is the best walk.exe EVER!",
            "sniff(grass) returned: SMELLS GREAT. BORK!",
        ],
        Npc(GroveSpirit) => &[
            "My roots haven't stretched like this in a hundred years. Ahh, {kid}.",
            "Every tree we pass says hello. You just can't hear it. I can.",
        ],
        Npc(Pip) => &[
            "Squeak! Walking in a line is just like walking in a circle, but longer!",
            "Got any snacks, {kid}? Just asking. Squeak.",
        ],
        Npc(Signpost) => &[
            "Yeehaw! I've pointed at places for YEARS. Now I'm finally GOING to them!",
            "That way's north, partner. I think. Everything's moving!",
        ],
        Npc(ReefShark) => &[
            "Chomp chomp! Don't worry, {kid}, I only chomp snacks.",
            "Best adventure ever, pal. Way better than napping. ...Almost.",
        ],
        Npc(SeaTurtle) => &[
            "Slow and steady, little diver. We'll get there.",
            "I've seen a lot in a hundred years. Never this. Splendid.",
        ],
        Npc(Dolphin) => &[
            "Eee-eee! Race you, {kid}! Ready, set... I already went!",
            "Watch my flip! ...Okay, it's harder out of the water.",
        ],
        Npc(Crab) => &[
            "Snip snap! I'm walking forwards for you. It's VERY hard.",
            "If anyone bothers you, {kid}, I've got claws. Tiny ones. But claws.",
        ],
        Npc(Jelly) => &[
            "Wibble wobble... I'm not lost, I'm drifting along with you.",
            "Don't worry, {kid}, I'm still the no-sting kind!",
        ],
        Npc(Octopus) => &[
            "Eight arms, and I'm holding onto all of this fun!",
            "Blub blub! I'd hold your hand, {kid}, but which one?",
        ],
        Npc(Clam) => &[
            "Clickety-clack! Want to fling me somewhere? No? Later? Later!",
            "I'm keeping an eye out for pearls, {kid}. Both eyes!",
        ],
        Npc(Anglerfish) => &[
            "Glow glow! If it gets dark, I've got you, {kid}.",
            "My light's never been anywhere this bright before!",
        ],
        Npc(Eel) => &[
            "Wiggle wiggle! I know a shortcut. It's wiggly.",
            "I'm not slimy, {kid}, I'm adventurous!",
        ],
        Npc(TurtleElder) => &[
            "Oh, my old flippers haven't had a walk like this in years, dearie.",
            "Remind me to tell you about the time I raced a whale.",
        ],
        Npc(HermitCrab) => &[
            "I brought the whole shop! It's on my back. It's always on my back.",
            "Pearls, friend! Keep an eye out. Business never sleeps.",
        ],
        Npc(MoonAlien) => &[
            "Zorp zorp! Everything's so HEAVY here, Earthling! Boing... boing?",
            "On the moon this rock would be a pebble. Glorp.",
        ],
        Npc(FuelBot) => &[
            "Glug glug! Fuel levels: full of fun!",
            "Fuel is friendship, {kid}. ...No, that's still not right. BEEP.",
        ],
        Npc(MarsGuardian) => &[
            "Rok guards you now, {kid}. Rok is very good at guarding.",
            "Not as red as Mars. But Rok likes it.",
        ],
        Npc(StarKeeper) => &[
            "Twinkle twinkle! Even in the daytime, the stars are up there, starlight.",
            "I'm mapping where we walk. We're making a new constellation!",
        ],
        Npc(StationAlien) => &[
            "Bleep bloop! Walking is just floating with extra steps!",
            "Gravity keeps pulling on my feet, {kid}. Rude!",
        ],
        Npc(ArcadeAlien) => &[
            "Oy, bubbeleh, you're getting so tall! Are you eating?",
            "Who needs a cabinet? Life is the arcade! Oy, what fun!",
        ],
        Npc(Toaster) => &[
            "POP! Oops. I toasted a cloud. Sorry, cloud!",
            "I'm SO excited, {kid}! POP! See? That's how excited.",
        ],
        Npc(SpringBot) => &[
            "BOING! Hold on, my head's catching up.",
            "Adventures are great, {kid}! My head can see SO far up here!",
        ],
        Npc(Roomba) => &[
            "Huzzah! A whole new kingdom of crumbs, my good squire!",
            "Bump. Turn. Bump. Adventure is VERY like cleaning.",
        ],
        Npc(TinyBot) => &[
            "Beep! Beep beep. Beep! (Beep is having the best day.)",
            "Beep? ...BEEP! (Beep found a ladybug.)",
        ],
        Npc(RustyBot) => &[
            "Back in my day we walked uphill BOTH ways, kiddo. *squeak*",
            "Don't mind the squeaking. That's just my knees saying hello.",
        ],
        Npc(SockBot) => &[
            "Keep an eye out for a stripy sock, {kid}. He's always missing.",
            "Left, right, left, right... feet come in PAIRS, just like socks!",
        ],
        Npc(LampBot) => &[
            "Shine on! As long as we're together, it's never dark, {kid}.",
            "Is that a shadow? Stay close. For... for you. Not for me.",
        ],
        Npc(HiccupBot) => &[
            "*hic* I'm having SO much fun! *hic* That's two hics of fun!",
            "Scare me, {kid}! Maybe it'll stop my... *HIC!* Never mind.",
        ],
        Npc(FridgeBot) => &[
            "What's a robot's favorite snack? Micro-chips! Cool cool cool.",
            "Feeling warm, {kid}? Stand by my door. It's open anyway.",
        ],
        Npc(WashBot) => &[
            "Swish swoosh! If you get muddy, I'll wash you. You'll come out pink!",
            "Spinning helps me think, {kid}. I'm thinking about adventure!",
        ],
        Npc(BellBot) => &[
            "DING DONG! Sorry. DING! I'm just SO happy to be here, {kid}!",
            "Every door we pass, I want to ring it. I'm being VERY good.",
        ],
        Npc(MopBot) => &[
            "Is that a puddle up ahead?! ...Oh. A shadow. Phew!",
            "Swish swish! I'll keep our path tidy, {kid}. Unless it's wet.",
        ],
        Npc(Boombox) => &[
            "Boom-chicka-boom! Every adventure needs a soundtrack, {kid}!",
            "Left foot, right foot, that's a beat! Keep it up!",
        ],
        Npc(Sprocket) => &[
            "Oh, how romantic! An adventure, darling! Rivet will be SO jealous.",
            "My veil keeps blowing in my face. Worth it!",
        ],
        Npc(Rivet) => &[
            "Hip hip hooray! My top hat has never been on an adventure!",
            "My rivets are rattling, {kid}. The GOOD kind of rattling.",
        ],
        Npc(CtrlBand | CtrlKenkenLevel | CtrlCraReset | CtrlIntroReset | CtrlTriggerKenken
            | CtrlTriggerPattern | CtrlTriggerBalance | CtrlTriggerSudoku | CtrlTriggerChallenge
            | CtrlManipulatives | CtrlToggleEncounters | CtrlTriggerEncounter | CtrlToggleQuest
            | CtrlStartQuest) => &["Hello there!"],
    }
}

/// A body out of its element says so: a fish on dry land, a robot down deep,
/// a space alien under a blue sky. Plain area-neutral chatter otherwise.
fn out_of_element(body: Body, area: &str) -> &'static [&'static str] {
    let underwater = matches!(area, "reef" | "trench");
    let space = matches!(area, "space_hub" | "moon" | "mars" | "asteroid_base");
    match body {
        Body::Sea if !underwater && !space => &[
            "It's SO dry up here! Good thing I brought my bubble.",
            "So THIS is what air is like. It's very... airy.",
        ],
        Body::Sea if space => &["Space is like the deep trench, but with MORE stars!"],
        Body::Robot if underwater => &[
            "Checking my seals... still watertight! Hooray!",
            "Glub! Every bubble that comes out of me is a tiny cheer.",
        ],
        Body::Alien if !space => &[
            "The sky here is BLUE! Where do you keep all the stars in the daytime?",
            "Everything's so heavy on this planet! I love it!",
        ],
        Body::Spirit | Body::Land | Body::Post if underwater => &[
            "I'm underwater! I can't believe I'm underwater!",
        ],
        _ => &[],
    }
}

/// Upper-case the first letter, for a word that starts a sentence.
fn cap(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// The scene lines, in the voice of whoever's tagging along.
pub struct Say<'a> {
    buddy: Buddy,
    voice: Voice,
    kid_name: &'a str,
}

impl<'a> Say<'a> {
    pub fn new(buddy: Buddy, kid_name: &'a str) -> Self {
        Say { buddy, voice: voice(buddy), kid_name }
    }

    /// What this buddy calls the kid, mid-sentence.
    fn kid(&self) -> String {
        match self.voice.calls {
            Calls::Boss => "boss".into(),
            Calls::Pet(word) => word.into(),
            Calls::Name if self.kid_name.trim().is_empty() => "friend".into(),
            Calls::Name => self.kid_name.trim().into(),
        }
    }

    /// What this buddy calls the kid, starting a sentence.
    fn kid_cap(&self) -> String {
        cap(&self.kid())
    }

    /// "My circuits feel all tingly!", in this buddy's body.
    fn tingly(&self) -> &'static str {
        match self.voice.body {
            Body::Robot => "My circuits feel all tingly!",
            Body::Sea => "My fins feel all tingly!",
            Body::Land => "My toes feel all tingly!",
            Body::Spirit => "My leaves feel all tingly!",
            Body::Alien => "My antennae feel all tingly!",
            Body::Post => "My whole post feels tingly!",
        }
    }

    /// What they say stepping into a secret or special map for the first time.
    /// Empty for maps with no speech.
    pub fn entering(&self, map_id: &str) -> Vec<String> {
        use Buddy::Npc;
        use NpcKind::*;
        let (whee, huh, kid, kid_cap) = (self.voice.whee, self.voice.huh, self.kid(), self.kid_cap());
        let body = self.voice.body;
        // A buddy walking into their own home gets lines of their own.
        match (map_id, self.buddy) {
            ("grove", Npc(GroveSpirit)) => return vec![
                format!("{whee} My old grove! The trees let us through because they know me, {kid}."),
                "Listen... they're whispering hello. They think you're very clever.".into(),
            ],
            ("doghouse", Npc(GlitchDog)) => return vec![
                "BORK BORK! home_sweet_home.exe loaded! This is where I was compiled!".into(),
                "Don't mind the scan lines. They're just my... fur.".into(),
            ],
            ("trench", Npc(Anglerfish)) => return vec![
                format!("Don't be scared of the dark, {kid}! My light's on. I'll glow the way!"),
                "There's another Shelly down here — her pearls are worth double! The bright bubble column takes us back up.".into(),
            ],
            _ => {}
        }
        match map_id {
            "dream" => vec![
                format!("{huh} {kid_cap}! {} Everything looks... purple?", self.tingly()),
                format!("Are we... dreaming? The flowers are floating! {whee} This is WEIRD!"),
            ],
            "doghouse" => match body {
                Body::Robot => vec![
                    "ERROR ERROR! Visual systems reporting... BORK?! What IS this place?!".into(),
                    "My display is all glitchy! I see scan lines and... is that a DOG made of CODE?!".into(),
                ],
                _ => vec![
                    format!("{huh} Did that wall just go... BORK?! What IS this place?!"),
                    "Everything's all flickery and stripey! Is that... a DOG made of CODE?!".into(),
                ],
            },
            "grove" => vec![
                format!("Whoa {kid}! We just walked RIGHT THROUGH those trees! How did we do that?!"),
                "This place is SO pretty! And SO secret! The trees are whispering!".into(),
            ],
            "reef" => vec![
                match body {
                    Body::Robot => format!("BLUB BLUB! We're UNDERWATER, {kid}! And I didn't even rust! Best upgrade EVER!"),
                    Body::Sea => format!("{whee} We're HOME, {kid}! Well, MY home. Welcome to the reef!"),
                    _ => format!("BLUB BLUB! We're UNDERWATER, {kid}! And I can still breathe! Best bubble EVER!"),
                },
                "Look — coral, kelp, and is that a SHARK napping on the path? Let's go say hi!".into(),
                "See Shelly the clam? Talk to her — she'll let you FLING her at her pearl!".into(),
                "And little houses to the east! An underwater VILLAGE! Can we knock? Please please please?".into(),
            ],
            "trench" => vec![
                format!("WHOA, the deep trench! It's darker down here, {kid}... and look at all the glowing vents!"),
                "There's another Shelly down here — her pearls are worth double! The bright bubble column takes us back up.".into(),
            ],
            crate::tilemap::DOGFISH_HOUSE => vec![
                "Blub blub... wait. Is this a DOGHOUSE? Underwater? And it's all glitchy and flickery!".into(),
                "It's the Dogfish House! Hee hee! The bubble column takes us back up, right where we jumped in.".into(),
            ],
            "space_hub" => vec![
                match body {
                    Body::Alien => format!("3... 2... 1... BLAST OFF! {whee} We're back in SPACE, {kid}! I missed it SO much!"),
                    _ => format!("3... 2... 1... BLAST OFF! WHEEEE! {kid_cap}, we're in SPACE! Actual outer SPACE!"),
                },
                "Fly the rocket to a glowing pad to visit a planet! Tank the fuel droid is over there if we run low.".into(),
            ],
            _ => vec![],
        }
    }

    /// The rocket won't jump on an empty tank: point the kid at the fuel droid.
    pub fn fuel_short(&self, cost: u32, have: u32) -> String {
        format!(
            "Not enough fuel for that jump, {}! It needs {cost} and we've got {have}. Let's find Tank the fuel droid and do some math to top up!",
            self.kid(),
        )
    }

    /// A dive spot's first splash costs more Dum Dums than the kid has.
    /// `cost` is already worded ("3 Dum Dums").
    pub fn toll_short(&self, cost: &str, need: u32) -> String {
        format!(
            "Ooh, a dive spot! The first splash in costs {cost}. We need {need} more — let's go find some, {}!",
            self.kid(),
        )
    }

    /// A line out on the road, in this buddy's own words: what they say when
    /// the kid talks to them.
    pub fn small_talk(&self, rng: &mut impl rand::Rng) -> String {
        let lines = on_the_road(self.buddy);
        lines[rng.gen_range(0..lines.len())].replace("{kid}", &self.kid())
    }

    /// Random chatter while exploring `area`. Half the time it's the area's
    /// own line (`neutral`, written for any voice); otherwise it's this
    /// buddy's own road line, or a word about being out of their element.
    pub fn chatter(&self, area: &str, neutral: String, rng: &mut impl rand::Rng) -> String {
        if rng.gen_bool(0.5) { return neutral; }
        let element = out_of_element(self.voice.body, area);
        let road = on_the_road(self.buddy);
        let i = rng.gen_range(0..element.len() + road.len());
        let line = if i < element.len() { element[i] } else { road[i - element.len()] };
        line.replace("{kid}", &self.kid())
    }

    /// Facing a locked chest.
    pub fn chest(&self) -> String {
        format!("{} A treasure chest! But it has a LOCK! We need to solve the puzzle to open it!", self.voice.whee)
    }

    /// A Dum Dum turned up on the ground.
    pub fn found_dum_dum(&self) -> String {
        format!("{} A shiny Dum Dum, just sitting here!", self.voice.whee)
    }

    /// Coming along after a Dum Dum.
    pub fn joining(&self) -> String {
        match self.buddy {
            Buddy::Sparky => "BEEP BOOP! I'm BACK, boss! Let's go adventuring!".into(),
            _ => format!("{} An adventure with you, {}? I'm coming too!", self.voice.whee, self.kid()),
        }
    }

    /// Heading home when someone else takes their place.
    pub fn leaving(&self) -> String {
        match self.buddy {
            Buddy::Sparky => "Heading back to Professor Gizmo to charge up! Catch ya later, boss!".into(),
            _ => format!("I'll head on home now. Have SO much fun out there, {}!", self.kid()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET_MAPS: [&str; 7] = ["dream", "doghouse", "grove", "reef", "trench", crate::tilemap::DOGFISH_HOUSE, "space_hub"];

    fn everyone() -> impl Iterator<Item = Buddy> {
        std::iter::once(Buddy::Sparky).chain(NpcKind::ALL.iter().map(|&k| Buddy::Npc(k)))
    }

    /// Every scene line a buddy can say, for sweeping.
    fn all_lines(say: &Say) -> Vec<String> {
        let mut out: Vec<String> = SECRET_MAPS.iter().flat_map(|m| say.entering(m)).collect();
        out.extend([say.fuel_short(3, 1), say.toll_short("3 Dum Dums", 2), say.chest(),
            say.found_dum_dum(), say.joining(), say.leaving()]);
        out
    }

    #[test]
    fn every_buddy_has_something_to_say_on_entering_every_secret_map() {
        for buddy in everyone() {
            let say = Say::new(buddy, "Yitzy");
            for map in SECRET_MAPS {
                let lines = say.entering(map);
                assert!(!lines.is_empty(), "{buddy:?} is silent entering {map}");
                assert!(lines.iter().all(|l| !l.trim().is_empty()), "{buddy:?} has a blank line in {map}");
            }
        }
    }

    #[test]
    fn only_sparky_calls_the_kid_boss() {
        for buddy in everyone() {
            if voice(buddy).calls == Calls::Boss { continue; }
            for line in all_lines(&Say::new(buddy, "Yitzy")) {
                assert!(!line.to_lowercase().contains("boss"), "{buddy:?} says boss: {line}");
            }
        }
    }

    #[test]
    fn only_robots_talk_about_robot_parts() {
        const ROBOT_WORDS: [&str; 6] = ["circuit", "even rust", "beep boop", "display", "error error", "upgrade"];
        for buddy in everyone() {
            if voice(buddy).body == Body::Robot { continue; }
            for line in all_lines(&Say::new(buddy, "Yitzy")) {
                let lower = line.to_lowercase();
                for word in ROBOT_WORDS {
                    assert!(!lower.contains(word), "{buddy:?} ({:?}) says {word:?}: {line}", voice(buddy).body);
                }
            }
        }
    }

    #[test]
    fn a_sea_creature_on_the_reef_is_home_not_amazed_to_be_underwater() {
        let say = Say::new(Buddy::Npc(NpcKind::Dolphin), "Yitzy");
        let first = &say.entering("reef")[0];
        assert!(first.starts_with("Eee-eee!"), "Echo opens with her own noise: {first}");
        assert!(first.contains("HOME"), "{first}");
    }

    #[test]
    fn sparky_still_sounds_like_sparky() {
        let say = Say::new(Buddy::Sparky, "Yitzy");
        assert_eq!(say.entering("dream")[0], "BZZZT! Boss! My circuits feel all tingly! Everything looks... purple?");
        assert!(say.entering("reef")[0].contains("didn't even rust"));
        assert!(say.fuel_short(3, 1).contains(", boss!"));
    }

    #[test]
    fn name_callers_use_the_kids_name_or_friend_when_there_isnt_one() {
        let named = Say::new(Buddy::Npc(NpcKind::Kid1), "Yitzy");
        assert!(named.fuel_short(3, 1).contains("jump, Yitzy!"));
        let nameless = Say::new(Buddy::Npc(NpcKind::Kid1), "  ");
        assert!(nameless.fuel_short(3, 1).contains("jump, friend!"));
    }

    #[test]
    fn a_pet_name_starting_a_sentence_is_capitalised() {
        let say = Say::new(Buddy::Npc(NpcKind::Mommy), "Yitzy");
        assert!(say.entering("space_hub")[0].contains("Sweetie, we're in SPACE!"));
    }

    #[test]
    fn buddies_at_home_get_their_own_lines() {
        let oak = Say::new(Buddy::Npc(NpcKind::GroveSpirit), "Yitzy").entering("grove");
        assert!(oak[0].contains("My old grove"), "{}", oak[0]);
        let bork = Say::new(Buddy::Npc(NpcKind::GlitchDog), "Yitzy").entering("doghouse");
        assert!(bork[0].contains("compiled"), "{}", bork[0]);
    }

    #[test]
    fn every_buddy_has_road_lines_in_their_own_words() {
        use rand::SeedableRng;
        let mut rng = rand::rngs::SmallRng::seed_from_u64(42);
        for buddy in everyone() {
            let say = Say::new(buddy, "Yitzy");
            for _ in 0..20 {
                for line in [say.small_talk(&mut rng), say.chatter("reef", "neutral".into(), &mut rng),
                             say.chatter("overworld", "neutral".into(), &mut rng)] {
                    assert!(!line.trim().is_empty() && !line.contains('{'), "{buddy:?}: {line:?}");
                    if voice(buddy).calls != Calls::Boss {
                        assert!(!line.to_lowercase().contains("boss"), "{buddy:?} says boss: {line}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_fish_out_of_water_notices() {
        use rand::SeedableRng;
        let mut rng = rand::rngs::SmallRng::seed_from_u64(7);
        let say = Say::new(Buddy::Npc(NpcKind::Dolphin), "Yitzy");
        let heard: Vec<String> = (0..60).map(|_| say.chatter("overworld", "neutral".into(), &mut rng)).collect();
        assert!(heard.iter().any(|l| l.contains("dry up here") || l.contains("what air is like")), "{heard:?}");
        assert!(heard.iter().any(|l| l == "neutral"), "the area's own lines still come up");
    }
}
