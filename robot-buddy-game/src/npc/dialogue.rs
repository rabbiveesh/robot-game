//! What each NPC says when the kid walks up and talks to them: a small
//! table of lines per NPC kind, one picked at random per chat. Mommy and
//! the kids also have something to say about whoever's tagging along
//! ([`buddy_remark`]), so they never talk about Sparky while he's at home.

use ::rand::{Rng, rngs::SmallRng};

use super::{Body, Buddy, Npc, NpcKind};
use crate::ui::dialogue::DialogueLine;

/// One line of small talk from `npc`, picked with the seeded `rng`. `buddy`
/// is whoever's tagging along, for the NPCs who like to mention them.
pub(crate) fn npc_dialogue_lines(npc: &Npc, buddy: Buddy, rng: &mut SmallRng) -> Vec<DialogueLine> {
    use super::NpcKind::*;
    let lines: &[&str] = match npc.kind {
        Mommy => &[
            "Hi sweetie! I'm so proud of you for exploring!",
            "I love you! Keep being amazing!",
        ],
        Sage | SageLab => &[
            "Ahhhh, young adventurer! The stars told me you'd come!",
            "Welcome! I am Professor Gizmo, master of numbers!",
            "The ancient scrolls speak of a hero... and I think it's YOU!",
        ],
        Kid1 => &[
            "Wanna see me do a cartwheel? Watch! ...okay I can't actually do one yet.",
            "Did you know frogs can jump SUPER far? Like, really far!",
        ],
        Kid2 => &[
            "Hi... um... do you like bugs? I found a really cool one.",
            "Do you think clouds are soft? I think they're soft.",
        ],
        Shopkeeper => &[
            "Welcome to my shop! Everything costs Dum Dums!",
            "I've got the finest wares in all of Robot Village!",
        ],
        DreamSage => &[
            "You are dreaming... or are you? The numbers whisper here...",
            "In dreams, 2 + 2 can be anything... but it's still 4.",
        ],
        GlitchDog => &[
            "BORK BORK! sys.treat.exe... GOOD BOY overflow!",
            "Woof! *static* I am... a good boy? BORK.dll loaded!",
            "fetch(ball) returned: UNDEFINED... but I still love you!",
        ],
        GroveSpirit => &[
            "How... did you find this place? The trees have hidden it for ages...",
            "It's dangerous to go alone... take this!",
            "The leaves whisper your name... they say you are very clever.",
        ],
        Pip => &[
            "Squeak! You found my little clearing!",
            "I like to wander in circles. It's very fun!",
            "Got any snacks? I'm always a bit hungry, hehe!",
        ],
        Signpost => &[
            "Howdy! I've pointed the way for YEARS. Bit lonely, though.",
            "Psst... give a fella a Dum Dum and I'll come adventuring with you!",
            "I know ALL the directions. Left, right, up... and the other one!",
        ],
        // ReefShark normally reaches the player through the gate-challenge path,
        // not here — but if you chat after he's stepped aside, he's a sweetie.
        ReefShark => &[
            "Thanks for the puzzle, pal! Naps are better after a good brain stretch.",
            "Toothy grin, gentle heart. That's me!",
            "Swim on through, the cove's all yours!",
        ],
        SeaTurtle => &[
            "Greetings, little diver. I've ridden these currents a hundred years.",
            "Slow and steady finds the most pearls, you know.",
            "The coral grows a tiny bit every day. Just like you!",
        ],
        Dolphin => &[
            "Eee-eee! Give me a Dum Dum and you can ride on my back! Zoooom!",
            "Wanna race? I'll give you a head start! ...okay maybe two!",
            "Did you see my flip? I've been practicing!",
            "Bubbles are the BEST. Watch — bloop bloop bloop!",
        ],
        Crab => &[
            "Snip snap! Mind the claws, I'm just saying hi!",
            "Sideways is the only way to walk, obviously.",
            "I keep the sand tidy around here. Very important job.",
        ],
        Jelly => &[
            "...blub... (the jellyfish wobbles a friendly hello)",
            "Drifting is a perfectly good plan, thank you very much.",
            "Don't worry, I'm the no-sting kind!",
        ],
        Octopus => &[
            "Want to see the trench? Take the shaft — but you have to land RIGHT on the door!",
            "Kick down in big kicks or little ones. Five and five and two, that sort of thing!",
            "Mind the rock ledges — you can't rest on those. Eight arms and I still bonk them.",
        ],
        Clam => &[
            "Brrbl! Pull me back and let go — I'll FLY to my pearl! Wheee!",
            "Too far? Sploosh! I don't mind a swim. Too short? I'll just hop back!",
            "I always hop the same size. Three, six, nine... that's MY kind of counting!",
            "Every time you find my pearl, I hide it again. It's my favorite game!",
        ],
        Anglerfish => &[
            "Like my light? I grew it myself! It's for finding pearls... and friends!",
            "Down here the dark is friendly — especially with a lamp on your head!",
            "If you get lost in the trench, just follow the glow. That's me!",
        ],
        Eel => &[
            "Wiggle wiggle! I know every crack and cranny in this trench!",
            "Did somebody say TREASURE? There's a chest past the vents, you know.",
            "I'm not slimy, I'm streamlined!",
        ],
        HermitCrab => &[
            "Pssst! Down here! I carry my whole shop on my back, see?",
            "Pearls only, friend. Dum Dums are for surface folk!",
            "Got pearls? I've got kelp crowns, and a net that finds you MORE pearls.",
            "Three pearls make a Dum Dum. That's the going rate and I'll not budge.",
        ],
        TurtleElder => &[
            "Come in, come in, little swimmer! Mind the kettle vent, it bubbles.",
            "I've lived on this reef two hundred years. The numbered stones? I helped lay them!",
            "Rest your fins a moment, dear. Adventuring is hungry work.",
        ],
        MoonAlien => &[
            "Zorp! You bounced all the way to the Moon! Boing boing!",
            "Low gravity is the BEST. Watch me jump super high! Wheee!",
            "I collect moon rocks. Wanna see? I have... a LOT.",
        ],
        // FuelBot reaches the player through the refuel-challenge path, not here.
        FuelBot => &[
            "BEEP. Tank online. Solve my puzzle and I'll top off your rocket!",
            "Fuel is friendship. ...no wait, that's not right. BEEP.",
        ],
        // MarsGuardian normally reaches the player via the gate path; this is
        // for after he's waved them through.
        MarsGuardian => &[
            "Course plotted! Safe travels, little astronaut. Rok approves.",
            "The cove's all yours now. Mind the red dust!",
            "Numbers are the best maps. You read them like a pro!",
        ],
        StarKeeper => &[
            "Welcome to the star chart, navigator! Spot the pattern in the stars?",
            "Every constellation hides a sequence. Can you finish it?",
            "Cassi has mapped a thousand skies. Today we map one together!",
        ],
        StationAlien => &[
            "Bleep bloop! A visitor! It's been AGES since anyone docked here!",
            "I keep the station tidy. Floating crumbs are a real problem.",
            "Did you know space has no up or down? My feet sure don't.",
        ],
        // Blaster Bubbe normally launches the shooter on interact; this line is
        // only a fallback so the match stays exhaustive.
        ArcadeAlien => &[
            "Bubeleh! Step right up to the cabinet and blast some number bonds!",
        ],
        Toaster => &[
            "POP! Oh no. I toasted my homework again.",
            "Want some toast? Too late, it's on the ceiling.",
            "I count my toast in twos. Two slots, see? POP POP!",
        ],
        SpringBot => &[
            "Hi! I'm Clank! My head is on a spring. BOING! It's a feature!",
            "Could you grab my head? It went over there. No, THERE.",
            "I tried to nod yes and my head flew away. So... yes!",
        ],
        Roomba => &[
            "I am Sir Vacuums-a-Lot! I have cleaned this exact spot four hundred times.",
            "Excuse me. You are standing on a crumb. A ROYAL crumb.",
            "Bump. Turn. Bump. Turn. I am VERY good at my job.",
        ],
        TinyBot => &[
            "Beep.",
            "Beep beep? BEEP! ...boop.",
            "BEEEEEEEP!!! (Beep is very happy to see you.)",
        ],
        RustyBot => &[
            "Back in my day we only had ONE number. It was zero. We LOVED it.",
            "*squeak* Don't mind me, I'm just a little rusty. *squeak squeak*",
            "Kids these days, with their batteries. I ran on a hamster named Gerald.",
        ],
        SockBot => &[
            "Socks come in PAIRS! I have nine socks. That's four pairs and one very lonely sock.",
            "Have you seen a stripy sock? He's my favourite. He's always missing.",
            "Two, four, six, eight! Count my socks, they're really great!",
        ],
        LampBot => &[
            "Is it dark? Is it getting dark? Don't turn me off. Never turn me off!",
            "I'm not scared of the dark. I just like to keep it... far away.",
            "Count my light beams with me! One, two, three... okay that's all of them.",
        ],
        HiccupBot => &[
            "Hi! I'm Hic! HIC! Sorry. HIC!",
            "I've had the hiccups for three hundred days. HIC! Still counting!",
            "Say a number and I'll hiccup that many times. HIC! ...oops, that was one.",
        ],
        FridgeBot => &[
            "Why did the robot go to the fridge? To CHILL out! Ha! ...brrr.",
            "I keep my jokes cold. Like cheese. Want some cheese?",
            "My door keeps opening by itself. I think it wants to say hi!",
        ],
        WashBot => &[
            "Spin spin spin! Everything I wash comes out PINK. Even the black socks!",
            "I washed Grandpa Gearbox once. Now he's pink. He likes it.",
            "I'm a little dizzy. Which way is up? Spin spin!",
        ],
        BellBot => &[
            "DING DONG! Oh, hello! DING! Sorry, I get excited. DING!",
            "I'm a doorbell! When I'm happy, I ring. I'm ALWAYS happy!",
            "Ding! Ding! That's two dings. Want to hear three? DING!",
        ],
        MopBot => &[
            "Is that a PUDDLE?! Eek! Oh. It's just the floor. Phew.",
            "I'm a mop. I'm scared of puddles. I know, I KNOW.",
            "If you see any water, tell me! So I can run the other way.",
        ],
        Boombox => &[
            "Boom-chicka-BOOM! The band is ready. Are your dancing feet ready?",
            "I know every song there is. Well, one song. But I play it GREAT.",
            "Turn me UP! No, wait, the bride says turn me down. Okay, a little bit up.",
        ],
        Sprocket => &[
            "We're getting married! Dance with us! Everybody dance!",
            "Do you like my veil? Fridgey made it out of a lacy oven mitt.",
            "When you dance right up to someone, everybody throws toffees! It's tradition!",
        ],
        Rivet => &[
            "I'm the groom! My top hat is very tall. I had to duck under the arch.",
            "I'm a little nervous. When I'm nervous, my rivets rattle. Hear that?",
            "Dance to me! Count the steps! Then catch a toffee!",
        ],
        // Dev-control NPCs go through apply_dev_control, never this path.
        CtrlBand | CtrlKenkenLevel | CtrlCraReset | CtrlIntroReset
        | CtrlTriggerKenken | CtrlTriggerPattern | CtrlTriggerBalance
        | CtrlTriggerSudoku | CtrlTriggerChallenge | CtrlManipulatives
        | CtrlToggleEncounters | CtrlTriggerEncounter
        | CtrlToggleQuest | CtrlStartQuest => &["Hello there!"],
    };
    let mut lines: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
    lines.extend(buddy_remark(npc.kind, buddy));
    let idx = rng.gen_range(0..lines.len());
    vec![DialogueLine { speaker: npc.name().into(), text: lines.swap_remove(idx) }]
}

/// What `kind` says about the buddy tagging along, if they're the sort to
/// mention it. Nobody remarks on themselves.
pub(crate) fn buddy_remark(kind: NpcKind, buddy: Buddy) -> Option<String> {
    if buddy == Buddy::Npc(kind) { return None; }
    let name = buddy.name();
    let robot = super::voice::voice(buddy).body == Body::Robot;
    match (kind, buddy) {
        (NpcKind::Mommy, _) => Some(format!("You and {name} make the best team!")),
        (NpcKind::Kid1, Buddy::Sparky) => Some("Sparky is SO COOL! I wish I had a robot friend!".into()),
        (NpcKind::Kid1, _) if robot => Some(format!("{name} is SO COOL! I wish I had a robot friend!")),
        (NpcKind::Kid1, _) => Some(format!("{name} goes on adventures with you?! SO COOL! Can I come next time?")),
        (NpcKind::Kid2, Buddy::Sparky) => Some("Sparky beeped at me and I think that means he likes me!".into()),
        (NpcKind::Kid2, _) => Some(format!("{name} waved at me and I think that means they like me!")),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mommy_and_the_kids_talk_about_whoever_is_actually_along() {
        let tali = Buddy::Npc(NpcKind::Kid1);
        assert_eq!(buddy_remark(NpcKind::Mommy, tali).as_deref(), Some("You and Tali make the best team!"));
        assert_eq!(buddy_remark(NpcKind::Mommy, Buddy::Sparky).as_deref(), Some("You and Sparky make the best team!"));
        let noa_on_echo = buddy_remark(NpcKind::Kid2, Buddy::Npc(NpcKind::Dolphin)).unwrap();
        assert!(noa_on_echo.starts_with("Echo") && !noa_on_echo.contains("Sparky"), "{noa_on_echo}");
        let tali_on_shark = buddy_remark(NpcKind::Kid1, Buddy::Npc(NpcKind::ReefShark)).unwrap();
        assert!(!tali_on_shark.contains("robot"), "Chompy isn't a robot: {tali_on_shark}");
    }

    #[test]
    fn nobody_remarks_on_themselves() {
        for kind in [NpcKind::Mommy, NpcKind::Kid1, NpcKind::Kid2] {
            assert_eq!(buddy_remark(kind, Buddy::Npc(kind)), None, "{kind:?}");
        }
    }

    #[test]
    fn no_small_talk_names_sparky_while_someone_else_is_along() {
        use ::rand::SeedableRng;
        let mut rng = SmallRng::seed_from_u64(42);
        let along = Buddy::Npc(NpcKind::Kid1);
        for &kind in NpcKind::ALL {
            let npc = super::super::npc("overworld", kind, 0, 0, super::super::SpriteType::Mommy, true, false, false);
            for _ in 0..30 {
                for line in npc_dialogue_lines(&npc, along, &mut rng) {
                    assert!(!line.text.contains("Sparky"), "{kind:?} mentions Sparky: {}", line.text);
                }
            }
        }
    }
}
