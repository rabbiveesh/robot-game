//! Story-style integration tests. Each test reads top-to-bottom as a player flow,
//! using the harness in tests/common/mod.rs.
//!
//! Assertions lean on the GameEvent log via `h.mark()` / `h.events_since(mark)`.
//! Events describe *what happened*, which catches regressions that pure end-state
//! checks miss (e.g. "did this single-option NPC accidentally pop the menu first?").

mod common;

use common::Harness;
use robot_buddy_game::game::{GameEvent, GameState};
use robot_buddy_game::npc::NpcKind;
use robot_buddy_game::input::FrameInput;
use robot_buddy_domain::logic::pearl_hop::HopStage;
use robot_buddy_game::input::KeyCode;

#[test]
fn new_game_form_takes_name_and_starts_intake() {
    let mut h = Harness::new(42);
    let mark = h.mark();
    h.start_new_game("Test");

    let events = h.events_since(mark);
    assert!(
        events.iter().any(|e| matches!(e, GameEvent::StateChanged { to: GameState::Intake, .. })),
        "expected a StateChanged → Intake; got: {:?}", events,
    );
}

#[test]
fn a_phone_keyboard_types_the_name_and_go_starts_the_adventure() {
    let mut h = Harness::new(42);
    assert!(h.game.text_field(common::SCREEN).is_none(), "no text box on the title screen");
    h.press(KeyCode::Key1);
    assert_eq!(h.game.state, GameState::NewGame);

    // The box a phone's keyboard types into sits where the name is drawn.
    let field = h.game.text_field(common::SCREEN).expect("the name box takes a phone keyboard");
    assert!(field.value.is_empty());

    h.type_on_phone("Zoë");
    assert_eq!(h.game.text_field(common::SCREEN).unwrap().value, "Zoë");

    // A keyboard's backspace (or autocorrect) hands back the shorter text.
    h.step(&FrameInput::empty().with_text_edit("Zo"));
    h.type_on_phone("e 🚀");
    assert_eq!(h.game.text_field(common::SCREEN).unwrap().value, "Zoe ", "emoji can't be drawn, so it's left out");

    h.press_go_on_phone();
    assert_eq!(h.game.state, GameState::Intake);
    assert!(h.game.text_field(common::SCREEN).is_none(), "the keyboard's box goes with the form");
}

#[test]
fn a_pasted_name_is_cut_to_what_the_form_takes() {
    let mut h = Harness::new(42);
    h.press(KeyCode::Key1);
    h.step(&FrameInput::empty().with_text_edit("Maximilianus Bartholomew"));
    let field = h.game.text_field(common::SCREEN).unwrap();
    assert_eq!(field.value.chars().count(), field.max_chars);
}

#[test]
fn full_intake_lands_in_playing_with_completed_profile() {
    let mut h = Harness::new(42);
    h.start_new_game("Test");

    let mark = h.mark();
    h.complete_intake_correctly();

    let events = h.events_since(mark);
    let band = events.iter().find_map(|e| match e {
        GameEvent::IntakeCompleted { math_band } => Some(*math_band),
        _ => None,
    }).expect(&format!("expected IntakeCompleted event; got: {:?}", events));
    assert!(band >= 1, "intake should produce a real math band, got {}", band);
    assert!(
        events.iter().any(|e| matches!(e, GameEvent::StateChanged { to: GameState::Playing, .. })),
        "expected a StateChanged → Playing after intake; got: {:?}", events,
    );
    assert!(h.game.profile.intake_completed, "profile.intake_completed flag should be set");
}

#[test]
fn give_to_sparky_records_gift_and_decrements_dum_dums() {
    use robot_buddy_game::input::KeyCode;

    let mut h = Harness::new(42);
    h.start_dev_game();

    // Player spawns at (7, 10) facing Up; Sparky is at (8, 10) — already adjacent.
    // One frame of holding Right turns the player to face him without moving
    // (Sparky blocks for the first 0.12s of pushing).
    h.hold(KeyCode::Right);

    let mark = h.mark();
    h.interact();
    h.select_option("give");
    h.wait_until(|g| g.state == GameState::Dialogue);
    h.finish_dialogue();
    h.wait_until(|g| g.state == GameState::Playing);

    let events = h.events_since(mark);
    let gift = events.iter().find_map(|e| match e {
        GameEvent::GiftGiven { recipient_id, total } => Some((recipient_id.as_str(), *total)),
        _ => None,
    }).expect(&format!("expected GiftGiven event; got: {:?}", events));
    assert_eq!(gift, ("sparky", 1));
    assert_eq!(h.game.dum_dums, 19, "giving a dum_dum should cost 1");
}

#[test]
fn talking_to_sparky_can_roll_a_challenge_and_award_dum_dums() {
    use robot_buddy_game::input::KeyCode;

    // Seed 0 is hand-picked: on the dev map, talking to Sparky rolls a challenge
    // (50% chance per RNG draw at game.rs handle_interaction_menu "talk" branch).
    // If the random behavior changes, find a new seed via a scratch test.
    let mut h = Harness::new(0);
    h.start_dev_game();
    h.hold(KeyCode::Right); // turn to face Sparky on the adjacent tile

    h.interact();
    assert_eq!(h.game.state, GameState::InteractionMenu,
        "Space adjacent to Sparky should open the give/talk menu");

    let mark = h.mark();
    h.select_option("talk");
    h.finish_dialogue();                              // post-talk line(s)
    h.wait_until(|g| g.state == GameState::Challenge);
    h.answer_correctly();
    h.wait_until(|g| g.state == GameState::Playing);

    let events = h.events_since(mark);

    assert!(
        events.iter().any(|e| matches!(e, GameEvent::ChallengeStarted { .. })),
        "expected ChallengeStarted after talk; got: {:?}", events,
    );
    let resolved = events.iter().find_map(|e| match e {
        GameEvent::ChallengeResolved { correct, .. } => Some(*correct),
        _ => None,
    }).expect(&format!("expected ChallengeResolved; got: {:?}", events));
    assert!(resolved, "answered correctly, expected ChallengeResolved {{ correct: true }}");
    let award = events.iter().find_map(|e| match e {
        GameEvent::DumDumsAwarded { amount } => Some(*amount),
        _ => None,
    }).expect(&format!("correct answer should award dum_dums; got: {:?}", events));
    assert!(award > 0, "reward amount should be positive");
    assert_eq!(h.game.dum_dums, 20 + award,
        "post-challenge dum_dums should equal starting balance + reward");
}

#[test]
fn sage_offers_kenken_and_solving_it_completes_the_session() {
    let mut h = Harness::new(7);
    h.start_dev_game();
    h.walk_to_npc(NpcKind::Sage);

    h.interact();
    assert_eq!(h.game.state, GameState::InteractionMenu,
        "puzzler NPC should open the menu (Talk + Try a Puzzle)");

    let mark = h.mark();
    h.select_option("puzzle");
    h.wait_until(|g| g.state == GameState::KenKen);

    let started_grid = {
        let ak = h.game.active_kenken().expect("active KenKen after picking 'puzzle'");
        ak.session.puzzle.grid_size
    };
    assert!(started_grid >= 2 && started_grid <= 4,
        "kenken_level should clamp to 2..=4, got {}", started_grid);

    h.solve_kenken_correctly();

    let events = h.events_since(mark);
    assert!(
        events.iter().any(|e| matches!(e, GameEvent::KenKenStarted { .. })),
        "expected KenKenStarted; got: {:?}", events,
    );
    let resolved = events.iter().find_map(|e| match e {
        GameEvent::KenKenResolved { correct, hints_used, grid_size, .. } =>
            Some((*correct, *hints_used, *grid_size)),
        _ => None,
    }).expect(&format!("expected KenKenResolved; got: {:?}", events));
    assert_eq!(resolved, (true, 0, started_grid),
        "fully solving the puzzle by hand should resolve correct=true with 0 hints");
    assert!(
        events.iter().any(|e| matches!(e, GameEvent::DumDumsAwarded { .. })),
        "solving a kenken should award dum_dums; got: {:?}", events,
    );
    assert_eq!(h.game.state, GameState::Playing);
}

#[test]
fn sage_offers_pattern_and_solving_it_rewards() {
    let mut h = Harness::new(7);
    h.start_dev_game();
    h.walk_to_npc(NpcKind::Sage);

    h.interact();
    assert_eq!(h.game.state, GameState::InteractionMenu,
        "puzzler NPC should open the menu with a pattern option");

    let mark = h.mark();
    let start_dums = h.game.dum_dums;
    h.select_option("pattern");
    h.wait_until(|g| g.state == GameState::Pattern);

    h.solve_pattern_correctly();

    let events = h.events_since(mark);
    assert!(
        events.iter().any(|e| matches!(e, GameEvent::PatternStarted { .. })),
        "expected PatternStarted; got: {:?}", events,
    );
    let resolved = events.iter().find_map(|e| match e {
        GameEvent::PatternResolved { correct, attempts, .. } => Some((*correct, *attempts)),
        _ => None,
    }).expect(&format!("expected PatternResolved; got: {:?}", events));
    assert_eq!(resolved.0, true, "solving with the correct first pick is correct");
    assert_eq!(resolved.1, 1, "one clean pick = one attempt");
    assert!(
        events.iter().any(|e| matches!(e, GameEvent::DumDumsAwarded { .. })),
        "solving a pattern should award dum_dums; got: {:?}", events,
    );
    assert_eq!(h.game.dum_dums, start_dums + 1);
    assert_eq!(h.game.state, GameState::Playing);
}

#[test]
fn pattern_wrong_pick_bounces_back_then_solves() {
    let mut h = Harness::new(7);
    h.start_dev_game();
    h.walk_to_npc(NpcKind::Sage);
    h.interact();

    let mark = h.mark();
    h.select_option("pattern");
    h.wait_until(|g| g.state == GameState::Pattern);

    // A wrong pick must NOT end the puzzle — it bounces back for another try
    // (fail gracefully, never punish).
    h.select_wrong_pattern_choice();
    assert_eq!(h.game.state, GameState::Pattern, "wrong pick should keep the puzzle open");
    {
        let ap = h.game.active_pattern().expect("pattern still active after a wrong pick");
        assert!(ap.session.last_wrong.is_some(), "wrong pick recorded for bounce-back");
    }

    h.solve_pattern_correctly();
    let events = h.events_since(mark);
    let attempts = events.iter().find_map(|e| match e {
        GameEvent::PatternResolved { attempts, .. } => Some(*attempts),
        _ => None,
    }).expect("expected PatternResolved");
    assert!(attempts >= 2, "a wrong pick then a right one is at least two attempts, got {attempts}");
    assert_eq!(h.game.state, GameState::Playing);
}

#[test]
fn sage_offers_balance_and_solving_it_rewards() {
    let mut h = Harness::new(7);
    h.start_dev_game();
    h.walk_to_npc(NpcKind::Sage);
    h.interact();
    assert_eq!(h.game.state, GameState::InteractionMenu);

    let mark = h.mark();
    let start_dums = h.game.dum_dums;
    h.select_option("balance");
    h.wait_until(|g| g.state == GameState::Balance);

    h.solve_balance_correctly();

    let events = h.events_since(mark);
    assert!(
        events.iter().any(|e| matches!(e, GameEvent::BalanceStarted { .. })),
        "expected BalanceStarted; got: {:?}", events,
    );
    let resolved = events.iter().find_map(|e| match e {
        GameEvent::BalanceResolved { correct, attempts, .. } => Some((*correct, *attempts)),
        _ => None,
    }).expect(&format!("expected BalanceResolved; got: {:?}", events));
    assert_eq!(resolved, (true, 1), "one clean guess solves it");
    assert_eq!(h.game.dum_dums, start_dums + 1, "solving a balance awards a dum dum");
    assert_eq!(h.game.state, GameState::Playing);
}

#[test]
fn balance_wrong_guess_tips_then_solves() {
    let mut h = Harness::new(7);
    h.start_dev_game();
    h.walk_to_npc(NpcKind::Sage);
    h.interact();

    let mark = h.mark();
    let start_dums = h.game.dum_dums;
    h.select_option("balance");
    h.wait_until(|g| g.state == GameState::Balance);

    h.select_wrong_balance_value();
    assert_eq!(h.game.state, GameState::Balance, "a wrong guess keeps the scale open");
    {
        let ab = h.game.active_balance().expect("balance still active after a wrong guess");
        assert!(ab.session.last_wrong.is_some(), "wrong guess recorded for the tip animation");
    }

    h.solve_balance_correctly();
    let events = h.events_since(mark);
    let attempts = events.iter().find_map(|e| match e {
        GameEvent::BalanceResolved { attempts, .. } => Some(*attempts),
        _ => None,
    }).expect("expected BalanceResolved");
    assert!(attempts >= 2, "wrong then right is at least two attempts, got {attempts}");

    // Guessed-down solves celebrate but never pay — otherwise tapping every
    // number in turn becomes a Dum Dum grinder (field report: one 4yo).
    assert_eq!(
        h.game.dum_dums, start_dums,
        "a balance solved by burning wrong guesses must not award a Dum Dum",
    );
    assert!(
        !events.iter().any(|e| matches!(e, GameEvent::DumDumsAwarded { .. })),
        "no award event for a guessed-down solve; got {:?}", events,
    );
}

#[test]
fn sage_offers_sudoku_and_solving_it_rewards() {
    let mut h = Harness::new(7);
    h.start_dev_game();
    h.walk_to_npc(NpcKind::Sage);
    h.interact();
    assert_eq!(h.game.state, GameState::InteractionMenu);

    let mark = h.mark();
    let start_dums = h.game.dum_dums;
    h.select_option("sudoku");
    h.wait_until(|g| g.state == GameState::Sudoku);

    let grid = h.game.active_sudoku().expect("active Sudoku after picking 'sudoku'")
        .session.puzzle.grid_size;
    assert!(grid == 4 || grid == 6, "sudoku grid should be 4 or 6, got {grid}");

    h.solve_sudoku_correctly();

    let events = h.events_since(mark);
    assert!(
        events.iter().any(|e| matches!(e, GameEvent::SudokuStarted { .. })),
        "expected SudokuStarted; got: {:?}", events,
    );
    let resolved = events.iter().find_map(|e| match e {
        GameEvent::SudokuResolved { correct, grid_size, constraint_violations, .. } =>
            Some((*correct, *grid_size, *constraint_violations)),
        _ => None,
    }).expect(&format!("expected SudokuResolved; got: {:?}", events));
    assert_eq!(resolved, (true, grid, 0),
        "solving by the known solution resolves correct with no violations");
    assert_eq!(h.game.dum_dums, start_dums + 1, "solving a sudoku awards a dum dum");
    assert_eq!(h.game.state, GameState::Playing);
}

#[test]
fn shopkeeper_sells_a_cosmetic_via_embedded_subtraction() {
    let mut h = Harness::new(7);
    h.start_dev_game();
    h.walk_to_npc(NpcKind::Shopkeeper);
    h.interact();
    assert_eq!(h.game.state, GameState::InteractionMenu, "shopkeeper should offer a menu");

    let start = h.game.dum_dums; // dev game starts at 20
    h.select_option("shop");
    h.wait_until(|g| g.state == GameState::Shop);

    let mark = h.mark();
    h.buy_shop_item("hat"); // costs 3 → solve 20 - 3 = 17

    assert_eq!(h.game.dum_dums, start - 3, "buying the hat spends its cost");
    let events = h.events_since(mark);
    let spent = events.iter().find_map(|e| match e {
        GameEvent::DumDumsSpent { amount, item } => Some((*amount, item.clone())),
        _ => None,
    }).expect(&format!("expected DumDumsSpent; got: {:?}", events));
    assert_eq!(spent, (3, "hat".to_string()));

    h.close_shop();
    assert_eq!(h.game.state, GameState::Playing);
}

/// Swag is bought once and worn by whoever you like: buy a hat at Bolt's, hand
/// it to Tali, and it stays hers even after somebody else becomes the buddy.
#[test]
fn swag_bought_at_bolts_can_be_handed_to_a_buddy_and_stays_theirs() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;

    let mut h = Harness::new(11);
    h.start_dev_game();

    // Buy a hat (the dev map's Bolt runs the same shop as the real one).
    h.walk_to_npc(NpcKind::Shopkeeper);
    h.interact();
    h.select_option("shop");
    h.wait_until(|g| g.state == GameState::Shop);
    h.buy_shop_item("hat");
    h.close_shop();
    assert!(h.game.player_swag().contains("hat"), "the kid should be wearing the hat");

    // Off to the house, where the kids accept presents.
    h.game.map = Map::home();
    h.game.npcs = npc_mod::npcs_for_map("home");
    h.game.npcs_offstage.clear();
    h.game.player.tile_x = 5;
    h.game.player.tile_y = 3;
    h.game.player.x = 5.0 * 48.0;
    h.game.player.y = 3.0 * 48.0;
    h.game.player.target_x = h.game.player.x;
    h.game.player.target_y = h.game.player.y;
    h.game.player.moving = false;

    // Hand the hat to Tali.
    h.walk_to_npc(NpcKind::Kid1);
    h.interact();
    let mark = h.mark();
    h.select_option("swag");
    h.wait_until(|g| g.state == GameState::Swag);
    h.give_swag("hat");
    h.close_swag();

    let events = h.events_since(mark);
    let given = events.iter().find_map(|e| match e {
        GameEvent::SwagGiven { item, recipient } => Some((item.clone(), recipient.clone())),
        _ => None,
    }).unwrap_or_else(|| panic!("expected SwagGiven; got: {events:?}"));
    assert_eq!(given, ("hat".to_string(), "kid_1".to_string()));
    assert!(h.game.swag_worn_by("kid_1").contains("hat"), "Tali should be wearing the hat");
    assert!(h.game.player_swag().is_empty(),
        "the kid handed it over, so they aren't wearing it any more");

    // Recruit Tali, then swap her out for Noa. The hat is Tali's for keeps.
    h.walk_to_npc(NpcKind::Kid1);
    h.interact();
    h.select_option("give");
    h.finish_dialogue();
    assert_eq!(h.game.current_buddy_id(), "kid_1", "a Dum Dum recruits Tali");

    h.walk_to_npc(NpcKind::Kid2);
    h.interact();
    h.select_option("give");
    h.finish_dialogue();
    assert_eq!(h.game.current_buddy_id(), "kid_2", "Noa takes over as buddy");
    assert!(h.game.swag_worn_by("kid_1").contains("hat"),
        "Tali keeps her hat after being swapped out");
    assert!(h.game.swag_worn_by("kid_2").is_empty(), "Noa hasn't been given anything");
}

/// The heading on the Give-Swag panel, as the kid reads it.
fn swag_title(h: &Harness) -> String {
    h.game.ui_views(common::SCREEN).swag.expect("swag panel open").title
}

/// Everyone in Color Change wears their own colour: hand it to Tali and pick
/// hers, buy yourself another in a different colour, and Tali's stays put.
#[test]
fn a_buddy_keeps_the_colour_picked_for_them() {
    use robot_buddy_domain::economy::wardrobe::PLAYER;

    let mut h = Harness::new(21);
    h.start_dev_game();
    h.game.dum_dums = 40;
    let dev_spot = (h.game.player.tile_x, h.game.player.tile_y);

    // Buy Color Change at Bolt's and go red.
    h.walk_to_npc(NpcKind::Shopkeeper);
    h.interact();
    h.select_option("shop");
    h.wait_until(|g| g.state == GameState::Shop);
    h.buy_shop_item("color_change");
    h.pick_shop_color("red");
    h.close_shop();
    assert_eq!(h.game.outfit_color(PLAYER), "red");

    // Hand it to Tali: the swatches come up for HER.
    h.visit_map("home", 5, 3);
    h.walk_to_npc(NpcKind::Kid1);
    h.interact();
    h.select_option("swag");
    h.wait_until(|g| g.state == GameState::Swag);
    h.give_swag("color_change");
    assert_eq!(swag_title(&h), "What color for Tali?");
    let pick = h.game.swag_model().unwrap().picking.map(|p| p.current);
    assert_eq!(pick, Some(common::outfit_color_index("red")), "the shirt arrives in the colour it was");
    let mark = h.mark();
    h.pick_swag_color("teal");
    h.close_swag();
    assert!(h.events_since(mark).iter().any(|e| matches!(e,
        GameEvent::OutfitColorPicked { wearer, color } if wearer == "kid_1" && color == "teal")));
    assert_eq!(h.game.outfit_color("kid_1"), "teal");
    assert_eq!(h.game.outfit_color(PLAYER), "red", "picking Tali's colour isn't picking the kid's");

    // Back to Bolt for another one, in gold this time.
    h.visit_map("dev", dev_spot.0, dev_spot.1);
    h.walk_to_npc(NpcKind::Shopkeeper);
    h.interact();
    h.select_option("shop");
    h.wait_until(|g| g.state == GameState::Shop);
    h.buy_shop_item("color_change");
    h.pick_shop_color("gold");
    h.close_shop();

    assert_eq!(h.game.outfit_color(PLAYER), "gold");
    assert_eq!(h.game.outfit_color("kid_1"), "teal", "Tali keeps her teal");
}

/// A buddy wearing Color Change can have a new colour whenever the kid likes;
/// a buddy who isn't wearing it isn't offered one, and nobody else changes.
#[test]
fn new_colour_is_offered_to_a_buddy_in_color_change_and_recolours_only_them() {
    use robot_buddy_domain::economy::wardrobe::{WardrobeAction, PLAYER};

    let mut h = Harness::new(22);
    h.start_dev_game();
    h.visit_map("home", 5, 3);
    // Tali already has Color Change (in red, like the kid's).
    h.game.dress(WardrobeAction::put_on(PLAYER, "color_change"));
    h.game.dress(WardrobeAction::set_color(PLAYER, "red"));
    h.game.dress(WardrobeAction::hand_over(PLAYER, "kid_1", "color_change"));
    h.game.dress(WardrobeAction::put_on(PLAYER, "color_change"));

    h.walk_to_npc(NpcKind::Kid2);
    h.interact();
    assert!(!h.game.menu_options.iter().any(|o| o.option_type == "recolor"),
        "Noa isn't wearing Color Change, so there's no colour to change");
    h.select_option("talk");
    h.finish_dialogue();

    h.walk_to_npc(NpcKind::Kid1);
    h.interact();
    let option = h.game.menu_options.iter().find(|o| o.option_type == "recolor")
        .expect("Tali in Color Change is offered a new colour");
    assert_eq!(option.label, "New color?");
    h.select_option("recolor");
    h.wait_until(|g| g.state == GameState::Swag);
    assert_eq!(swag_title(&h), "What color for Tali?");
    h.pick_swag_color("green");
    h.close_swag();

    assert_eq!(h.game.outfit_color("kid_1"), "green");
    assert_eq!(h.game.outfit_color(PLAYER), "red", "the kid's own shirt stays red");
    assert!(h.game.swag_worn_by("kid_1").contains("color_change"), "recolouring isn't taking it off");
}

/// You can't stand next to a buddy you're sitting on, so reaching out over the
/// mount's nose opens their menu — the only way to dress up Echo or Chompy.
#[test]
fn a_mount_can_be_dressed_up_from_its_own_saddle() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;
    use robot_buddy_game::input::KeyCode;

    let mut h = Harness::new(13);
    h.start_dev_game();
    h.game.map = Map::home();
    h.game.npcs = npc_mod::npcs_for_map("home");
    h.game.npcs.clear(); // nobody else in reach; the mount is the only target
    h.game.npcs_offstage.clear();

    let mut echo = npc_mod::npcs_for_map("reef").into_iter()
        .find(|n| n.kind == NpcKind::Dolphin)
        .expect("reef roster should contain Echo");
    echo.start_following();
    h.game.companion = Some(echo);
    h.game.sparky_parked = true;

    // Wearing something is what puts "Give Swag" on the menu.
    h.game.dress(robot_buddy_domain::economy::wardrobe::WardrobeAction::put_on(
        robot_buddy_domain::economy::wardrobe::PLAYER, "hat"));

    // Face a wall — no NPC, no Sparky — and reach out anyway.
    h.press(KeyCode::Up);
    h.interact();
    assert_eq!(h.game.state, GameState::InteractionMenu,
        "riding a buddy should let you talk to them");

    // Talking works too — the mount isn't in the roster, so this only lands if
    // the companion is consulted for dialogue.
    h.select_option("talk");
    assert!(h.game.is_dialogue_active(), "Echo should say something from under you");
    h.finish_dialogue();

    h.interact();
    h.select_option("swag");
    h.wait_until(|g| g.state == GameState::Swag);
    assert_eq!(h.game.active_swag().unwrap().recipient_id, "dolphin",
        "the menu should be aimed at the mount underneath");
    h.give_swag("hat");
    h.close_swag();
    assert!(h.game.swag_worn_by("dolphin").contains("hat"),
        "Echo should be wearing the hat she was handed from her own back");
}

#[test]
fn click_to_walk_routes_the_player_toward_the_tapped_tile() {
    let mut h = Harness::new(7);
    h.start_dev_game();
    let start = (h.game.player.tile_x, h.game.player.tile_y);
    let (w, ht) = (h.game.map.width, h.game.map.height);

    // Pick the farthest reachable tile within a small radius — a real multi-tile
    // path that the BFS router can actually solve over the dev map.
    let mut target = start;
    let mut best = 0usize;
    for r in start.1.saturating_sub(4)..=(start.1 + 4).min(ht - 1) {
        for c in start.0.saturating_sub(4)..=(start.0 + 4).min(w - 1) {
            let goal = (c, r);
            if goal == start {
                continue;
            }
            let walkable = |cc: usize, rr: usize| !h.game.map.is_solid(cc, rr);
            if let Some(p) = robot_buddy_game::pathfinding::find_path(start, goal, w, ht, walkable) {
                if p.len() > best {
                    best = p.len();
                    target = goal;
                }
            }
        }
    }
    assert!(best > 0, "expected a reachable tile near the player");

    let manhattan = |a: (usize, usize), b: (usize, usize)| {
        (a.0 as i32 - b.0 as i32).unsigned_abs() + (a.1 as i32 - b.1 as i32).unsigned_abs()
    };
    let before = manhattan(start, target);

    h.click_tile(target.0, target.1);
    h.advance(300); // ~16 frames/tile; plenty to traverse a few tiles

    let now = (h.game.player.tile_x, h.game.player.tile_y);
    assert_ne!(now, start, "a tap should set the player walking");
    assert!(
        manhattan(now, target) < before,
        "the player should end up closer to the tapped tile (start {:?}, now {:?}, target {:?})",
        start, now, target,
    );
}

#[test]
fn tapping_an_npc_walks_over_and_auto_interacts() {
    let mut h = Harness::new(7);
    h.start_dev_game();
    // Stand next to Sage first (reliable), then tap Sage — arrival should fire
    // the interaction automatically (Sage is a puzzler → the menu opens), no
    // separate Space press.
    h.walk_to_npc(NpcKind::Sage);
    let sage = h.game.npcs.iter().find(|n| n.kind == NpcKind::Sage)
        .map(|n| (n.entity.tile_x, n.entity.tile_y))
        .expect("Sage on the dev map");

    h.click_tile(sage.0, sage.1);
    h.wait_until(|g| g.state == GameState::InteractionMenu);

    let p = (h.game.player.tile_x, h.game.player.tile_y);
    let dist = (p.0 as i32 - sage.0 as i32).abs() + (p.1 as i32 - sage.1 as i32).abs();
    assert_eq!(dist, 1, "player should be standing next to Sage when it auto-interacts");
}

#[test]
fn parent_overlay_toggles_feature_flags_in_game() {
    use robot_buddy_game::ui::settings_overlay::Feature;
    let mut h = Harness::new(7);
    h.start_dev_game();
    assert!(!h.game.features.encounters);
    assert!(!h.game.features.quest);

    // Open settings → reveal the parent section → flip two features on.
    h.open_settings();
    h.click_parent_options();
    h.toggle_feature_in_settings(Feature::Encounters);
    assert!(h.game.features.encounters, "parent overlay should enable encounters");
    h.toggle_feature_in_settings(Feature::Quest);
    assert!(h.game.features.quest, "parent overlay should enable quests");

    // Toggling again turns it back off (it's a real toggle).
    h.toggle_feature_in_settings(Feature::Encounters);
    assert!(!h.game.features.encounters, "toggling again disables it");
}

/// A parent can slow the arcade down without changing what the kid is asked.
/// The dial lives behind "Parent options" — the child never sees a speed label.
#[test]
fn the_parent_panel_sets_the_arcade_pace_and_it_sticks() {
    use robot_buddy_domain::types::GamePace;

    let mut h = Harness::new(7);
    h.start_dev_game();
    assert_eq!(h.game.game_pace, GamePace::Steady, "saves start at the shipped pace");

    h.open_settings();
    h.click_parent_options();
    h.set_arcade_pace(GamePace::Relaxed);
    assert_eq!(h.game.game_pace, GamePace::Relaxed, "the parent panel sets the pace");

    // It's a picker, not a toggle — you can go back up again.
    h.set_arcade_pace(GamePace::Brisk);
    assert_eq!(h.game.game_pace, GamePace::Brisk);
    h.set_arcade_pace(GamePace::Relaxed);

    assert_eq!(h.game.game_pace, GamePace::Relaxed);
}

/// The pace dial changes how long a kid has to think, never which numbers they
/// get — a kid who can do the maths but not at speed shouldn't be moved down.
#[test]
fn a_relaxed_arcade_is_slower_but_asks_the_same_maths() {
    use robot_buddy_domain::types::GamePace;
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;

    let launch = |pace: GamePace| {
        let mut h = Harness::new(31);
        h.start_dev_game();
        h.game.game_pace = pace;
        h.game.map = Map::goyish_map();
        h.game.npcs = npc_mod::npcs_for_map("goyish_map");
        h.game.npcs_offstage.clear();
        h.game.sparky_parked = true;
        h.warp_to(6, 4); // just below Blaster Bubbe's cabinet
        h.walk_to_npc(NpcKind::ArcadeAlien);
        h.interact();
        h.wait_until(|g| g.state == GameState::Shooter);
        let s = h.game.active_shooter().expect("the cabinet should be running");
        (s.session.drift_speed, s.session.target, s.session.aliens.len())
    };

    let (steady_drift, steady_target, steady_count) = launch(GamePace::Steady);
    let (relaxed_drift, relaxed_target, relaxed_count) = launch(GamePace::Relaxed);

    assert!(relaxed_drift < steady_drift, "Relaxed has to actually be slower");
    assert_eq!(relaxed_target, steady_target, "same bond total — the maths is untouched");
    assert_eq!(relaxed_count, steady_count, "same number of aliens");
}

#[test]
fn dev_toggle_flips_the_quest_flag() {
    use robot_buddy_game::input::KeyCode;
    let mut h = Harness::new(7);
    h.start_dev_game();
    assert!(!h.game.features.quest, "quests default OFF");
    h.walk_to(2, 9);
    h.step_through_portal(KeyCode::Left, "control");
    h.walk_to_npc(NpcKind::CtrlToggleQuest);
    h.interact();
    h.wait_until(|g| g.state == GameState::Dialogue);
    assert!(h.game.features.quest, "dev knob should enable quests");
}

#[test]
fn dev_quest_runs_to_completion_with_embedded_math() {
    use robot_buddy_game::input::KeyCode;
    let mut h = Harness::new(7);
    h.start_dev_game();
    h.walk_to(2, 9);
    h.step_through_portal(KeyCode::Left, "control");
    h.walk_to_npc(NpcKind::CtrlStartQuest);

    let mark = h.mark();
    let start = h.game.dum_dums;
    h.interact();
    h.wait_until(|g| g.state == GameState::Quest);
    assert!(h.game.active_quest().is_some(), "a quest should be running");

    h.play_quest();
    assert_eq!(h.game.state, GameState::Playing, "finishing the quest returns to play");
    let events = h.events_since(mark);
    assert!(
        events.iter().any(|e| matches!(e, GameEvent::QuestCompleted)),
        "expected QuestCompleted; got: {:?}", events,
    );
    assert_eq!(h.game.dum_dums, start + 3, "the welcome quest pays out 3 Dum Dums");
}


#[test]
fn dev_toggle_flips_the_encounters_flag() {
    use robot_buddy_game::input::KeyCode;
    let mut h = Harness::new(7);
    h.start_dev_game();
    assert!(!h.game.features.encounters, "encounters default OFF (suite + normal play unaffected)");

    h.walk_to(2, 9);
    h.step_through_portal(KeyCode::Left, "control");
    h.walk_to_npc(NpcKind::CtrlToggleEncounters);
    h.interact();
    h.wait_until(|g| g.state == GameState::Dialogue);
    assert!(h.game.features.encounters, "the dev knob should enable encounters for playtesting");
}

#[test]
fn dev_trigger_fires_and_routes_an_encounter() {
    use robot_buddy_game::input::KeyCode;
    let mut h = Harness::new(7);
    h.start_dev_game();
    h.walk_to(2, 9);
    h.step_through_portal(KeyCode::Left, "control");
    h.walk_to_npc(NpcKind::CtrlTriggerEncounter);

    let mark = h.mark();
    h.interact();
    let events = h.events_since(mark);
    assert!(
        events.iter().any(|e| matches!(e, GameEvent::EncounterTriggered { .. })),
        "expected an EncounterTriggered event; got: {:?}", events,
    );
    // Encounters route to dialogue (flavor / sighting / found-dum-dum) or a challenge.
    assert!(
        matches!(h.game.state, GameState::Dialogue | GameState::Challenge),
        "encounter should open dialogue or a challenge, got {:?}", h.game.state,
    );
}

#[test]
fn kenken_intro_shows_on_first_puzzle_only() {
    let mut h = Harness::new(7);
    h.start_dev_game();
    assert!(!h.game.profile.kenken_intro_seen,
        "fresh dev profile should not have seen the intro");

    h.walk_to_npc(NpcKind::Sage);
    h.interact();
    h.select_option("puzzle");
    h.wait_until(|g| g.state == GameState::KenKen);

    let step = h.game.active_kenken().unwrap().intro_step;
    assert_eq!(step, Some(0), "first KenKen should start at intro step 0");

    h.skip_kenken_intro();
    assert!(h.game.profile.kenken_intro_seen,
        "finishing the intro should flip the profile flag");
    assert_eq!(h.game.active_kenken().unwrap().intro_step, None);

    h.solve_kenken_correctly();

    // Second KenKen — no intro this time.
    h.walk_to_npc(NpcKind::Sage);
    h.interact();
    h.select_option("puzzle");
    h.wait_until(|g| g.state == GameState::KenKen);
    assert_eq!(h.game.active_kenken().unwrap().intro_step, None,
        "second KenKen should skip the intro");
}

#[test]
fn kenken_hint_marks_resolution_as_hint_used() {
    let mut h = Harness::new(7);
    h.start_dev_game();
    h.walk_to_npc(NpcKind::Sage);
    h.interact();
    h.select_option("puzzle");
    h.wait_until(|g| g.state == GameState::KenKen);

    // One hint, then solve the rest.
    h.request_kenken_hint();
    let mark = h.mark();
    h.solve_kenken_correctly();

    let events = h.events_since(mark);
    let hints_used = events.iter().find_map(|e| match e {
        GameEvent::KenKenResolved { hints_used, .. } => Some(*hints_used),
        _ => None,
    }).expect(&format!("expected KenKenResolved; got: {:?}", events));
    assert_eq!(hints_used, 1, "one hint button click should record one hint");
}

#[test]
fn control_room_band_knob_cycles_math_band() {
    use robot_buddy_game::input::KeyCode;
    let mut h = Harness::new(7);
    h.start_dev_game();

    // Door tile is at (1, 9). Walk to the tile next to it, then step onto it.
    h.walk_to(2, 9);
    let mark = h.mark();
    h.step_through_portal(KeyCode::Left, "control");
    let events = h.events_since(mark);
    assert!(
        events.iter().any(|e| matches!(e,
            GameEvent::MapTransitioned { to, .. } if to == "control")),
        "expected MapTransitioned to 'control'; got: {:?}", events,
    );

    let before = h.game.profile.math_band;
    h.walk_to_npc(NpcKind::CtrlBand);
    h.interact();
    h.wait_until(|g| g.state == GameState::Dialogue);
    h.finish_dialogue();
    h.wait_until(|g| g.state == GameState::Playing);
    let after = h.game.profile.math_band;
    let expected = if before >= 10 { 1 } else { before + 1 };
    assert_eq!(after, expected,
        "ctrl_band should cycle math_band: {} → {}", before, after);
}

#[test]
fn control_room_intro_reset_replays_kenken_intro() {
    let mut h = Harness::new(7);
    h.start_dev_game();

    // Mark intro as already-seen by walking through it once.
    h.walk_to_npc(NpcKind::Sage);
    h.interact();
    h.select_option("puzzle");
    h.wait_until(|g| g.state == GameState::KenKen);
    h.skip_kenken_intro();
    assert!(h.game.profile.kenken_intro_seen);
    h.solve_kenken_correctly();

    // Walk to control room and reset the intro flag.
    h.walk_to(2, 9);
    h.step_through_portal(robot_buddy_game::input::KeyCode::Left, "control");
    h.walk_to_npc(NpcKind::CtrlIntroReset);
    h.interact();
    h.wait_until(|g| g.state == GameState::Dialogue);
    h.finish_dialogue();
    h.wait_until(|g| g.state == GameState::Playing);

    assert!(!h.game.profile.kenken_intro_seen,
        "ctrl_intro_reset should clear the intro flag");
}

#[test]
fn wandering_npc_walking_onto_portal_transfers_to_destination_map() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;

    // The home map has Kid1 (a wanderer) and a portal at (4,6) that leads
    // back to the overworld. Driving Kid1 onto that tile should pull them out
    // of `npcs` and stash them under `npcs_offstage["overworld"]` so the next
    // visit to the overworld brings the kid along.
    let mut h = Harness::new(1);
    h.start_dev_game();

    // Warp to the home map directly. Going dev → overworld → home would
    // require completing intake and walking many screens; nothing about the
    // portal-transfer logic depends on how we got there, so cheat the
    // setup. We re-spawn home's default NPC roster, clear any leftover
    // offstage state from the dev game, and put the player well clear of
    // the door tile so nothing fires the player-portal handler mid-test.
    h.game.map = Map::home();
    h.game.npcs = npc_mod::npcs_for_map("home");
    h.game.npcs_offstage.clear();
    h.game.player.tile_x = 5;
    h.game.player.tile_y = 3;
    h.game.player.x = 5.0 * 48.0;
    h.game.player.y = 3.0 * 48.0;
    h.game.player.target_x = h.game.player.x;
    h.game.player.target_y = h.game.player.y;
    h.game.player.moving = false;
    // Park Sparky on a benign tile so his follow logic doesn't bumble around.
    h.game.sparky.entity.tile_x = 6;
    h.game.sparky.entity.tile_y = 3;
    h.game.sparky.entity.x = 6.0 * 48.0;
    h.game.sparky.entity.y = 3.0 * 48.0;
    h.game.sparky.entity.target_x = h.game.sparky.entity.x;
    h.game.sparky.entity.target_y = h.game.sparky.entity.y;
    h.game.sparky.entity.moving = false;

    // Place Kid1 on the tile next to the door and start the slide onto the
    // portal. The animation runs each frame; once Kid1's pixels reach the
    // tile, `handle_npc_portals` should pick them up via the just-arrived
    // signal and teleport them.
    let kid_idx = h.game.npcs.iter()
        .position(|n| n.kind == NpcKind::Kid1)
        .expect("home should spawn a Kid1");
    {
        let n = &mut h.game.npcs[kid_idx];
        n.entity.tile_x = 4;
        n.entity.tile_y = 5;
        n.entity.x = 4.0 * 48.0;
        n.entity.y = 5.0 * 48.0;
        n.entity.target_x = n.entity.x;
        n.entity.target_y = n.entity.y;
        n.entity.moving = false;
        n.entity.start_move(4, 6); // step onto the (4,6) home → overworld portal
    }

    // 30 frames covers a full tile slide (~14 frames) plus the arrival frame.
    h.advance(30);

    assert!(
        !h.game.npcs.iter().any(|n| n.kind == NpcKind::Kid1),
        "Kid1 should be gone from the home roster after the portal transfer; current: {:?}",
        h.game.npcs.iter().map(|n| n.kind).collect::<Vec<_>>(),
    );
    let stash = h.game.npcs_offstage.get("overworld")
        .expect("expected an overworld stash after Kid1's transfer");
    assert!(
        stash.iter().any(|n| n.kind == NpcKind::Kid1),
        "Kid1 should now live in npcs_offstage['overworld']; got kinds: {:?}",
        stash.iter().map(|n| n.kind).collect::<Vec<_>>(),
    );
    // After teleport the kid's home tether re-anchors at the destination so
    // they hover near the portal exit instead of trying to drift back across
    // the map. The overworld home portal lands the player at (5,8); Kid1's
    // landing tile may be displaced if blocked, but should be near (5,8).
    let landed = stash.iter().find(|n| n.kind == NpcKind::Kid1).unwrap();
    assert_eq!((landed.home_tx, landed.home_ty),
        (landed.entity.tile_x, landed.entity.tile_y),
        "transfer should re-anchor home tether to the new location");
}

#[test]
fn player_portaling_onto_offstage_npc_displaces_them() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;
    use robot_buddy_game::input::KeyCode;

    // Realistic block-prevention scenario: a wanderer walks through a portal
    // and lingers on its arrival tile. Later the player follows through that
    // same portal — without intervention they'd land on the kid's head.
    // `handle_portal` calls `displace_npcs_at` on the destination tile to
    // bounce the kid to a nearby free tile.
    let mut h = Harness::new(1);
    h.start_dev_game();

    // Set up: player on home, ready to step through (4,6) → overworld (5,8).
    // The overworld stash gets pre-seeded with Kid1 squatting on (5,8).
    h.game.map = Map::home();
    h.game.npcs = npc_mod::npcs_for_map("home");
    h.game.npcs_offstage.clear();
    let mut over_npcs = npc_mod::npcs_for_map("overworld");
    let mut kid1 = h.game.npcs.iter()
        .find(|n| n.kind == NpcKind::Kid1)
        .expect("home spawns a Kid1 we can clone")
        .clone();
    kid1.entity.tile_x = 5;
    kid1.entity.tile_y = 8;
    kid1.entity.x = 5.0 * 48.0;
    kid1.entity.y = 8.0 * 48.0;
    kid1.entity.target_x = kid1.entity.x;
    kid1.entity.target_y = kid1.entity.y;
    kid1.entity.moving = false;
    kid1.home_tx = 5;
    kid1.home_ty = 8;
    over_npcs.push(kid1);
    h.game.npcs_offstage.insert("overworld".into(), over_npcs);

    // Pull Kid1 out of the home roster so we don't double-count.
    h.game.npcs.retain(|n| n.kind != NpcKind::Kid1);

    // Park player just above the door, Sparky out of the way.
    h.game.player.tile_x = 4;
    h.game.player.tile_y = 5;
    h.game.player.x = 4.0 * 48.0;
    h.game.player.y = 5.0 * 48.0;
    h.game.player.target_x = h.game.player.x;
    h.game.player.target_y = h.game.player.y;
    h.game.player.moving = false;
    h.game.sparky.entity.tile_x = 5;
    h.game.sparky.entity.tile_y = 5;
    h.game.sparky.entity.x = 5.0 * 48.0;
    h.game.sparky.entity.y = 5.0 * 48.0;
    h.game.sparky.entity.target_x = h.game.sparky.entity.x;
    h.game.sparky.entity.target_y = h.game.sparky.entity.y;
    h.game.sparky.entity.moving = false;

    // Step through the door. Portal swaps maps, displaces any NPC on (5,8).
    h.step_through_portal(KeyCode::Down, "overworld");

    assert_eq!((h.game.player.tile_x, h.game.player.tile_y), (5, 8),
        "player should land at the overworld portal exit");
    let kid = h.game.npcs.iter().find(|n| n.kind == NpcKind::Kid1)
        .expect("Kid1 should now be on overworld (came along via the stash)");
    assert_ne!(
        (kid.entity.tile_x, kid.entity.tile_y), (5, 8),
        "displace_npcs_at should bounce Kid1 off the player's arrival tile",
    );
}

#[test]
fn pushing_a_wandering_kid_shoves_them_one_tile_and_player_takes_their_spot() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;
    use robot_buddy_game::input::KeyCode;

    // Wandering NPCs are tagged `Solidity::PushableAfter(0.18)` in the
    // resolver snapshot. Holding direction into one for ~0.18s should pop
    // them one tile in that direction and slide the player onto their spot.
    let mut h = Harness::new(1);
    h.start_dev_game();

    // Switch to the home map directly. Same trick as
    // `wandering_npc_walking_onto_portal_transfers_to_destination_map`:
    // the push behavior doesn't depend on the journey to home, only on the
    // map's layout (open WoodFloor corridor along row 5).
    h.game.map = Map::home();
    h.game.npcs = npc_mod::npcs_for_map("home");
    h.game.npcs_offstage.clear();

    // Park Sparky in a corner so his follow path can't wander into the
    // push corridor and block (5,5).
    h.game.sparky.entity.tile_x = 1;
    h.game.sparky.entity.tile_y = 1;
    h.game.sparky.entity.x = 1.0 * 48.0;
    h.game.sparky.entity.y = 1.0 * 48.0;
    h.game.sparky.entity.target_x = h.game.sparky.entity.x;
    h.game.sparky.entity.target_y = h.game.sparky.entity.y;
    h.game.sparky.entity.moving = false;

    // Pin Kid1 at (4,5) and freeze their wander roll so the only force that
    // moves them is the player's push.
    let kid_idx = h.game.npcs.iter()
        .position(|n| n.kind == NpcKind::Kid1)
        .expect("home spawns a Kid1");
    {
        let n = &mut h.game.npcs[kid_idx];
        n.entity.tile_x = 4;
        n.entity.tile_y = 5;
        n.entity.x = 4.0 * 48.0;
        n.entity.y = 5.0 * 48.0;
        n.entity.target_x = n.entity.x;
        n.entity.target_y = n.entity.y;
        n.entity.moving = false;
        n.wander_cooldown = 9999.0;
    }
    // Kid2 and Mommy could wander into / sit on the push destination —
    // park them well clear and freeze their cooldowns too.
    for n in h.game.npcs.iter_mut() {
        if n.kind == NpcKind::Kid1 { continue; }
        n.entity.tile_x = 1;
        n.entity.tile_y = 2;
        n.entity.x = 1.0 * 48.0;
        n.entity.y = 2.0 * 48.0;
        n.entity.target_x = n.entity.x;
        n.entity.target_y = n.entity.y;
        n.entity.moving = false;
        n.wander_cooldown = 9999.0;
    }

    // Player at (3,5), facing the kid at (4,5). Push will send the kid to
    // (5,5) — clear WoodFloor — and slide the player onto (4,5).
    h.game.player.tile_x = 3;
    h.game.player.tile_y = 5;
    h.game.player.x = 3.0 * 48.0;
    h.game.player.y = 5.0 * 48.0;
    h.game.player.target_x = h.game.player.x;
    h.game.player.target_y = h.game.player.y;
    h.game.player.moving = false;

    // Lean Right. Pressure builds at dt=1/60 per frame; threshold 0.18s
    // is ~11 frames of holding before the push fires. tile_x/tile_y update
    // the instant `start_move` runs, so we don't need to wait for the slide
    // to finish — but we DO need to stop before the player settles and a
    // second lean rolls into a second push (~27 frames per cycle). 25 is in
    // the safe middle.
    for _ in 0..25 {
        h.hold(KeyCode::Right);
    }

    let kid = h.game.npcs.iter().find(|n| n.kind == NpcKind::Kid1)
        .expect("Kid1 still on home map after push");
    assert_eq!((kid.entity.tile_x, kid.entity.tile_y), (5, 5),
        "Kid1 should be shoved one tile right of their original (4,5) spot");
    assert_eq!((h.game.player.tile_x, h.game.player.tile_y), (4, 5),
        "player should now sit on Kid1's old tile (4,5)");
}

#[test]
fn npc_mid_slide_does_not_overshoot_when_a_huge_dt_arrives() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;

    // In the browser, a backgrounded tab can pause requestAnimationFrame for
    // seconds; when it resumes, the engine reports a single huge dt for that
    // frame. `move_toward_target` advances pixels by MOVE_SPEED * dt — without
    // a clamp, an NPC mid-slide flies hundreds of tiles past their target and
    // then "ghost walks" back at normal speed on subsequent normal-dt frames.
    let mut h = Harness::new(1);
    h.start_dev_game();

    h.game.map = Map::home();
    h.game.npcs = npc_mod::npcs_for_map("home");
    h.game.npcs_offstage.clear();

    let kid_idx = h.game.npcs.iter()
        .position(|n| n.kind == NpcKind::Kid1)
        .expect("home spawns a Kid1");
    {
        let n = &mut h.game.npcs[kid_idx];
        n.entity.tile_x = 4;
        n.entity.tile_y = 5;
        n.entity.x = 4.0 * 48.0;
        n.entity.y = 5.0 * 48.0;
        n.entity.target_x = n.entity.x;
        n.entity.target_y = n.entity.y;
        n.entity.moving = false;
        n.wander_cooldown = 9999.0;
    }
    // Manually start a slide one tile right. (5,5) is open WoodFloor.
    h.game.npcs[kid_idx].entity.start_move(5, 5);

    // One frame with a 30-second dt (tab was hidden ~30s, then refocused).
    // tile_x already updated to (5,5); target_x = 5 * 48 = 240. The kid is
    // mid-pixel-slide somewhere short of 240. With unbounded step the kid
    // would zoom past target by thousands of pixels.
    h.game.step(&robot_buddy_game::input::FrameInput::empty(), 30.0, common::SCREEN);

    let kid = &h.game.npcs[kid_idx];
    assert_eq!((kid.entity.tile_x, kid.entity.tile_y), (5, 5),
        "tile coords should still reflect the destination");
    let target_px = (5.0 * 48.0, 5.0 * 48.0);
    assert!(
        (kid.entity.x - target_px.0).abs() < 0.5
            && (kid.entity.y - target_px.1).abs() < 0.5,
        "after a huge dt the kid should be snapped to the target tile, not \
         overshooting it. target=({}, {}), got=({}, {})",
        target_px.0, target_px.1, kid.entity.x, kid.entity.y,
    );
    assert!(!kid.entity.moving,
        "snapping to target should also clear `moving`, otherwise the next \
         normal frame will see dist≈0 and idle correctly but the entity will \
         look 'stuck on' for one extra render");
}

#[test]
fn pushing_a_wandering_kid_onto_a_portal_transfers_them() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;
    use robot_buddy_game::input::KeyCode;

    // Push and the NPC-portal handler need to compose. Pushing a kid onto a
    // portal tile should transfer them to the destination map's stash, same
    // as if they'd wandered there on their own. Player and pushee slide for
    // the same number of frames and arrive together — the arrival bookkeeping
    // has to handle that without dropping the NPC's portal trigger.
    let mut h = Harness::new(1);
    h.start_dev_game();

    h.game.map = Map::home();
    h.game.npcs = npc_mod::npcs_for_map("home");
    h.game.npcs_offstage.clear();

    h.game.sparky.entity.tile_x = 1;
    h.game.sparky.entity.tile_y = 1;
    h.game.sparky.entity.x = 1.0 * 48.0;
    h.game.sparky.entity.y = 1.0 * 48.0;
    h.game.sparky.entity.target_x = h.game.sparky.entity.x;
    h.game.sparky.entity.target_y = h.game.sparky.entity.y;
    h.game.sparky.entity.moving = false;

    // Park Kid1 right next to the home → overworld door at (4,6). One push
    // east lands them on the portal.
    let kid_idx = h.game.npcs.iter()
        .position(|n| n.kind == NpcKind::Kid1)
        .expect("home spawns a Kid1");
    {
        let n = &mut h.game.npcs[kid_idx];
        n.entity.tile_x = 3;
        n.entity.tile_y = 6;
        n.entity.x = 3.0 * 48.0;
        n.entity.y = 6.0 * 48.0;
        n.entity.target_x = n.entity.x;
        n.entity.target_y = n.entity.y;
        n.entity.moving = false;
        n.wander_cooldown = 9999.0;
    }
    for n in h.game.npcs.iter_mut() {
        if n.kind == NpcKind::Kid1 { continue; }
        n.entity.tile_x = 1;
        n.entity.tile_y = 2;
        n.entity.x = 1.0 * 48.0;
        n.entity.y = 2.0 * 48.0;
        n.entity.target_x = n.entity.x;
        n.entity.target_y = n.entity.y;
        n.entity.moving = false;
        n.wander_cooldown = 9999.0;
    }

    // Player at (2,6), pushing Right.
    h.game.player.tile_x = 2;
    h.game.player.tile_y = 6;
    h.game.player.x = 2.0 * 48.0;
    h.game.player.y = 6.0 * 48.0;
    h.game.player.target_x = h.game.player.x;
    h.game.player.target_y = h.game.player.y;
    h.game.player.moving = false;

    // Pressure build is ~11 frames; once the push fires both entities are
    // mid-step and ignore further input. Release as soon as the push triggers
    // so the player doesn't follow the kid onto the portal in a chain push.
    for _ in 0..12 {
        h.hold(KeyCode::Right);
    }
    // Idle through the slide + portal-handler arrival.
    h.advance(20);

    assert_eq!(h.game.map.id, "home",
        "player should still be on home — only the kid crossed the portal");
    assert!(
        !h.game.npcs.iter().any(|n| n.kind == NpcKind::Kid1),
        "Kid1 should have left the home roster after being pushed onto the portal; \
         current kinds: {:?}",
        h.game.npcs.iter().map(|n| n.kind).collect::<Vec<_>>(),
    );
    let stash = h.game.npcs_offstage.get("overworld")
        .expect("overworld stash should exist after the push-portal transfer");
    assert!(
        stash.iter().any(|n| n.kind == NpcKind::Kid1),
        "Kid1 should now live in npcs_offstage['overworld']; got kinds: {:?}",
        stash.iter().map(|n| n.kind).collect::<Vec<_>>(),
    );
}

#[test]
fn pressing_into_a_kid_with_no_room_to_go_blocks_player() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;
    use robot_buddy_game::input::KeyCode;

    // If the kid's would-be destination is a wall, push fails and the player
    // stays blocked — same outcome as walking into any solid NPC.
    let mut h = Harness::new(1);
    h.start_dev_game();

    h.game.map = Map::home();
    h.game.npcs = npc_mod::npcs_for_map("home");
    h.game.npcs_offstage.clear();

    h.game.sparky.entity.tile_x = 1;
    h.game.sparky.entity.tile_y = 1;
    h.game.sparky.entity.x = 1.0 * 48.0;
    h.game.sparky.entity.y = 1.0 * 48.0;
    h.game.sparky.entity.target_x = h.game.sparky.entity.x;
    h.game.sparky.entity.target_y = h.game.sparky.entity.y;
    h.game.sparky.entity.moving = false;

    // Pin Kid1 right against the right wall (col 8 is the last floor col;
    // col 9 is Wall). Pushing Right into Kid1 has nowhere for them to go.
    let kid_idx = h.game.npcs.iter()
        .position(|n| n.kind == NpcKind::Kid1)
        .expect("home spawns a Kid1");
    {
        let n = &mut h.game.npcs[kid_idx];
        n.entity.tile_x = 8;
        n.entity.tile_y = 5;
        n.entity.x = 8.0 * 48.0;
        n.entity.y = 5.0 * 48.0;
        n.entity.target_x = n.entity.x;
        n.entity.target_y = n.entity.y;
        n.entity.moving = false;
        n.wander_cooldown = 9999.0;
    }
    for n in h.game.npcs.iter_mut() {
        if n.kind == NpcKind::Kid1 { continue; }
        n.entity.tile_x = 1;
        n.entity.tile_y = 2;
        n.entity.x = 1.0 * 48.0;
        n.entity.y = 2.0 * 48.0;
        n.entity.target_x = n.entity.x;
        n.entity.target_y = n.entity.y;
        n.entity.moving = false;
        n.wander_cooldown = 9999.0;
    }

    h.game.player.tile_x = 7;
    h.game.player.tile_y = 5;
    h.game.player.x = 7.0 * 48.0;
    h.game.player.y = 5.0 * 48.0;
    h.game.player.target_x = h.game.player.x;
    h.game.player.target_y = h.game.player.y;
    h.game.player.moving = false;

    for _ in 0..60 {
        h.hold(KeyCode::Right);
    }

    // Nobody moved.
    let kid = h.game.npcs.iter().find(|n| n.kind == NpcKind::Kid1).unwrap();
    assert_eq!((kid.entity.tile_x, kid.entity.tile_y), (8, 5),
        "kid pinned to wall has no push destination — should stay put");
    assert_eq!((h.game.player.tile_x, h.game.player.tile_y), (7, 5),
        "player should remain blocked when push has no destination");
}

#[test]
fn walk_to_npc_then_interact_starts_dialogue() {
    let mut h = Harness::new(42);
    h.start_dev_game();

    // Mommy in the dev gallery has only the "talk" option (gifts off, no puzzle,
    // no challenge). walk_to_npc pathfinds to an adjacent walkable tile and turns
    // to face them.
    h.walk_to_npc(NpcKind::Mommy);

    let mark = h.mark();
    h.interact();

    // Stronger than asserting state==Dialogue: assert the menu was *skipped* — no
    // transition through InteractionMenu — and DialogueStarted fired.
    let events = h.events_since(mark);
    assert!(
        events.iter().any(|e| matches!(e, GameEvent::DialogueStarted { .. })),
        "expected DialogueStarted; got: {:?}", events,
    );
    assert!(
        !events.iter().any(|e| matches!(e,
            GameEvent::StateChanged { to: GameState::InteractionMenu, .. })),
        "single-option NPC should skip the menu, but a transition into InteractionMenu was logged: {:?}",
        events,
    );
}

#[test]
fn giving_a_dum_dum_recruits_the_npc_as_companion_and_returns_the_previous_one() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;

    // Setup: home map, where Mommy/Kid1/Kid2 are all gift-receivers. Player
    // starts with 20 dum_dums from dev mode. We warp directly to home rather
    // than walking — the swap mechanic doesn't depend on how we got there.
    let mut h = Harness::new(7);
    h.start_dev_game();
    h.game.map = Map::home();
    h.game.npcs = npc_mod::npcs_for_map("home");
    h.game.npcs_offstage.clear();
    h.game.companion = None;

    // Park Sparky in a corner so his follow path doesn't crowd the test area.
    h.game.sparky.entity.tile_x = 1;
    h.game.sparky.entity.tile_y = 1;
    h.game.sparky.entity.x = 1.0 * 48.0;
    h.game.sparky.entity.y = 1.0 * 48.0;
    h.game.sparky.entity.target_x = h.game.sparky.entity.x;
    h.game.sparky.entity.target_y = h.game.sparky.entity.y;
    h.game.sparky.entity.moving = false;
    // Freeze the kid wanderers' cooldowns so their roaming doesn't interfere
    // with walking the player up to a specific NPC.
    for n in h.game.npcs.iter_mut() {
        n.wander_cooldown = 9999.0;
    }
    h.game.player.tile_x = 5;
    h.game.player.tile_y = 3;
    h.game.player.x = 5.0 * 48.0;
    h.game.player.y = 3.0 * 48.0;
    h.game.player.target_x = h.game.player.x;
    h.game.player.target_y = h.game.player.y;
    h.game.player.moving = false;

    // Step 1: give Kid1 a dum dum. Expect Kid1 to leave the roster and
    // appear as the player's companion.
    h.walk_to_npc(NpcKind::Kid1);
    let mark = h.mark();
    h.interact();
    h.select_option("give");
    h.wait_until(|g| g.state == GameState::Dialogue);
    h.finish_dialogue();
    h.wait_until(|g| g.state == GameState::Playing);

    let events = h.events_since(mark);
    let first_swap = events.iter().find_map(|e| match e {
        GameEvent::CompanionChanged { joined, left } => Some((joined.clone(), left.clone())),
        _ => None,
    }).expect(&format!("expected CompanionChanged after first gift; got: {:?}", events));
    assert_eq!(first_swap.0.as_deref(), Some("kid_1"));
    assert_eq!(first_swap.1.as_deref(), Some("sparky"),
        "first NPC swap displaces Sparky; got left = {:?}", first_swap.1);

    assert!(
        h.game.companion.as_ref().map(|c| c.kind) == Some(NpcKind::Kid1),
        "companion slot should hold Kid1; got {:?}",
        h.game.companion.as_ref().map(|c| c.kind),
    );
    assert!(
        h.game.companion.as_ref().unwrap().is_following(),
        "companion should be in follower mode after the swap",
    );
    assert!(
        !h.game.npcs.iter().any(|n| n.kind == NpcKind::Kid1),
        "Kid1 should no longer appear in the home roster after recruitment",
    );
    assert!(h.game.sparky_parked,
        "Sparky should be parked after an NPC took over as buddy");

    // Step 2: give Mommy a dum dum. Expect Mommy to become the companion
    // and Kid1 to return home — back into self.npcs at her home tile.
    h.walk_to_npc(NpcKind::Mommy);
    let mark = h.mark();
    h.interact();
    h.select_option("give");
    h.wait_until(|g| g.state == GameState::Dialogue);
    h.finish_dialogue();
    h.wait_until(|g| g.state == GameState::Playing);

    let events = h.events_since(mark);
    let second_swap = events.iter().find_map(|e| match e {
        GameEvent::CompanionChanged { joined, left } => Some((joined.clone(), left.clone())),
        _ => None,
    }).expect(&format!("expected CompanionChanged after second gift; got: {:?}", events));
    assert_eq!(second_swap.0.as_deref(), Some("mommy"),
        "second swap should install Mommy as the new companion");
    assert_eq!(second_swap.1.as_deref(), Some("kid_1"),
        "second swap should release Kid1 (the previous companion)");

    assert!(
        h.game.companion.as_ref().map(|c| c.kind) == Some(NpcKind::Mommy),
        "companion slot should hold Mommy now; got {:?}",
        h.game.companion.as_ref().map(|c| c.kind),
    );
    // Kid1 doesn't blink home — she's released back into the home roster and
    // strolls back to her spot. Give her time to walk there.
    assert!(
        h.game.npcs.iter().any(|n| n.kind == NpcKind::Kid1),
        "Kid1 should be back in the home roster after being swapped out",
    );
    h.run_until(
        |g| g.npcs.iter().any(|n| n.kind == NpcKind::Kid1
            && !n.homing
            && (n.entity.tile_x, n.entity.tile_y) == (6, 5)),
        400,
    );
    let returned_kid = h.game.npcs.iter().find(|n| n.kind == NpcKind::Kid1)
        .expect("Kid1 should be back in the home roster after being swapped out");
    assert_eq!((returned_kid.entity.tile_x, returned_kid.entity.tile_y), (6, 5),
        "swapped-out Kid1 should walk back to her static home tile (6, 5)");
    assert!(!returned_kid.is_following(),
        "released companion should drop follower mode and resume normal NPC behavior");
}

#[test]
fn gifting_parked_sparky_brings_him_back_and_sends_the_npc_home() {
    use robot_buddy_game::game::{SPARKY_HOME_MAP, SPARKY_HOME_TX, SPARKY_HOME_TY};

    // Dev start gives 20 dum_dums. The dev map happens to have a Mommy NPC
    // who can't normally receive gifts (the dev gallery sets gifts off), so
    // we warp to the real home map first where Mommy is gift-eligible.
    let mut h = Harness::new(11);
    h.start_dev_game();

    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;
    h.game.map = Map::home();
    h.game.npcs = npc_mod::npcs_for_map("home");
    h.game.npcs_offstage.clear();
    h.game.companion = None;
    h.game.sparky_parked = false;
    for n in h.game.npcs.iter_mut() { n.wander_cooldown = 9999.0; }
    h.game.player.tile_x = 4;
    h.game.player.tile_y = 3;
    h.game.player.x = 4.0 * 48.0;
    h.game.player.y = 3.0 * 48.0;
    h.game.player.target_x = h.game.player.x;
    h.game.player.target_y = h.game.player.y;
    h.game.player.moving = false;

    // Recruit Mommy. Sparky should park at his home tile on the overworld.
    h.walk_to_npc(NpcKind::Mommy);
    h.interact();
    h.select_option("give");
    h.wait_until(|g| g.state == GameState::Dialogue);
    h.finish_dialogue();
    h.wait_until(|g| g.state == GameState::Playing);

    assert_eq!(h.game.current_buddy_id(), "mommy",
        "Mommy should be the active buddy after gifting her");
    assert!(h.game.sparky_parked,
        "Sparky should be parked once an NPC has taken over");
    assert_eq!(
        (h.game.sparky.entity.tile_x, h.game.sparky.entity.tile_y),
        (SPARKY_HOME_TX, SPARKY_HOME_TY),
        "parked Sparky should sit at his home tile near Professor Gizmo",
    );
    assert!(!h.game.sparky_is_here(),
        "while the player is on 'home', parked Sparky (on '{}') shouldn't be here",
        SPARKY_HOME_MAP,
    );

    // Now walk to the overworld so we can face Sparky and gift him.
    h.game.map = Map::overworld();
    h.game.npcs.clear();
    let mut overworld = npc_mod::npcs_for_map("overworld");
    overworld.retain(|n| n.kind != h.game.companion.as_ref().unwrap().kind);
    h.game.npcs = overworld;
    assert!(h.game.sparky_is_here(),
        "with the player back on overworld, parked Sparky should be visible");

    // Park player one tile right of Sparky's home so we can turn-and-interact.
    h.game.player.tile_x = SPARKY_HOME_TX + 1;
    h.game.player.tile_y = SPARKY_HOME_TY;
    h.game.player.x = (SPARKY_HOME_TX + 1) as f32 * 48.0;
    h.game.player.y = SPARKY_HOME_TY as f32 * 48.0;
    h.game.player.target_x = h.game.player.x;
    h.game.player.target_y = h.game.player.y;
    h.game.player.moving = false;
    // Companion is hovering somewhere from following us. Park them off to
    // the side so they don't collide with the interaction.
    {
        let c = h.game.companion.as_mut().unwrap();
        c.entity.tile_x = SPARKY_HOME_TX + 2;
        c.entity.tile_y = SPARKY_HOME_TY;
        c.entity.x = (SPARKY_HOME_TX + 2) as f32 * 48.0;
        c.entity.y = SPARKY_HOME_TY as f32 * 48.0;
        c.entity.target_x = c.entity.x;
        c.entity.target_y = c.entity.y;
        c.entity.moving = false;
        if let Some(p) = c.pathing.as_mut() { p.clear(); }
    }

    // Face Sparky (he's to the left) by holding Left for one frame — that
    // sets player.dir without moving since Sparky soft-blocks.
    h.hold(robot_buddy_game::input::KeyCode::Left);

    let mark = h.mark();
    h.interact();
    h.select_option("give");
    h.wait_until(|g| g.state == GameState::Dialogue);
    h.finish_dialogue();
    h.wait_until(|g| g.state == GameState::Playing);

    let events = h.events_since(mark);
    let swap = events.iter().find_map(|e| match e {
        GameEvent::CompanionChanged { joined, left } => Some((joined.clone(), left.clone())),
        _ => None,
    }).expect(&format!("expected CompanionChanged when gifting parked Sparky; got: {:?}", events));
    assert_eq!(swap.0.as_deref(), Some("sparky"),
        "Sparky should rejoin as the active buddy");
    assert_eq!(swap.1.as_deref(), Some("mommy"),
        "Mommy should be released back home when Sparky takes over again");

    assert_eq!(h.game.current_buddy_id(), "sparky",
        "after swap-back the buddy id should be 'sparky'");
    assert!(!h.game.sparky_parked,
        "Sparky should no longer be parked after swapping back in");
    assert!(h.game.companion.is_none(),
        "companion slot should be empty after Sparky returns as buddy");
}

#[test]
fn riding_a_sea_buddy_keeps_the_mount_on_the_players_tile() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;
    use robot_buddy_game::input::KeyCode;

    // Chompy the shark and Echo the dolphin are mounts, not trailing followers:
    // while one is the buddy the kid rides it, so it should sit on the player's
    // exact tile every frame rather than retracing a path queue behind them.
    for kind in [NpcKind::ReefShark, NpcKind::Dolphin] {
        let mut h = Harness::new(5);
        h.start_dev_game();
        h.game.map = Map::home();
        h.game.npcs = npc_mod::npcs_for_map("home");
        h.game.npcs_offstage.clear();

        let mut mount = npc_mod::npcs_for_map("reef").into_iter()
            .find(|n| n.kind == kind)
            .expect("reef roster should contain this buddy");
        mount.gate = false; // gate state is irrelevant to riding
        mount.start_following();
        h.game.companion = Some(mount);
        h.game.sparky_parked = true;

        assert!(h.game.companion.as_ref().unwrap().is_rideable(),
            "{:?} should be a rideable buddy", kind);

        // Drive the player around; the mount must stay glued to the player's
        // tile (whether or not a wall blocks the step, it tracks the player).
        for dir in [KeyCode::Right, KeyCode::Down, KeyCode::Left, KeyCode::Up] {
            for _ in 0..4 {
                h.hold(dir);
                let p = (h.game.player.tile_x, h.game.player.tile_y);
                let c = h.game.companion.as_ref().unwrap();
                assert_eq!((c.entity.tile_x, c.entity.tile_y), p,
                    "rideable {:?} should stay locked on the player's tile", kind);
                assert_eq!(c.entity.dir, h.game.player.dir,
                    "rideable {:?} should face the way the player faces", kind);
            }
        }
    }
}

/// The reef arrival speech is a first-time thrill, not a toll on every dive:
/// it plays the first time the kid splashes in and stays quiet after that.
#[test]
fn secret_map_intro_plays_only_on_the_first_visit() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;
    use robot_buddy_game::input::KeyCode;

    let mut h = Harness::new(7);
    h.start_dev_game();
    h.game.map = Map::overworld();
    h.game.npcs = npc_mod::npcs_for_map("overworld");
    h.game.npcs_offstage.clear();
    h.game.dum_dums = 20; // the dive toll is paid out of pocket

    // Stand just south of the dive spot (it's ringed by water otherwise) and
    // splash in.
    h.game.player.tile_x = 17;
    h.game.player.tile_y = 16;
    h.game.player.x = 17.0 * 48.0;
    h.game.player.y = 16.0 * 48.0;
    h.game.player.target_x = h.game.player.x;
    h.game.player.target_y = h.game.player.y;
    h.game.player.moving = false;
    h.step_through_portal(KeyCode::Up, "reef");
    assert!(h.game.is_dialogue_active(),
        "the first dive into the reef should play the arrival speech");
    h.finish_dialogue();

    // Back up to the overworld, then dive again — no speech the second time.
    h.step_through_portal(KeyCode::Down, "overworld");
    h.step_through_portal(KeyCode::Up, "reef");
    assert!(!h.game.is_dialogue_active(),
        "a repeat dive should skip the arrival speech");
}

/// The Goyish Map: walk to Blaster Bubbe, tap in, play the number-bond shooter
/// to completion, and get paid. Exercises the launch hook, the real-time input
/// path (move + fire), wave advancement, and resolution/reward.
#[test]
fn goyish_map_shooter_launches_plays_and_pays_out() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;
    use robot_buddy_game::input::KeyCode;
    use robot_buddy_domain::logic::shooter::ShooterPhase;

    let mut h = Harness::new(7);
    h.start_dev_game();

    // Warp onto the Goyish Map and respawn its roster (Blaster Bubbe at 6,3).
    h.game.map = Map::goyish_map();
    h.game.npcs = npc_mod::npcs_for_map("goyish_map");
    h.game.npcs_offstage.clear();
    h.game.sparky_parked = true;

    // Stand just below the operator and face up toward her.
    h.game.player.tile_x = 6;
    h.game.player.tile_y = 4;
    h.game.player.x = 6.0 * 48.0;
    h.game.player.y = 4.0 * 48.0;
    h.game.player.target_x = h.game.player.x;
    h.game.player.target_y = h.game.player.y;
    h.game.player.moving = false;
    h.hold(KeyCode::Up); // face the operator (blocked by the NPC, so just turns)

    // Interact → the shooter launches straight into its own state.
    let mark = h.mark();
    h.interact();
    assert_eq!(h.game.state, GameState::Shooter,
        "interacting with Blaster Bubbe should start the shooter");
    assert!(h.game.active_shooter().is_some());
    let events = h.events_since(mark);
    assert!(events.iter().any(|e| matches!(e, GameEvent::ShooterStarted { .. })),
        "expected ShooterStarted; got {:?}", events);

    let dum_dums_before = h.game.dum_dums;
    let mark = h.mark();

    // Play the whole run: repeatedly aim at a summing pair and blast both.
    let mut guard = 0;
    while h.game.state == GameState::Shooter
        && h.game.active_shooter().map_or(false, |a| a.session.phase != ShooterPhase::Complete)
    {
        guard += 1;
        assert!(guard < 40, "shooter run took an implausible number of pairs");

        let (id_a, id_b) = {
            let s = &h.game.active_shooter().unwrap().session;
            let mut pair = None;
            'outer: for i in 0..s.aliens.len() {
                for j in (i + 1)..s.aliens.len() {
                    if s.aliens[i].value + s.aliens[j].value == s.target {
                        pair = Some((s.aliens[i].id, s.aliens[j].id));
                        break 'outer;
                    }
                }
            }
            pair.expect("every shooter wave must contain a summing pair")
        };
        aim_and_fire(&mut h, id_a);
        aim_and_fire(&mut h, id_b);
    }

    // Run finished → the completion screen is up. A tap returns to Playing.
    assert!(h.game.active_shooter().map_or(false, |a| a.session.phase == ShooterPhase::Complete),
        "clearing every wave should end the run Complete");
    h.press(KeyCode::Space);
    assert_eq!(h.game.state, GameState::Playing);

    let events = h.events_since(mark);
    assert!(events.iter().any(|e| matches!(e, GameEvent::ShooterWaveCleared { .. })),
        "expected at least one ShooterWaveCleared; got {:?}", events);
    assert!(events.iter().any(|e| matches!(e, GameEvent::ShooterResolved { .. })),
        "expected ShooterResolved; got {:?}", events);
    assert!(h.game.dum_dums > dum_dums_before,
        "finishing the run should award dum_dums");
}

/// Click-to-shoot: tapping a column snaps the ship there and fires a bolt.
#[test]
fn goyish_shooter_click_aims_and_fires() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;
    use robot_buddy_game::input::KeyCode;
    use robot_buddy_domain::logic::shooter::FIELD_W;

    let mut h = Harness::new(9);
    h.start_dev_game();
    h.game.map = Map::goyish_map();
    h.game.npcs = npc_mod::npcs_for_map("goyish_map");
    h.game.npcs_offstage.clear();
    h.game.sparky_parked = true;
    h.game.player.tile_x = 6;
    h.game.player.tile_y = 4;
    h.game.player.x = 6.0 * 48.0;
    h.game.player.y = 4.0 * 48.0;
    h.game.player.target_x = h.game.player.x;
    h.game.player.target_y = h.game.player.y;
    h.game.player.moving = false;
    h.hold(KeyCode::Up);
    h.interact();
    assert_eq!(h.game.state, GameState::Shooter);

    // Tap the first alien's column (mapping mirrors ui::shooter::play_rect).
    let ax = h.game.active_shooter().unwrap().session.aliens[0].x;
    let (sw, _sh) = (960.0_f32, 720.0_f32); // common::SCREEN
    let play_x = 24.0;
    let play_w = sw - 48.0;
    let click_x = play_x + ax / FIELD_W * play_w;
    let click_y = 78.0 + 20.0; // inside the play rect
    h.click(click_x, click_y);

    let s = &h.game.active_shooter().unwrap().session;
    assert!((s.ship_x - ax).abs() < 1.0,
        "the ship snapped to the tapped column (ship_x={}, ax={})", s.ship_x, ax);
    assert!(!s.shots.is_empty(), "the tap fired a bolt");
}

/// A tablet has no ESC: tapping Leave walks away from the shooter, with no
/// reward and no penalty.
#[test]
fn goyish_shooter_can_be_left_with_a_tap() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;
    use robot_buddy_game::ui::{shooter::FooterId, UiAction};
    use robot_buddy_game::input::KeyCode;

    let mut h = Harness::new(9);
    h.start_dev_game();
    h.game.map = Map::goyish_map();
    h.game.npcs = npc_mod::npcs_for_map("goyish_map");
    h.game.npcs_offstage.clear();
    h.game.sparky_parked = true;
    h.warp_to(6, 4);
    h.hold(KeyCode::Up);
    h.interact();
    assert_eq!(h.game.state, GameState::Shooter);

    let dum_dums = h.game.dum_dums;
    h.tap(UiAction::Shooter(FooterId::Leave));
    assert_eq!(h.game.state, GameState::Playing, "the tap left the shooter");
    assert!(h.game.active_shooter().is_none());
    assert_eq!(h.game.dum_dums, dum_dums, "walking away pays nothing and costs nothing");
}

/// Walk up to Blaster Bubbe on the Goyish Map and start the shooter.
fn enter_shooter(h: &mut Harness) {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;
    use robot_buddy_game::input::KeyCode;

    h.game.map = Map::goyish_map();
    h.game.npcs = npc_mod::npcs_for_map("goyish_map");
    h.game.npcs_offstage.clear();
    h.game.sparky_parked = true;
    h.warp_to(6, 4);
    h.hold(KeyCode::Up);
    h.interact();
    assert_eq!(h.game.state, GameState::Shooter);
}

#[test]
fn back_to_title_mid_shooter_leaves_no_shooter_behind() {
    // A parent can pull the kid out of any minigame from the P overlay. Coming
    // back to the world afterwards must not drag the old minigame along.
    let mut h = Harness::new(11);
    h.start_dev_game();
    enter_shooter(&mut h);
    assert!(h.game.active_shooter().is_some());

    h.parent_back_to_title();
    assert!(h.game.active_shooter().is_none(), "the shooter is left behind at the title screen");
}

/// Two on-screen, untagged aliens whose values do (`bond`) or don't sum to the
/// target.
fn shooter_pair(h: &Harness, bond: bool) -> (u32, u32) {
    let s = &h.game.active_shooter().expect("shooter should be active").session;
    let free: Vec<_> = s.aliens.iter().filter(|a| !a.selected).collect();
    for i in 0..free.len() {
        for j in (i + 1)..free.len() {
            if (free[i].value + free[j].value == s.target) == bond {
                return (free[i].id, free[j].id);
            }
        }
    }
    panic!("no {} pair on screen", if bond { "summing" } else { "non-summing" });
}

/// Pair off the current wave with the keyboard only. Returns whether a cheer
/// went up as the wave cleared.
fn clear_shooter_wave(h: &mut Harness) -> bool {
    let wave = h.game.active_shooter().unwrap().session.wave;
    for _ in 0..10 {
        let (a, b) = shooter_pair(h, true);
        aim_and_fire(h, a);
        aim_and_fire(h, b);
        let s = &h.game.active_shooter().unwrap().session;
        if s.wave > wave {
            return h.game.track_toast_text() == Some("Perfect wave!");
        }
    }
    panic!("wave {wave} never cleared");
}

/// Dum Dums paid out since `mark`, and the resolved run's clean-wave count.
fn shooter_payout_since(h: &Harness, mark: usize) -> (u32, u8) {
    let events = h.events_since(mark);
    let paid = events.iter().filter_map(|e| match e {
        GameEvent::DumDumsAwarded { amount } => Some(*amount),
        _ => None,
    }).sum();
    let clean = events.iter().find_map(|e| match e {
        GameEvent::ShooterResolved { clean_waves, .. } => Some(*clean_waves),
        _ => None,
    }).expect("the run should resolve");
    (paid, clean)
}

/// Keyboard-only lanes: hop to each alien, pair every wave with no wrong
/// pairs, and every wave cheers and pays its extra Dum Dum on top of the run.
#[test]
fn goyish_shooter_clean_keyboard_run_pays_a_bonus_per_wave() {
    use robot_buddy_game::input::KeyCode;
    use robot_buddy_domain::economy::rewards::determine_reward;
    use robot_buddy_domain::logic::shooter::{ShotSource, TOTAL_WAVES};

    let mut h = Harness::new(7);
    h.start_dev_game();
    enter_shooter(&mut h);
    let before = h.game.dum_dums;
    let mark = h.mark();

    for wave in 0..TOTAL_WAVES {
        assert!(clear_shooter_wave(&mut h), "clean wave {wave} should get a cheer");
    }
    let s = &h.game.active_shooter().unwrap().session;
    assert!(s.cleared_waves.iter().all(|w| w.misses == 0), "every wave was clean");
    assert!(s.attempts.iter().all(|a| a.sources == [ShotSource::Keys; 2]),
        "every shot came from the keyboard");
    h.press(KeyCode::Space);
    assert_eq!(h.game.state, GameState::Playing);

    let base = determine_reward(true, 0).unwrap().amount;
    let (paid, clean) = shooter_payout_since(&h, mark);
    assert_eq!(clean as usize, TOTAL_WAVES);
    assert_eq!(paid, base + 3, "finishing pays the base, each clean wave one more");
    assert_eq!(h.game.dum_dums, before + base + 3, "paid exactly once");
}

/// One wrong pair in the first wave: the run still finishes and still pays,
/// that wave just doesn't earn the extra Dum Dum (and gets no cheer).
#[test]
fn goyish_shooter_a_wrong_pair_forfeits_only_that_waves_bonus() {
    use robot_buddy_game::input::KeyCode;
    use robot_buddy_domain::economy::rewards::determine_reward;
    use robot_buddy_domain::logic::shooter::TOTAL_WAVES;

    let mut h = Harness::new(7);
    h.start_dev_game();
    enter_shooter(&mut h);
    let before = h.game.dum_dums;
    let mark = h.mark();

    let (a, b) = shooter_pair(&h, false);
    aim_and_fire(&mut h, a);
    aim_and_fire(&mut h, b);
    assert!(h.game.active_shooter().unwrap().session.aliens.iter().all(|al| !al.selected),
        "a wrong pair just lets go of both aliens");
    let made = h.game.active_shooter().unwrap().session.attempts.last().map(|t| t.values[0] + t.values[1]).unwrap();
    assert_eq!(h.game.track_toast_text(), Some(format!("Nope, that's {made}!").as_str()),
        "a wrong pair says what it added up to");

    assert!(!clear_shooter_wave(&mut h), "no cheer for the wave with a wrong pair");
    for wave in 1..TOTAL_WAVES {
        assert!(clear_shooter_wave(&mut h), "clean wave {wave} should get a cheer");
    }
    h.press(KeyCode::Space);
    assert_eq!(h.game.state, GameState::Playing);

    let base = determine_reward(true, 0).unwrap().amount;
    let (paid, clean) = shooter_payout_since(&h, mark);
    assert_eq!(clean as usize, TOTAL_WAVES - 1);
    assert_eq!(paid, base + 2);
    assert_eq!(h.game.dum_dums, before + base + 2);
}

/// Hop the ship alien-to-alien with the arrow keys until it's under alien
/// `id`, fire, then wait for the bolt to travel up and land (the alien is
/// tagged, or popped as part of a completed pair). Returns early if the alien
/// is already gone.
fn aim_and_fire(h: &mut Harness, id: u32) {
    use robot_buddy_game::input::KeyCode;

    // Hop to the alien's lane: one press, one alien.
    let mut fired = false;
    for _ in 0..12 {
        let aim = {
            let s = &h.game.active_shooter().expect("shooter should be active").session;
            s.aliens.iter().find(|a| a.id == id).map(|a| (s.ship_x, a.x))
        };
        let Some((ship_x, ax)) = aim else { return };
        if (ship_x - ax).abs() <= 0.5 {
            h.press(KeyCode::Space);
            fired = true;
            break;
        }
        if ship_x < ax { h.press(KeyCode::Right); } else { h.press(KeyCode::Left); }
    }
    assert!(fired, "aim_and_fire: never aligned on alien {}", id);

    // Idle-tick until the bolt lands: the alien is tagged, gone (a bond
    // popped), or the bolt is spent (a wrong pair let both go).
    for _ in 0..200 {
        let landed = {
            let s = &h.game.active_shooter().expect("shooter should be active").session;
            match s.aliens.iter().find(|a| a.id == id) {
                None => true,
                Some(a) => a.selected || s.shots.is_empty(),
            }
        };
        if landed { return; }
        h.idle();
    }
    panic!("aim_and_fire: bolt never landed on alien {}", id);
}

#[test]
fn swapped_out_cross_map_buddy_walks_out_then_teleports_home() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;

    // A buddy whose home is on another map shouldn't blink away on the spot when
    // displaced — it walks toward the nearest exit and only teleports to its
    // real home once it's off-screen (or reached the doorway).
    let mut h = Harness::new(7);
    h.start_dev_game(); // grants 20 dum dums
    h.game.map = Map::overworld();
    h.game.npcs = npc_mod::npcs_for_map("overworld");
    h.game.npcs_offstage.clear();

    // Install a reef sea turtle (home map = "reef") as the active buddy.
    let mut turtle = npc_mod::npcs_for_map("reef").into_iter()
        .find(|n| n.kind == NpcKind::SeaTurtle)
        .expect("reef roster should contain the sea turtle");
    turtle.start_following();
    h.game.companion = Some(turtle);
    h.game.sparky_parked = true;

    // Recruit Professor Gizmo (Sage) by gifting a Dum Dum, displacing the turtle.
    h.walk_to_npc(NpcKind::Sage);
    h.interact();
    h.select_option("give");
    h.wait_until(|g| g.state == GameState::Dialogue);
    h.finish_dialogue();
    h.wait_until(|g| g.state == GameState::Playing);

    // Right after the swap the turtle is still on the overworld, walking out.
    assert!(
        h.game.npcs.iter().any(|n| n.kind == NpcKind::SeaTurtle && n.leaving_map),
        "displaced cross-map buddy should walk toward the exit, not vanish on the spot",
    );

    // Eventually it leaves the screen / reaches a door and is whisked offstage
    // to its real home map (the reef).
    h.run_until(
        |g| !g.npcs.iter().any(|n| n.kind == NpcKind::SeaTurtle)
            && g.npcs_offstage.get("reef")
                .map(|v| v.iter().any(|n| n.kind == NpcKind::SeaTurtle))
                .unwrap_or(false),
        3000,
    );
}

/// Shelly IS Pearl Hop: talking to her opens the slingshot game, and the
/// first time ever she shows off (and misses on purpose) before handing over.
/// The show-off is remembered in the save, so it only plays once.
#[test]
fn talking_to_shelly_opens_pearl_hop_and_she_shows_off_once() {
    let mut h = on_the_reef(9, 1);
    h.open_pearl_hop();
    let a = h.game.active_pearl_hop().unwrap();
    assert!(a.demo.is_some(), "the first-ever round opens with Shelly's show-off");
    let window_before = h.game.profile.rolling_window.entries.len();
    let mark = h.mark();

    // Let the show-off play right through: she flings herself, misses, and a
    // hand shows the pull. None of it costs or earns the kid anything.
    h.run_until(|g| g.active_pearl_hop().is_some_and(|a| a.demo.is_none()), 900);
    let s = &h.game.active_pearl_hop().unwrap().session;
    assert_eq!(s.tosses, 0, "her show-off toss never counts against the kid");
    assert_eq!(h.game.pearls, 0);
    assert!(h.game.has_seen_demo(robot_buddy_game::game::PEARL_HOP_DEMO));
    assert!(h.game.attempt_log.records().is_empty(), "her deliberate miss isn't logged as the kid's");
    assert_eq!(h.game.profile.rolling_window.entries.len(), window_before, "nor does it reach the learner profile");
    assert!(!h.events_since(mark).iter().any(|e| matches!(e, GameEvent::PearlHopTossed { .. })));

    h.leave_pearl_hop_by_tap();
    h.open_pearl_hop();
    assert!(h.game.active_pearl_hop().unwrap().demo.is_none(), "she only shows off once");
}

fn on_the_reef(seed: u64, band: u8) -> Harness {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;
    let mut h = Harness::new(seed);
    h.start_dev_game();
    h.game.profile.math_band = band;
    h.game.map = Map::reef();
    h.game.npcs = npc_mod::npcs_for_map("reef");
    h.game.npcs_offstage.clear();
    h.warp_to(5, 13);
    h
}

fn pearl_hop_wins_since(h: &Harness, mark: usize) -> Vec<(HopStage, u8, u32)> {
    h.events_since(mark).iter().filter_map(|e| match e {
        GameEvent::PearlHopWon { stage, tosses, pearls } => Some((*stage, *tosses, *pearls)),
        _ => None,
    }).collect()
}

/// Every stage pays: land Shelly on the pearl first try and it's the base
/// pearl plus the clean bonus; "Again!" deals a fresh round.
#[test]
fn every_stage_pays_a_pearl_and_a_first_try_bonus() {
    for (band, stage) in [(1u8, HopStage::Count), (2, HopStage::SkipCount), (3, HopStage::Hops), (6, HopStage::Hops)] {
        let mut h = on_the_reef(40 + band as u64, band);
        h.open_pearl_hop();
        h.skip_shelly_demo();
        assert_eq!(h.pearl_hop_round().stage, stage, "band {band} plays {stage:?}");

        let mark = h.mark();
        let aim = h.winning_aim();
        h.toss_shelly(aim);
        assert_eq!(pearl_hop_wins_since(&h, mark), vec![(stage, 1, 2)],
            "band {band}: first-try pearl = 1 base + 1 clean bonus");
        assert_eq!(h.game.pearls, 2);

        // Again! A fresh round, then one miss before the pearl: base only.
        h.pearl_hop_again();
        let mark = h.mark();
        let miss = h.missing_aim(true);
        h.toss_shelly(miss);
        assert_eq!(h.game.pearls, 2, "band {band}: a miss pays nothing and costs nothing");
        let aim = h.winning_aim();
        h.toss_shelly(aim);
        assert_eq!(pearl_hop_wins_since(&h, mark), vec![(stage, 2, 1)], "band {band}: second try, no bonus");
        assert_eq!(h.game.pearls, 3);
    }
}

/// Guessing hop sizes is what not-yet-skip-counting looks like. It counts
/// against skip counting and nothing else: Bolt's and Sparky's challenges
/// stay at the kid's band.
#[test]
fn guessing_at_pearl_hop_counts_against_skip_counting_only() {
    let mut h = on_the_reef(41, 3);
    h.open_pearl_hop();
    h.skip_shelly_demo();
    let confidence = h.game.profile.skip_count_confidence;
    for _ in 0..5 {
        let miss = h.missing_aim(true);
        h.toss_shelly(miss);
    }
    let aim = h.winning_aim();
    h.toss_shelly(aim);

    assert_eq!(h.game.profile.math_band, 3, "five guesses and a find leave the band alone");
    assert!(h.game.profile.rolling_window.entries.is_empty(), "nor reach the window the band is judged by");
    assert!(h.game.profile.skip_count_confidence < confidence, "they do say skip counting isn't there yet");
}

/// A miss is a funny beat, never a fail: she splashes (or shrugs on a stone)
/// and is right back on her rock with the pull remembered, no lives lost.
#[test]
fn a_miss_is_harmless_and_she_is_right_back_for_another_go() {
    use robot_buddy_domain::logic::pearl_hop::{HopPhase, Landing};
    let mut h = on_the_reef(3, 1);
    h.open_pearl_hop();
    h.skip_shelly_demo();

    for past in [true, false] {
        let mark = h.mark();
        let miss = h.missing_aim(past);
        h.toss_shelly(miss);
        let a = h.game.active_pearl_hop().unwrap();
        assert_eq!(a.session.phase, HopPhase::Aiming, "back on the rock, ready to go again");
        assert_eq!(a.session.aim, miss, "the pull is remembered so the kid can adjust it");
        assert_eq!(a.session.toss.as_ref().unwrap().landing, if past { Landing::Past } else { Landing::Short });
        assert!(!a.caption.to_lowercase().contains("wrong"), "never 'wrong': {:?}", a.caption);
        assert_eq!(h.game.state, GameState::PearlHop);
        assert!(h.events_since(mark).iter().any(|e| matches!(e, GameEvent::PearlHopTossed { hit: false, .. })),
            "the miss is still a data point for the adaptive system");
    }

    let aim = h.winning_aim();
    h.toss_shelly(aim);
    assert_eq!(h.game.pearls, 1, "the retry works: the pearl, minus the first-try bonus");
}

/// Every toss reaches the parent's attempt log, at every stage, filed under
/// skip counting and kept out of the arithmetic the band is judged by.
#[test]
fn each_toss_feeds_the_adaptive_system_silently() {
    for band in [1u8, 2, 3] {
        let mut h = on_the_reef(7, band);
        h.open_pearl_hop();
        h.skip_shelly_demo();
        let miss = h.missing_aim(true);
        h.toss_shelly(miss);
        let aim = h.winning_aim();
        h.toss_shelly(aim);
        let tosses: Vec<_> = h.game.attempt_log.records().iter().filter(|r| r.is_skip_counting()).collect();
        assert_eq!(tosses.len(), 2, "band {band}: both tosses logged");
        assert_eq!(tosses.iter().filter(|r| r.correct).count(), 1, "band {band}: one miss, one find");
    }
}

/// On a native Linux touchscreen a held finger reports no motion and no
/// release, so the slingshot can't be drawn back. Picking Shelly up and then
/// tapping a stone tosses her there instead — at every stage.
#[test]
fn shelly_can_be_tossed_by_tapping_where_she_should_land() {
    for band in [1u8, 2, 3] {
        let mut h = on_the_reef(30 + band as u64, band);
        h.open_pearl_hop();
        h.skip_shelly_demo();
        let miss = h.missing_aim(true);
        h.toss_shelly_by_taps(miss);
        assert_eq!(h.game.pearls, 0, "band {band}: a tapped miss is still a miss");
        let aim = h.winning_aim();
        h.toss_shelly_by_taps(aim);
        assert_eq!(h.game.pearls, 1, "band {band}: a tapped hit pays (second try: no bonus)");
    }
}

/// The counting stage only shows dots and identical stones: the pearl's
/// stone isn't exposed until Shelly lands on it, so pulling until a ring
/// sits on the pearl can't work — the kid has to count.
#[test]
fn the_counting_stage_hides_the_pearl_until_she_lands_on_it() {
    use robot_buddy_game::ui::pearl_hop::TargetView;
    let mut h = on_the_reef(14, 1);
    h.open_pearl_hop();
    h.skip_shelly_demo();
    let pearl = h.pearl_hop_round().pearl;
    let scene = h.game.pearl_hop_scene().unwrap();
    assert_eq!(scene.pearl_shown, None, "no pearl on screen");
    assert_eq!(scene.pearl_rock, None, "no special rock");
    assert!(scene.stones.iter().all(|s| s.label.is_none()), "no numbers on the stones");
    assert!(scene.stones.len() as u16 > pearl, "stones run on past the pearl");
    assert_eq!(scene.target, TargetView::Dots { n: pearl, ticked: 0 }, "the target is {pearl} dots");

    h.toss_shelly(pearl - 1);
    assert_eq!(h.game.pearl_hop_scene().unwrap().pearl_shown, None, "a short toss doesn't give it away");
    h.toss_shelly(pearl);
    assert_eq!(h.game.pearls, 1, "counting right finds it");
}

/// Swag is the same everywhere: Shelly wearing a hat on the reef is wearing
/// it while she's flung across the water too.
#[test]
fn shelly_keeps_her_swag_on_in_pearl_hop() {
    // Buy a hat from Bolt on the dev map, then hand it to Shelly on the reef.
    let mut h = Harness::new(15);
    h.start_dev_game();
    h.game.profile.math_band = 1;
    {
        use robot_buddy_game::tilemap::Map;
        use robot_buddy_game::npc as npc_mod;
        h.walk_to_npc(NpcKind::Shopkeeper);
        h.interact();
        h.select_option("shop");
        h.wait_until(|g| g.state == GameState::Shop);
        h.buy_shop_item("hat");
        h.close_shop();
        h.game.map = Map::reef();
        h.game.npcs = npc_mod::npcs_for_map("reef");
        h.game.npcs_offstage.clear();
        h.warp_to(5, 13);
    }
    h.walk_to_npc(NpcKind::Clam);
    h.interact();
    h.select_option("swag");
    h.wait_until(|g| g.state == GameState::Swag);
    h.give_swag("hat");
    h.close_swag();
    assert!(h.game.swag_worn_by("clam").contains("hat"), "Shelly is wearing it on the reef");

    h.open_pearl_hop();
    let scene = h.game.pearl_hop_scene().unwrap();
    assert_eq!(scene.shelly_wears, vec!["hat".to_string()], "...and in Pearl Hop");
}

/// Keyboard players aim a stone at a time with the arrows and toss with
/// Space — no holding, no power meter.
#[test]
fn shelly_can_be_tossed_from_the_keyboard() {
    let mut h = on_the_reef(12, 2);
    h.open_pearl_hop();
    h.skip_shelly_demo();
    let aim = h.winning_aim();
    h.toss_shelly_with_keys(aim);
    assert_eq!(h.game.pearls, 2, "a first-try keyboard toss pays like any other");
}

/// Leave is one tap away at every point — even mid-air — and so is ESC.
#[test]
fn pearl_hop_can_be_left_by_tap_or_escape() {
    let mut h = on_the_reef(5, 1);
    h.open_pearl_hop();
    h.leave_pearl_hop_by_tap(); // mid show-off
    assert_eq!(h.game.state, GameState::Playing);
    assert!(h.game.active_pearl_hop().is_none());

    h.open_pearl_hop();
    h.skip_shelly_demo();
    // Mid-air: start a toss, tap Leave before she lands.
    let l = h.game.pearl_hop_layout(common::SCREEN).unwrap();
    let (hx, hy) = l.scene.home();
    let (tx, ty) = l.scene.drag_point_for(h.winning_aim());
    h.step(&FrameInput::empty().with_mouse_click(hx, hy));
    h.step(&FrameInput::empty().with_mouse_held(tx, ty));
    h.step(&FrameInput::empty().with_mouse_release(tx, ty));
    h.leave_pearl_hop_by_tap();
    assert_eq!(h.game.state, GameState::Playing, "leaving mid-air is fine");
    assert_eq!(h.game.pearls, 0, "nothing paid for a toss that never landed");

    h.open_pearl_hop();
    h.press(KeyCode::Escape);
    assert_eq!(h.game.state, GameState::Playing);
}

/// A tap on Shelly (no pull) and a drag that ends back on her rock never
/// toss her — only a real pull does.
#[test]
fn a_tap_on_shelly_is_not_a_toss() {
    let mut h = on_the_reef(6, 1);
    h.open_pearl_hop();
    h.skip_shelly_demo();
    let (hx, hy) = h.game.pearl_hop_layout(common::SCREEN).unwrap().scene.home();
    h.step(&FrameInput::empty().with_mouse_click(hx, hy));
    h.step(&FrameInput::empty().with_mouse_release(hx + 2.0, hy + 1.0));
    h.advance(30);
    assert_eq!(h.game.active_pearl_hop().unwrap().session.tosses, 0);
}


/// Hermie's deep stall takes pearls, not Dum Dums — and what you buy there is
/// wardrobe swag like anything else, so it can be handed to a buddy.
#[test]
fn hermies_deep_stall_sells_reef_swag_for_pearls() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;

    let mut h = Harness::new(17);
    h.start_dev_game();
    h.game.map = Map::trench();
    h.game.npcs = npc_mod::npcs_for_map("trench");
    h.game.npcs_offstage.clear();
    h.warp_to(22, 9);
    h.game.pearls = 10;
    let dum_dums = h.game.dum_dums;

    h.walk_to_npc(NpcKind::HermitCrab);
    h.interact();
    assert_eq!(h.game.state, GameState::InteractionMenu, "Hermie should offer a menu");
    h.select_option("shop");
    h.wait_until(|g| g.state == GameState::Shop);

    let mark = h.mark();
    h.buy_shop_item("kelp_crown"); // 4 pearls → solve 10 - 4 = 6

    assert_eq!(h.game.pearls, 6, "the crown is paid for in pearls");
    assert_eq!(h.game.dum_dums, dum_dums, "and Dum Dums are untouched");
    let events = h.events_since(mark);
    assert!(
        events.iter().any(|e| matches!(e,
            GameEvent::PearlsSpent { amount: 4, item } if item == "kelp_crown")),
        "expected PearlsSpent; got: {events:?}",
    );
    h.close_shop();
    assert!(h.game.player_swag().contains("kelp_crown"),
        "reef swag goes into the wardrobe like anything else");

    // ...and it shows up in the give-swag picker, same as a hat from Bolt's.
    h.game.map = Map::home();
    h.game.npcs = npc_mod::npcs_for_map("home");
    h.game.npcs_offstage.clear();
    h.warp_to(5, 3);
    h.walk_to_npc(NpcKind::Kid1);
    h.interact();
    h.select_option("swag");
    h.wait_until(|g| g.state == GameState::Swag);
    h.give_swag("kelp_crown");
    h.close_swag();
    assert!(h.game.swag_worn_by("kid_1").contains("kelp_crown"),
        "Tali should be wearing the kelp crown");
}

/// The Diving Net is carried, not worn, so tapping it again says it's yours,
/// not that you're "already wearing" it.
#[test]
fn tapping_the_diving_net_again_says_it_is_already_yours() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;

    let mut h = Harness::new(17);
    h.start_dev_game();
    h.game.map = Map::trench();
    h.game.npcs = npc_mod::npcs_for_map("trench");
    h.game.npcs_offstage.clear();
    h.warp_to(22, 9);
    h.game.pearls = 30;
    h.walk_to_npc(NpcKind::HermitCrab);
    h.interact();
    h.select_option("shop");
    h.wait_until(|g| g.state == GameState::Shop);

    h.buy_shop_item("diving_net");
    h.select_shop_item("diving_net");
    let msg = h.game.active_shop().unwrap().message.clone().unwrap_or_default();
    assert_eq!(msg, "The Diving Net is already yours!");
}

/// A counter talks in its own money: Hermie never quotes pearls as Dum Dums.
#[test]
fn hermie_counts_in_pearls() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;

    let mut h = Harness::new(17);
    h.start_dev_game();
    h.game.map = Map::trench();
    h.game.npcs = npc_mod::npcs_for_map("trench");
    h.game.npcs_offstage.clear();
    h.warp_to(22, 9);
    h.game.pearls = 2;

    h.walk_to_npc(NpcKind::HermitCrab);
    h.interact();
    h.select_option("shop");
    h.wait_until(|g| g.state == GameState::Shop);

    h.select_shop_item("trade_desk");
    let msg = h.game.active_shop().unwrap().message.clone().unwrap_or_default();
    assert!(msg.contains("1 more pearl!"), "one pearl short, in pearls: {msg:?}");

    h.select_shop_item("glow_lantern");
    let msg = h.game.active_shop().unwrap().message.clone().unwrap_or_default();
    assert!(msg.contains("10 more pearls"), "short in pearls, not Dum Dums: {msg:?}");
}

/// The trade desk is the division moment: three pearls make a Dum Dum, and the
/// remainder comes straight back.
#[test]
fn the_trade_desk_turns_pearls_into_dum_dums_and_hands_back_the_remainder() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;

    let mut h = Harness::new(23);
    h.start_dev_game();
    h.game.map = Map::trench();
    h.game.npcs = npc_mod::npcs_for_map("trench");
    h.game.npcs_offstage.clear();
    h.warp_to(22, 9);
    h.game.pearls = 14;
    let dum_dums = h.game.dum_dums;

    h.walk_to_npc(NpcKind::HermitCrab);
    h.interact();
    h.select_option("shop");
    h.wait_until(|g| g.state == GameState::Shop);

    let mark = h.mark();
    h.buy_shop_item("trade_desk"); // "14 pearls, 3 to a Dum Dum — how many?" → 4

    assert_eq!(h.game.dum_dums, dum_dums + 4, "four whole Dum Dums out of fourteen pearls");
    assert_eq!(h.game.pearls, 2, "and the two left over stay in your pocket");
    let events = h.events_since(mark);
    assert!(
        events.iter().any(|e| matches!(e,
            GameEvent::PearlsTraded { pearls: 12, dum_dums: 4, left_over: 2 })),
        "expected PearlsTraded; got: {events:?}",
    );

    // It's a standing offer, not a one-per-customer item — come back any time.
    h.select_shop_item("trade_desk");
    assert!(h.game.active_shop().unwrap().message.is_some(),
        "two pearls can't make a Dum Dum yet, and Hermie says so kindly");
    assert_eq!(h.game.pearls, 2, "a refused trade takes nothing");
}

/// The Diving Net is the grind rewarding the grind: every pearl found after
/// buying it is worth one more.
#[test]
fn the_diving_net_pays_a_bonus_on_every_pearl() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;

    let mut h = Harness::new(29);
    h.start_dev_game();
    h.game.profile.math_band = 2;
    h.game.map = Map::trench();
    h.game.npcs = npc_mod::npcs_for_map("trench");
    h.game.npcs_offstage.clear();
    h.warp_to(22, 9);
    h.game.pearls = 25;

    h.walk_to_npc(NpcKind::HermitCrab);
    h.interact();
    h.select_option("shop");
    h.wait_until(|g| g.state == GameState::Shop);
    h.buy_shop_item("diving_net"); // 20 pearls → 25 - 20 = 5
    h.close_shop();

    assert!(h.game.has_diving_net(), "the net is a permanent perk, not an outfit");
    assert!(!h.game.player_swag().contains("diving_net"),
        "an upgrade is never worn, so it can't be handed to a buddy");
    assert_eq!(h.game.pearls, 5);

    // Now win the trench Shelly's pearl: 2 base + 1 first-try + 1 net.
    h.warp_to(4, 8); // over by the trench Shelly
    h.open_pearl_hop();
    h.skip_shelly_demo();
    let aim = h.winning_aim();
    h.toss_shelly(aim);
    assert_eq!(h.game.pearls, 5 + 4, "the net adds a pearl to every find");
}

/// Twenty pearls is the most expensive thing in the game, and it used to buy
/// something with no visible effect at all. The perk has to explain itself on
/// the shelf, show up on the kid, and say so every time it pays.
#[test]
fn the_diving_net_explains_itself_and_shows_on_the_kid() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;
    use robot_buddy_domain::economy::shop;

    // It says what it does before a single pearl is spent.
    let net = shop::pearl_catalog().into_iter().find(|i| i.id == shop::DIVING_NET)
        .expect("Hermie stocks the net");
    assert!(net.blurb.contains("pearl"),
        "the shelf has to say what it does, got: {:?}", net.blurb);

    let mut h = Harness::new(41);
    h.start_dev_game();
    h.game.map = Map::trench();
    h.game.npcs = npc_mod::npcs_for_map("trench");
    h.game.npcs_offstage.clear();
    h.warp_to(22, 9);
    h.game.pearls = 25;

    h.walk_to_npc(NpcKind::HermitCrab);
    h.interact();
    h.select_option("shop");
    h.wait_until(|g| g.state == GameState::Shop);
    h.buy_shop_item("diving_net");

    // Hermie says what it now does, rather than just "sold".
    let msg = h.game.active_shop().unwrap().message.clone().unwrap_or_default();
    assert!(msg.contains("pearl"), "the sale should explain the perk, got: {msg:?}");
    h.close_shop();

    // It's gear, not swag: worn by nobody, so it can't be handed to a buddy...
    assert!(h.game.has_diving_net());
    assert!(!h.game.player_swag().contains("diving_net"),
        "a perk must never land in the wardrobe, or it could be given away");
    // ...but the kid is still visibly carrying it.
    assert!(h.game.gear_worn().contains("diving_net"),
        "the kid should be drawn with the net they just bought");

    // And every pearl it earns says so.
    h.warp_to(4, 8); // over by the trench Shelly
    h.open_pearl_hop();
    h.skip_shelly_demo();
    let aim = h.winning_aim();
    h.toss_shelly(aim);
    let caption = h.game.active_pearl_hop().unwrap().caption.clone();
    assert!(caption.contains("net"),
        "the payout should name the net that earned it, got: {caption:?}");
}

/// The trench Shelly's pearls are worth double — the payoff for the dive —
/// and a first try still adds its bonus.
#[test]
fn the_deep_shelly_pays_double_plus_the_first_try_bonus() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;

    let mut h = Harness::new(5);
    h.start_dev_game();
    h.game.profile.math_band = 2;
    h.game.map = Map::trench();
    h.game.npcs = npc_mod::npcs_for_map("trench");
    h.game.npcs_offstage.clear();
    h.warp_to(4, 8);
    h.open_pearl_hop();
    h.skip_shelly_demo();
    let aim = h.winning_aim();
    h.toss_shelly(aim);
    assert_eq!(h.game.pearls, 3, "a clean deep pearl: 2 base + 1 first-try bonus");
}

#[test]
fn talking_to_inkwell_opens_the_dive_and_landing_descends() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;

    // Inkwell IS the shaft: there's no tile to walk onto, you ask her for a
    // dive and she sends you down. Landing on the door descends to the trench.
    let mut h = Harness::new(9);
    h.start_dev_game();
    h.game.map = Map::reef();
    h.game.npcs = npc_mod::npcs_for_map("reef");
    h.game.npcs_offstage.clear();

    h.warp_to(36, 10);
    h.walk_to_npc(NpcKind::Octopus);
    h.interact();
    // She's a reef buddy who also runs the shaft, so it's a menu choice —
    // that's what keeps her giftable.
    assert_eq!(h.game.state, GameState::InteractionMenu);
    h.select_option("dive");
    assert_eq!(h.game.state, GameState::Descent,
        "asking Inkwell for a dive should open the descent");
    assert_eq!(h.game.map.id, "reef", "no transfer until the dive lands");

    let mark = h.mark();
    h.dive_to_the_door();
    assert_eq!(h.game.map.id, "trench", "landing on the door descends to the trench");

    let events = h.events_since(mark);
    let landed = events.iter().find_map(|e| match e {
        GameEvent::DescentLanded { door, kicks, optimal } => Some((*door, *kicks, *optimal)),
        _ => None,
    }).unwrap_or_else(|| panic!("expected DescentLanded; got: {events:?}"));
    assert_eq!(landed.1, landed.2, "the shortest route is a clean dive");
    assert_eq!(h.game.pearls, 1, "a clean dive pays a pearl");
    assert!(h.game.npcs.iter().any(|n| n.kind == NpcKind::Clam),
        "the trench has its own Shelly (the descent payoff)");
}

/// Nothing about a dive can go wrong: swim up and you're back on the reef with
/// everything you had, and a long scenic dive still opens the door — it just
/// doesn't earn the clean-dive pearl.
#[test]
fn a_dive_can_be_abandoned_or_taken_the_long_way_round() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;
    use robot_buddy_game::input::KeyCode;

    let mut h = Harness::new(4);
    h.start_dev_game();
    h.game.profile.math_band = 1; // shallow shaft, kicks of 1 and 2, no ledges
    h.game.map = Map::reef();
    h.game.npcs = npc_mod::npcs_for_map("reef");
    h.game.npcs_offstage.clear();
    h.warp_to(36, 10);

    // Ask Inkwell for a dive, then think better of it.
    h.walk_to_npc(NpcKind::Octopus);
    h.interact();
    h.select_option("dive");
    assert_eq!(h.game.state, GameState::Descent);
    h.press(KeyCode::Escape);
    assert_eq!(h.game.state, GameState::Playing, "swimming up is always allowed");
    assert_eq!(h.game.map.id, "reef", "bailing leaves us right where we were");
    assert_eq!(h.game.pearls, 0);

    // Ask again — a fresh dive every trip — and take it one mark at a time.
    h.interact();
    h.select_option("dive");
    assert_eq!(h.game.state, GameState::Descent, "Inkwell asks again next time");
    let door = h.game.active_descent().unwrap().session.puzzle.door;
    for _ in 0..door {
        h.kick(1, true);
    }
    for _ in 0..30 {
        if h.game.active_descent().is_none() { break; }
        h.press(KeyCode::Space);
    }
    assert_eq!(h.game.map.id, "trench", "counting down by ones still opens the door");
    assert_eq!(h.game.pearls, 0, "the scenic route costs nothing and earns no pearl");
}

// ─── The Dogfish House: where a dive from a shaft-less map lands ─────────

/// Put the kid in Gizmo's lab — a map with no dive shaft — with Inkwell
/// tagging along as their buddy.
fn in_the_lab_with_inkwell(h: &mut Harness) {
    use robot_buddy_game::tilemap::Map;
    h.start_dev_game();
    h.game.map = Map::lab();
    h.game.npcs.clear(); // nobody underfoot; the lab's residents aren't the point
    h.game.npcs_offstage.clear();
    h.warp_to(8, 6);
    h.bring_buddy(NpcKind::Octopus, "reef");
}

#[test]
fn diving_with_inkwell_where_there_is_no_shaft_lands_in_the_dogfish_house() {
    let mut h = Harness::new(9);
    in_the_lab_with_inkwell(&mut h);

    h.dive_with_buddy();
    assert_eq!(h.game.map.id, "dogfish_house", "a dive with nowhere to go lands in the Dogfish House");
    assert_eq!(h.game.pearls, 1, "the clean-dive pearl pays here too");
    assert!(h.game.map.render_mode.is_underwater() && h.game.map.render_mode.is_glitchy(),
        "the Dogfish House is the doghouse, sunk — still glitchy");

    // Inkwell came along, and she says something about the place.
    assert!(h.game.is_dialogue_active(), "the first arrival gets a line of buddy chatter");
    h.finish_dialogue();
    let c = h.game.companion.as_ref().expect("Inkwell is still our buddy");
    let (dx, dy) = (
        c.entity.tile_x.abs_diff(h.game.player.tile_x),
        c.entity.tile_y.abs_diff(h.game.player.tile_y),
    );
    assert!(dx + dy <= 2, "the buddy lands right beside the kid, not stranded in the lab's coordinates");
}

#[test]
fn the_bubble_column_goes_back_to_the_exact_spot_the_dive_began() {
    let mut h = Harness::new(9);
    in_the_lab_with_inkwell(&mut h);
    let dove_from = (h.game.player.tile_x, h.game.player.tile_y);

    h.dive_with_buddy();
    h.finish_dialogue();
    h.rise_to("lab");

    assert_eq!(h.game.map.id, "lab", "the column rises to the map we dove from");
    assert_eq!((h.game.player.tile_x, h.game.player.tile_y), dove_from,
        "... and to the very tile we jumped in from");
    assert!(h.game.companion.is_some(), "Inkwell comes back up with us");
}

#[test]
fn diving_again_inside_the_dogfish_house_still_leads_home() {
    let mut h = Harness::new(9);
    in_the_lab_with_inkwell(&mut h);
    let dove_from = (h.game.player.tile_x, h.game.player.tile_y);

    h.dive_with_buddy();
    h.finish_dialogue();
    // Down again from the bottom: it's the same house, not a house inside a house.
    h.dive_with_buddy();
    assert_eq!(h.game.map.id, "dogfish_house");
    assert_eq!(h.game.pearls, 2, "every clean dive pays, wherever it starts");

    h.rise_to("lab");
    assert_eq!((h.game.player.tile_x, h.game.player.tile_y), dove_from,
        "one column still takes us all the way back to the first jump");
}

#[test]
fn quitting_inside_the_dogfish_house_does_not_strand_the_kid() {
    use robot_buddy_game::input::KeyCode;
    use robot_buddy_game::save::InMemoryBackend;

    let backend = InMemoryBackend::default();
    let mut h = Harness::with_backend(9, backend.clone());
    in_the_lab_with_inkwell(&mut h);
    let dove_from = (h.game.player.tile_x, h.game.player.tile_y);
    h.dive_with_buddy();
    h.finish_dialogue();

    // The tab closes (hiding it saves).
    backend.set_page_hidden(true);
    h.idle();
    backend.set_page_hidden(false);

    // Next session: pick the save back up.
    let mut h = Harness::with_backend(9, backend.clone());
    h.press(KeyCode::Key1);
    h.finish_dialogue();
    assert_eq!(h.game.map.id, "dogfish_house", "we pick up where we left off");

    h.rise_to("lab");
    assert_eq!((h.game.player.tile_x, h.game.player.tile_y), dove_from,
        "the way back survives a save and reload");
}

#[test]
fn an_old_save_inside_the_dogfish_house_still_has_a_way_out() {
    use robot_buddy_game::input::KeyCode;
    use robot_buddy_game::save::{InMemoryBackend, STORAGE_KEY};

    // Make a save down there, then strip the return point — as if it came
    // from a build that never wrote one.
    let backend = InMemoryBackend::default();
    let mut h = Harness::with_backend(9, backend.clone());
    in_the_lab_with_inkwell(&mut h);
    h.dive_with_buddy();
    h.finish_dialogue();
    backend.set_page_hidden(true);
    h.idle();
    let mut slots: serde_json::Value = serde_json::from_str(&backend.raw(STORAGE_KEY).unwrap()).unwrap();
    assert!(slots[0].get("dive_return").is_some(), "this build writes the return point");
    slots[0].as_object_mut().unwrap().remove("dive_return");
    let old = InMemoryBackend::with_raw_saves(&slots.to_string());

    let mut h = Harness::with_backend(9, old);
    h.press(KeyCode::Key1);
    h.finish_dialogue();
    assert_eq!(h.game.map.id, "dogfish_house", "the old save loads");

    // With no record of where the dive began, the column goes somewhere safe.
    h.rise_to("home");
    assert_eq!(h.game.state, GameState::Playing);
}

#[test]
fn diving_with_inkwell_on_the_reef_still_goes_to_the_trench() {
    use robot_buddy_game::tilemap::Map;

    let mut h = Harness::new(9);
    h.start_dev_game();
    h.game.map = Map::reef();
    h.game.npcs.clear();
    h.game.npcs_offstage.clear();
    h.warp_to(36, 10);
    h.bring_buddy(NpcKind::Octopus, "reef");

    h.dive_with_buddy();
    assert_eq!(h.game.map.id, "trench", "the reef has a real shaft, so the dive takes it");
}

#[test]
fn every_visible_underwater_exit_sits_on_a_marker_tile() {
    use robot_buddy_game::tilemap::{self, Map, Tile};

    // The structural contract behind "the rise spots are invisible": any
    // non-secret portal leaving an underwater map must sit on a tile that
    // visibly flags it (rise column, whirlpool, or a door). A portal on plain
    // floor is undiscoverable by a kid.
    for p in tilemap::all_portals() {
        let map = Map::by_id(p.from_map);
        if !map.render_mode.is_underwater() || p.secret {
            continue;
        }
        let tile = map.tiles[p.from_y][p.from_x];
        assert!(
            matches!(tile, Tile::RiseSpot | Tile::DiveSpot | Tile::Door),
            "portal {}→{} at ({},{}) sits on an unmarked tile — invisible to the player",
            p.from_map, p.to_map, p.from_x, p.from_y,
        );
    }
}

#[test]
fn the_trench_is_explorable_end_to_end() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;

    // The trench roster has its own creatures (all giftable, per the themed-
    // map convention) and its own Shelly running the deeper pearl path.
    let roster = npc_mod::npcs_for_map("trench");
    for kind in [npc_mod::NpcKind::Anglerfish, npc_mod::NpcKind::Eel, npc_mod::NpcKind::Clam] {
        let n = roster.iter().find(|n| n.kind == kind)
            .unwrap_or_else(|| panic!("trench roster should include {kind:?}"));
        assert!(n.can_receive_gifts, "{kind:?} should be giftable");
    }

    // From the arrival ledge the kid can reach the pearl path, the treasure
    // chest's doorstep in the vent field, and the rise spot home — the BFS
    // walk itself is the reachability assertion (it panics if walled off).
    let mut h = Harness::new(9);
    h.start_dev_game();
    h.game.map = Map::trench();
    h.game.npcs.clear(); // wanderers out of the way; roster asserted above
    h.game.npcs_offstage.clear();

    h.game.player.tile_x = 13;
    h.game.player.tile_y = 2;
    h.game.player.x = 13.0 * 48.0;
    h.game.player.y = 2.0 * 48.0;
    h.game.player.target_x = h.game.player.x;
    h.game.player.target_y = h.game.player.y;
    h.game.player.moving = false;

    h.walk_to(16, 8);  // far end of the pearl path, mid-basin
    h.walk_to(23, 14); // the chest's doorstep, deep in the vent field
    h.walk_to(11, 2);  // back up to the arrival ledge, beside the rise spot...
    h.step_through_portal(robot_buddy_game::input::KeyCode::Left, "reef"); // ...and up we go
}

#[test]
fn myrtles_cottage_door_leads_inside_and_back() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;
    use robot_buddy_game::input::KeyCode;

    // The reef village's one open cottage: walk in the front door, meet
    // Grandma Myrtle, walk back out.
    let mut h = Harness::new(9);
    h.start_dev_game();
    h.game.map = Map::reef();
    h.game.npcs = npc_mod::npcs_for_map("reef");
    h.game.npcs_offstage.clear();

    h.game.player.tile_x = 27;
    h.game.player.tile_y = 20;
    h.game.player.x = 27.0 * 48.0;
    h.game.player.y = 20.0 * 48.0;
    h.game.player.target_x = h.game.player.x;
    h.game.player.target_y = h.game.player.y;
    h.game.player.moving = false;

    h.walk_to(27, 19);
    h.step_through_portal(KeyCode::Up, "cove_home");
    assert!(
        h.game.npcs.iter().any(|n| n.kind == npc_mod::NpcKind::TurtleElder),
        "Grandma Myrtle should be home",
    );
    h.step_through_portal(KeyCode::Down, "reef");
}

#[test]
fn companion_snaps_to_the_player_after_a_portal_warp() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;
    use robot_buddy_game::input::KeyCode;

    // A swapped-in NPC companion used to keep its old-map coordinates and stale
    // path trail across a warp — landing it in some random spot on the new map,
    // adrift until the player walked up and tripped the adjacency reset. After
    // the fix the companion gets the same post-warp treatment Sparky gets:
    // teleported to the player's side with a cleared queue.
    let mut h = Harness::new(3);
    h.start_dev_game();
    h.game.map = Map::home();
    h.game.npcs = npc_mod::npcs_for_map("home");
    h.game.npcs_offstage.clear();

    // Recruit Mommy as the companion by hand (the swap mechanics are covered by
    // other tests; here we only care about her position after the warp).
    let mut mommy = h.game.npcs.iter().find(|n| n.kind == NpcKind::Mommy).cloned().unwrap();
    h.game.npcs.retain(|n| n.kind != NpcKind::Mommy);
    mommy.start_following();
    // Strand her far from the door with an empty queue — the exact state that
    // used to survive a warp untouched.
    mommy.entity.tile_x = 1; mommy.entity.tile_y = 1;
    mommy.entity.x = 48.0; mommy.entity.y = 48.0;
    mommy.entity.target_x = mommy.entity.x; mommy.entity.target_y = mommy.entity.y;
    h.game.companion = Some(mommy);
    h.game.sparky_parked = true;

    // Stand the player on the tile just above the home→overworld door (4,6).
    h.game.player.tile_x = 4; h.game.player.tile_y = 5;
    h.game.player.x = 4.0 * 48.0; h.game.player.y = 5.0 * 48.0;
    h.game.player.target_x = h.game.player.x; h.game.player.target_y = h.game.player.y;
    h.game.player.moving = false;

    h.step_through_portal(KeyCode::Down, "overworld");

    let c = h.game.companion.as_ref().expect("companion should survive the warp");
    let dist = (c.entity.tile_x as i32 - h.game.player.tile_x as i32).abs()
        + (c.entity.tile_y as i32 - h.game.player.tile_y as i32).abs();
    assert!(dist <= 1,
        "companion should land adjacent to the player after the warp; player at ({},{}), companion at ({},{})",
        h.game.player.tile_x, h.game.player.tile_y, c.entity.tile_x, c.entity.tile_y);
    assert!(!c.entity.moving, "companion should be at rest immediately after the warp");
    assert!(c.is_following(), "companion keeps follower mode across a warp");
    assert!(c.pathing.as_ref().unwrap().is_empty(),
        "companion's stale path trail should be cleared by the warp");
}

#[test]
fn swapping_npc_companions_voices_each_line_by_the_right_character() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;
    use robot_buddy_game::input::KeyCode;

    // Bug: when an NPC handed off to another NPC (e.g. Mommy → Bolt), Sparky
    // narrated both the "joined" and "left" lines — even though he's parked off
    // on his home map and isn't even in the scene. Each line should come from
    // the character it's about: the newcomer greets, the departer says goodbye.
    let mut h = Harness::new(5);
    h.start_dev_game();
    h.game.map = Map::shop();
    h.game.npcs = npc_mod::npcs_for_map("shop");
    h.game.npcs_offstage.clear();

    // Mommy is the current companion; Sparky is parked away off-map.
    let mut mommy = npc_mod::npcs_for_map("home").into_iter()
        .find(|n| n.kind == NpcKind::Mommy).unwrap();
    mommy.start_following();
    h.game.companion = Some(mommy);
    h.game.sparky_parked = true;

    // Stand the player at (4,2), just left of Bolt the Shopkeeper at (5,2), and
    // face him.
    h.game.player.tile_x = 4; h.game.player.tile_y = 2;
    h.game.player.x = 4.0 * 48.0; h.game.player.y = 2.0 * 48.0;
    h.game.player.target_x = h.game.player.x; h.game.player.target_y = h.game.player.y;
    h.game.player.moving = false;
    h.hold(KeyCode::Right); // face the shopkeeper

    h.interact();
    h.select_option("give");
    h.wait_until(|g| g.state == GameState::Dialogue);

    let lines = h.game.dialogue_lines();
    let speakers: Vec<&str> = lines.iter().map(|(s, _)| s.as_str()).collect();
    assert!(speakers.contains(&"Bolt the Shopkeeper"),
        "the newcomer should greet in their own voice; lines were {:?}", lines);
    assert!(speakers.contains(&"Mommy"),
        "the departing companion should say goodbye in her own voice; lines were {:?}", lines);
    assert!(!speakers.contains(&"Sparky"),
        "Sparky isn't in this scene and shouldn't speak; lines were {:?}", lines);
}

#[test]
fn wandering_npc_on_the_dream_portal_crosses_into_the_dream() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;

    // The secret dream portal is just an ordinary door to a wanderer: a kid
    // that lands on it crosses into the dream world like any other portal,
    // landing in the offstage dream roster to reappear when the player visits.
    let mut h = Harness::new(2);
    h.start_dev_game();
    h.game.map = Map::overworld();
    h.game.npcs = npc_mod::npcs_for_map("overworld");
    h.game.npcs_offstage.clear();
    h.game.dreaming = false;
    // Keep the player (and the player-side portal handler) well away from the
    // dream tile so only the NPC handler fires.
    h.game.player.tile_x = 5; h.game.player.tile_y = 8;
    h.game.player.x = 5.0 * 48.0; h.game.player.y = 8.0 * 48.0;
    h.game.player.target_x = h.game.player.x; h.game.player.target_y = h.game.player.y;
    h.game.player.moving = false;

    // Drive the overworld Sage onto the secret dream portal tile (16,14) from
    // the adjacent bridge tile (15,14).
    let kind = h.game.npcs[0].kind;
    {
        let n = &mut h.game.npcs[0];
        n.entity.tile_x = 15; n.entity.tile_y = 14;
        n.entity.x = 15.0 * 48.0; n.entity.y = 14.0 * 48.0;
        n.entity.target_x = n.entity.x; n.entity.target_y = n.entity.y;
        n.entity.moving = false;
        n.entity.start_move(16, 14);
    }
    h.advance(30);

    assert!(!h.game.npcs.iter().any(|n| n.kind == kind),
        "NPC should have left the overworld roster after crossing the dream portal");
    let dream_stash = h.game.npcs_offstage.get("dream")
        .expect("NPC should be stashed in the dream map after crossing the secret portal");
    assert!(dream_stash.iter().any(|n| n.kind == kind),
        "the wanderer should now live in the dream roster; got {:?}",
        dream_stash.iter().map(|n| n.kind).collect::<Vec<_>>());
}

#[test]
fn pushing_an_npc_onto_the_dream_portal_sends_them_into_the_dream() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;
    use robot_buddy_game::input::KeyCode;

    // The player can also deliberately shove a wandering kid through the secret
    // dream portal: push composes with the NPC-portal handler the same way it
    // does for ordinary doors.
    let mut h = Harness::new(4);
    h.start_dev_game();
    h.game.map = Map::overworld();
    h.game.npcs_offstage.clear();
    h.game.dreaming = false;

    // Lone wandering kid on the bridge tile (15,14), right next to the dream
    // portal water tile (16,14). Cooldown frozen so she holds still to be shoved.
    let mut kid = npc_mod::npcs_for_map("home").into_iter()
        .find(|n| n.kind == NpcKind::Kid1).unwrap();
    kid.entity.tile_x = 15; kid.entity.tile_y = 14;
    kid.entity.x = 15.0 * 48.0; kid.entity.y = 14.0 * 48.0;
    kid.entity.target_x = kid.entity.x; kid.entity.target_y = kid.entity.y;
    kid.entity.moving = false;
    kid.wander_cooldown = 9999.0;
    h.game.npcs = vec![kid];

    // Keep Sparky out of the way on the far side of the map.
    h.game.sparky.entity.tile_x = 5; h.game.sparky.entity.tile_y = 8;
    h.game.sparky.entity.x = 5.0 * 48.0; h.game.sparky.entity.y = 8.0 * 48.0;
    h.game.sparky.entity.target_x = h.game.sparky.entity.x; h.game.sparky.entity.target_y = h.game.sparky.entity.y;
    h.game.sparky.entity.moving = false;

    // Player on the bridge at (14,14), pushing Right into the kid.
    h.game.player.tile_x = 14; h.game.player.tile_y = 14;
    h.game.player.x = 14.0 * 48.0; h.game.player.y = 14.0 * 48.0;
    h.game.player.target_x = h.game.player.x; h.game.player.target_y = h.game.player.y;
    h.game.player.moving = false;

    // Build pressure until the push fires (~11 frames), then release so the
    // player doesn't chain onto the portal after the kid clears it.
    for _ in 0..12 { h.hold(KeyCode::Right); }
    h.advance(20);

    assert_eq!(h.game.map.id, "overworld",
        "player should stay on the overworld; only the kid crosses");
    assert!(!h.game.npcs.iter().any(|n| n.kind == NpcKind::Kid1),
        "kid should have left the overworld roster after being pushed through; got {:?}",
        h.game.npcs.iter().map(|n| n.kind).collect::<Vec<_>>());
    let dream = h.game.npcs_offstage.get("dream")
        .expect("dream stash should exist after pushing the kid through");
    assert!(dream.iter().any(|n| n.kind == NpcKind::Kid1),
        "kid should now live in the dream roster; got {:?}",
        dream.iter().map(|n| n.kind).collect::<Vec<_>>());
}

// ─── New-map genericity: a freshly added map ("annex") plus a fresh NPC
// ("Pip") exercise the portal / wander / companion-swap / warp-snap systems
// with zero per-map special-casing. If any of these break, the architecture
// has grown a hidden coupling to the existing map list. ───────────────────

#[test]
fn a_brand_new_map_supports_portals_companions_and_warp_snap() {
    use robot_buddy_game::input::KeyCode;

    let mut h = Harness::new(8);
    h.start_dev_game();

    // Stand on the dev tile just above the Annex door (13,10) and walk through.
    h.game.player.tile_x = 13; h.game.player.tile_y = 9;
    h.game.player.x = 13.0 * 48.0; h.game.player.y = 9.0 * 48.0;
    h.game.player.target_x = h.game.player.x; h.game.player.target_y = h.game.player.y;
    h.game.player.moving = false;

    h.step_through_portal(KeyCode::Down, "annex");
    assert_eq!(h.game.map.id, "annex", "player portal into a new map should work");

    // The new map's wandering NPC loaded from the roster. Freeze her so we can
    // walk up deliberately.
    let pip = h.game.npcs.iter_mut().find(|n| n.kind == NpcKind::Pip)
        .expect("annex roster should spawn Pip");
    assert!(pip.wanders, "Pip should be a wanderer on the new map");
    pip.wander_cooldown = 9999.0;

    // Recruit Pip with a dum dum. The swap dialogue must name her properly —
    // this is the generic display-name path that used to depend on a hardcoded
    // list of map ids (which would have shown the raw "pip" token instead).
    h.walk_to_npc(NpcKind::Pip);
    h.interact();
    h.select_option("give");
    h.wait_until(|g| g.state == GameState::Dialogue);

    let lines = h.game.dialogue_lines();
    assert!(lines.iter().any(|(speaker, _)| speaker == "Pip"),
        "the new-map NPC should greet under her real display name; lines were {:?}", lines);
    // The join line is voiced via display_name_for_buddy_id(joined). The old
    // map-list lookup didn't know about "annex", so it leaked the raw "pip"
    // token as the speaker. Map-agnostic resolution must never do that.
    assert!(!lines.iter().any(|(speaker, _)| speaker == "pip"),
        "raw id token leaked as a speaker — display-name resolution is still map-coupled; lines were {:?}", lines);
    h.finish_dialogue();
    h.wait_until(|g| g.state == GameState::Playing);

    assert_eq!(h.game.companion.as_ref().map(|c| c.kind), Some(NpcKind::Pip),
        "Pip should now be the companion");
    assert!(h.game.sparky_parked, "Sparky parks when an NPC takes over");

    // Walk back to the Annex door and warp out — the companion from a brand-new
    // map gets the same post-warp snap as any other buddy.
    h.walk_to(4, 5);
    h.step_through_portal(KeyCode::Down, "dev");
    assert_eq!(h.game.map.id, "dev");

    let c = h.game.companion.as_ref().expect("Pip should survive the warp");
    let dist = (c.entity.tile_x as i32 - h.game.player.tile_x as i32).abs()
        + (c.entity.tile_y as i32 - h.game.player.tile_y as i32).abs();
    assert!(dist <= 1,
        "Pip should snap adjacent after warping off the new map; player ({},{}), Pip ({},{})",
        h.game.player.tile_x, h.game.player.tile_y, c.entity.tile_x, c.entity.tile_y);
    assert!(c.pathing.as_ref().unwrap().is_empty(),
        "Pip's path trail should be cleared by the warp");
}

#[test]
fn pushing_an_npc_through_a_new_maps_portal_transfers_them() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;
    use robot_buddy_game::input::KeyCode;

    // The NPC-portal handler is map-agnostic: shoving Pip onto the Annex's exit
    // door carries her to the dev map's offstage roster, no annex-specific code.
    let mut h = Harness::new(9);
    h.start_dev_game();
    h.game.map = Map::annex();
    h.game.npcs = npc_mod::npcs_for_map("annex");
    h.game.npcs_offstage.clear();

    let pip_idx = h.game.npcs.iter().position(|n| n.kind == NpcKind::Pip).unwrap();
    {
        let n = &mut h.game.npcs[pip_idx];
        n.entity.tile_x = 4; n.entity.tile_y = 5;
        n.entity.x = 4.0 * 48.0; n.entity.y = 5.0 * 48.0;
        n.entity.target_x = n.entity.x; n.entity.target_y = n.entity.y;
        n.entity.moving = false;
        n.wander_cooldown = 9999.0;
    }

    // Keep Sparky out of the way.
    h.game.sparky.entity.tile_x = 1; h.game.sparky.entity.tile_y = 1;
    h.game.sparky.entity.x = 48.0; h.game.sparky.entity.y = 48.0;
    h.game.sparky.entity.target_x = h.game.sparky.entity.x; h.game.sparky.entity.target_y = h.game.sparky.entity.y;
    h.game.sparky.entity.moving = false;

    // Player above Pip at (4,4), pushing Down toward the door at (4,6).
    h.game.player.tile_x = 4; h.game.player.tile_y = 4;
    h.game.player.x = 4.0 * 48.0; h.game.player.y = 4.0 * 48.0;
    h.game.player.target_x = h.game.player.x; h.game.player.target_y = h.game.player.y;
    h.game.player.moving = false;

    for _ in 0..12 { h.hold(KeyCode::Down); }
    h.advance(20);

    assert_eq!(h.game.map.id, "annex", "player should stay on the annex; only Pip crosses");
    assert!(!h.game.npcs.iter().any(|n| n.kind == NpcKind::Pip),
        "Pip should have left the annex roster after being pushed through");
    let dev = h.game.npcs_offstage.get("dev")
        .expect("dev stash should exist after pushing Pip through the annex door");
    assert!(dev.iter().any(|n| n.kind == NpcKind::Pip),
        "Pip should now live in the dev roster; got {:?}",
        dev.iter().map(|n| n.kind).collect::<Vec<_>>());
}

// ─── Coral reef: paid dive portal + gate-guardian shark ──────────────────

/// Helpers shared by the reef tests: park Sparky out of the way and snap the
/// player to a tile without animating there.
fn park_sparky(h: &mut Harness) {
    h.game.sparky.entity.tile_x = 1;
    h.game.sparky.entity.tile_y = 1;
    h.game.sparky.entity.x = 48.0;
    h.game.sparky.entity.y = 48.0;
    h.game.sparky.entity.target_x = 48.0;
    h.game.sparky.entity.target_y = 48.0;
    h.game.sparky.entity.moving = false;
}

fn snap_player(h: &mut Harness, tx: usize, ty: usize) {
    h.game.player.tile_x = tx;
    h.game.player.tile_y = ty;
    h.game.player.x = tx as f32 * 48.0;
    h.game.player.y = ty as f32 * 48.0;
    h.game.player.target_x = h.game.player.x;
    h.game.player.target_y = h.game.player.y;
    h.game.player.moving = false;
}

#[test]
fn diving_into_the_reef_costs_dum_dums() {
    use robot_buddy_game::input::KeyCode;
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;

    let mut h = Harness::new(11);
    h.start_dev_game(); // 20 dum dums
    // Warp to the overworld grass just below the reef dive spot (17,15).
    h.game.map = Map::overworld();
    h.game.npcs = npc_mod::npcs_for_map("overworld");
    h.game.npcs_offstage.clear();
    h.game.companion = None;
    park_sparky(&mut h);
    snap_player(&mut h, 17, 16);

    // Too poor to dive: Sparky gently turns us back, no transfer.
    h.game.dum_dums = 1;
    let mark = h.mark();
    h.hold(KeyCode::Up);     // step onto the dive tile
    h.advance(24);           // finish the step + portal check
    assert_eq!(h.game.map.id, "overworld", "can't dive without paying the toll");
    h.finish_dialogue();     // dismiss Sparky's "we need more Dum Dums"

    // Now we can afford it — first dive charges the toll.
    snap_player(&mut h, 17, 16);
    h.game.dum_dums = 10;
    h.step_through_portal(KeyCode::Up, "reef");
    assert_eq!(h.game.map.id, "reef", "paying the toll opens the dive");
    assert_eq!(h.game.dum_dums, 7, "the first dive spends the 3-Dum-Dum toll");
    assert!(
        h.events_since(mark).iter().any(|e| matches!(e, GameEvent::DumDumsSpent { .. })),
        "a paid dive emits DumDumsSpent; got {:?}", h.events_since(mark),
    );
    h.finish_dialogue(); // dismiss the "we're underwater!" entry beat

    // The toll is ONE-TIME: warp back to the dive spot and dive again — free now.
    h.game.map = Map::overworld();
    h.game.npcs = npc_mod::npcs_for_map("overworld");
    h.game.npcs_offstage.clear();
    h.game.companion = None;
    park_sparky(&mut h);
    snap_player(&mut h, 17, 16);
    let before_second = h.game.dum_dums; // 7
    h.step_through_portal(KeyCode::Up, "reef");
    assert_eq!(h.game.map.id, "reef", "the unlocked dive still works");
    assert_eq!(h.game.dum_dums, before_second, "a second dive is free (one-time toll)");
}

#[test]
fn a_recruited_buddy_says_the_scene_lines_in_their_own_voice() {
    use robot_buddy_game::input::KeyCode;
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;

    let mut h = Harness::new(11);
    h.start_dev_game();
    h.game.map = Map::overworld();
    h.game.npcs = npc_mod::npcs_for_map("overworld");
    h.game.npcs_offstage.clear();
    snap_player(&mut h, 17, 16);
    h.bring_buddy(NpcKind::Dolphin, "reef");
    let kid = h.game.player_name.clone();

    // Too few Dum Dums for the dive: Echo turns us back, not Sparky's words.
    h.game.dum_dums = 1;
    h.hold(KeyCode::Up);
    h.advance(24);
    let nudge = h.game.dialogue_lines();
    let (speaker, text) = nudge.first().expect("a nudge about the toll");
    assert_eq!(speaker, "Echo", "whoever's along gives the nudge");
    assert!(!text.to_lowercase().contains("boss"), "only Sparky says boss: {text}");
    assert!(text.contains(&kid), "Echo calls the kid by name: {text}");
    h.finish_dialogue();

    // Paid up, the reef is home to her: no "I didn't even rust!".
    snap_player(&mut h, 17, 16);
    h.game.dum_dums = 10;
    h.step_through_portal(KeyCode::Up, "reef");
    let entry = h.game.dialogue_lines();
    let (speaker, text) = entry.first().expect("a reef entry beat");
    assert_eq!(speaker, "Echo");
    assert!(text.starts_with("Eee-eee!") && !text.contains("rust"), "Echo sounds like Echo: {text}");
}

#[test]
fn solving_the_reef_shark_opens_the_passage() {
    use robot_buddy_game::input::KeyCode;
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;

    let mut h = Harness::new(5);
    h.start_dev_game();
    // Warp straight into the reef's lower lagoon.
    h.game.map = Map::reef();
    h.game.npcs = npc_mod::npcs_for_map("reef");
    h.game.npcs_offstage.clear();
    h.game.companion = None;
    park_sparky(&mut h);
    // Freeze ambient critters so they don't wander into the path mid-walk.
    for n in h.game.npcs.iter_mut() { n.wander_cooldown = 9999.0; }
    snap_player(&mut h, 8, 9);

    // Chompy starts as a closed gate plugging the only gap in the coral wall.
    assert!(
        h.game.npcs.iter().any(|n| n.kind == NpcKind::ReefShark && n.gate),
        "the shark starts as a closed gate",
    );

    // Approach the shark from below (the gap's only reachable side) and face up.
    h.walk_to(8, 6);
    h.hold(KeyCode::Up);
    let mark = h.mark();
    h.interact();                                   // gate dialogue + pending challenge
    h.finish_dialogue();                            // dialogue → challenge
    h.wait_until(|g| g.state == GameState::Challenge);
    h.answer_correctly();
    h.wait_until(|g| g.state == GameState::Playing);

    assert!(
        h.events_since(mark).iter().any(|e| matches!(e, GameEvent::GateOpened { .. })),
        "solving the shark emits GateOpened; got {:?}", h.events_since(mark),
    );
    assert!(
        h.game.npcs.iter().any(|n| n.kind == NpcKind::ReefShark && !n.gate),
        "the shark steps aside once its puzzle is solved",
    );
    assert!(
        h.game.gate_is_solved("reef_gate_1"),
        "the solved gate is recorded so it stays open across sessions",
    );
}

#[test]
fn pushing_an_npc_into_an_unvisited_map_keeps_its_regular_residents() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;
    use robot_buddy_game::input::KeyCode;

    // Regression: shoving an NPC into a map whose roster was never stashed must
    // NOT replace that map's residents with just the intruder. Push Pip
    // annex->dev (dev has no stash yet), then follow her in — dev must still
    // have its own regulars alongside Pip.
    let mut h = Harness::new(9);
    h.start_dev_game();
    h.game.map = Map::annex();
    h.game.npcs = npc_mod::npcs_for_map("annex");
    h.game.npcs_offstage.clear();
    h.game.companion = None;

    let pip_idx = h.game.npcs.iter().position(|n| n.kind == NpcKind::Pip).unwrap();
    {
        let n = &mut h.game.npcs[pip_idx];
        n.entity.tile_x = 4; n.entity.tile_y = 5;
        n.entity.x = 4.0 * 48.0; n.entity.y = 5.0 * 48.0;
        n.entity.target_x = n.entity.x; n.entity.target_y = n.entity.y;
        n.entity.moving = false;
        n.wander_cooldown = 9999.0;
    }
    park_sparky(&mut h);
    snap_player(&mut h, 4, 4);

    // Shove Pip down through the annex door at (4,6).
    for _ in 0..12 { h.hold(KeyCode::Down); }
    h.advance(20);
    assert!(!h.game.npcs.iter().any(|n| n.kind == NpcKind::Pip),
        "Pip should have been pushed off the annex");

    // Follow her through the same door into dev.
    h.step_through_portal(KeyCode::Down, "dev");
    assert_eq!(h.game.map.id, "dev");

    // Dev's own residents must still spawn (the bug wiped them)...
    assert!(h.game.npcs.iter().any(|n| n.kind == NpcKind::Sage),
        "dev's regular residents must still be present; got {:?}",
        h.game.npcs.iter().map(|n| n.kind).collect::<Vec<_>>());
    // ...with the pushed-in Pip joining them.
    assert!(h.game.npcs.iter().any(|n| n.kind == NpcKind::Pip),
        "the pushed-in Pip should be present on dev too");
}

// ─── Space: launchpad, rocket fuel, depot refill ─────────────────────────

#[test]
fn launching_from_the_lab_reaches_the_orbital_hub() {
    use robot_buddy_game::input::KeyCode;
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;

    let mut h = Harness::new(3);
    h.start_dev_game();
    h.game.map = Map::lab();
    h.game.npcs = npc_mod::npcs_for_map("lab");
    h.game.npcs_offstage.clear();
    h.game.companion = None;
    park_sparky(&mut h);

    // Stand just below Gizmo's launchpad at (10,2) and blast off.
    snap_player(&mut h, 10, 3);
    let fuel_before = h.game.fuel();
    h.step_through_portal(KeyCode::Up, "space_hub");
    assert_eq!(h.game.map.id, "space_hub", "the launchpad blasts off to the hub");
    assert_eq!(h.game.fuel(), fuel_before, "launching to the hub is free");

    // The Moon is a free hop from the hub.
    h.finish_dialogue(); // "BLAST OFF!" entry beat
    snap_player(&mut h, 3, 3); // just below the Moon pad at (3,2)
    h.step_through_portal(KeyCode::Up, "moon");
    assert_eq!(h.game.map.id, "moon");
    assert_eq!(h.game.fuel(), fuel_before, "the Moon hop costs no fuel");
}

#[test]
fn rocket_jumps_burn_fuel_and_the_depot_refills() {
    use robot_buddy_game::input::KeyCode;
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;

    let mut h = Harness::new(21);
    h.start_dev_game();
    h.game.map = Map::space_hub();
    h.game.npcs = npc_mod::npcs_for_map("space_hub");
    h.game.npcs_offstage.clear();
    h.game.companion = None;
    park_sparky(&mut h);

    // Empty tank: the Mars jump (3 fuel) is gently refused — no transfer.
    h.game.set_fuel(0);
    snap_player(&mut h, 11, 3); // just below the Mars pad at (11,2)
    for _ in 0..24 { h.hold(KeyCode::Up); }
    assert_eq!(h.game.map.id, "space_hub", "an empty tank can't make the Mars jump");
    h.finish_dialogue();

    // Refuel at Tank the fuel droid by solving its puzzle.
    snap_player(&mut h, 12, 8); // just above the depot at (12,9)
    h.hold(KeyCode::Down);      // face the droid
    let mark = h.mark();
    h.interact();
    h.finish_dialogue();        // depot greeting → refill puzzle
    h.wait_until(|g| g.state == GameState::Challenge);
    h.answer_correctly();
    h.wait_until(|g| g.state == GameState::Playing);
    assert_eq!(h.game.fuel(), 10, "solving the depot tops the tank to full");
    assert!(
        h.events_since(mark).iter().any(|e| matches!(e, GameEvent::Refueled { .. })),
        "refueling emits Refueled; got {:?}", h.events_since(mark),
    );

    // Now the Mars jump goes through and burns 3 fuel.
    snap_player(&mut h, 11, 3);
    h.step_through_portal(KeyCode::Up, "mars");
    assert_eq!(h.game.map.id, "mars");
    assert_eq!(h.game.fuel(), 7, "the Mars jump burns 3 fuel");
}

// ─── Concrete "Show me": build it with your hands ─────────

/// Talk to Sparky at band 2 (small + and −, ten-frame territory). Every
/// operation starts at the Concrete stage on a fresh profile.
fn sparky_small_challenge(h: &mut Harness) {
    sparky_small_challenge_for(h, |_| {});
}

/// The same, for a kid whose profile `setup` adjusts first.
fn sparky_small_challenge_for(
    h: &mut Harness,
    setup: impl FnOnce(&mut robot_buddy_domain::learning::learner_profile::LearnerProfile),
) {
    h.start_dev_game();
    h.game.profile.math_band = 2;
    setup(&mut h.game.profile);
    h.hold(KeyCode::Right); // face Sparky (seed 0 rolls a challenge on talk)
    h.interact();
    h.select_option("talk");
    h.finish_dialogue();
    h.wait_until(|g| g.state == GameState::Challenge);
}

#[test]
fn concrete_show_me_opens_a_workspace_the_kid_builds_and_the_quiz_still_decides() {
    let mut h = Harness::new(0);
    sparky_small_challenge(&mut h);

    let mark = h.mark();
    h.press_show_me();
    assert!(h.game.challenge_workspace().is_some(),
        "at the Concrete stage, Show me hands the kid counters, not a picture");

    h.build_the_model();
    let events = h.events_since(mark).to_vec();
    assert!(events.iter().any(|e| matches!(e, GameEvent::ManipulativeOpened { .. })));
    assert!(events.iter().any(|e| matches!(e, GameEvent::ManipulativeBuilt { .. })));
    assert!(!events.iter().any(|e| matches!(e, GameEvent::ChallengeResolved { .. })),
        "building the model is not answering — no free pass");
    assert_eq!(h.game.state, GameState::Challenge);

    h.answer_correctly();
    h.wait_until(|g| g.state == GameState::Playing);
    assert!(h.events_since(mark).iter().any(|e|
        matches!(e, GameEvent::ChallengeResolved { correct: true, .. })));
}

#[test]
fn a_tap_on_a_counter_moves_nothing_it_has_to_be_dragged() {
    let mut h = Harness::new(0);
    sparky_small_challenge(&mut h);
    h.press_show_me();

    let before = h.game.challenge_workspace().unwrap().session.total();
    let spot = h.a_grabbable_counter();
    h.drag(spot, spot); // press and let go in place
    assert_eq!(h.game.challenge_workspace().unwrap().session.total(), before);
    assert!(h.game.challenge_workspace().unwrap().drag.is_none(), "nothing left in hand");
}

#[test]
fn a_counter_dropped_off_target_slides_home() {
    let mut h = Harness::new(0);
    sparky_small_challenge(&mut h);
    h.press_show_me();

    let before = h.game.challenge_workspace().unwrap().session.total();
    let from = h.a_grabbable_counter();
    h.drag(from, (5.0, 5.0)); // the far corner of the screen
    assert_eq!(h.game.challenge_workspace().unwrap().session.total(), before);
    assert_eq!(h.game.state, GameState::Challenge, "a stray drop doesn't close anything");
}

#[test]
fn the_dev_bench_cycles_through_each_manipulative() {
    use robot_buddy_domain::logic::manipulate_concrete::ConcreteKind;
    let mut h = Harness::new(7);
    h.start_dev_game();

    let mut kinds = Vec::new();
    for _ in 0..robot_buddy_game::ui::concrete::BENCH.len() {
        h.open_manipulatives_bench();
        let ws = h.game.challenge_workspace().expect("the bench opens straight into the workspace");
        kinds.push(ws.session.puzzle.kind);
        h.build_the_model();
        h.answer_correctly();
        h.wait_until(|g| g.state == GameState::Playing);
    }
    assert_eq!(kinds, vec![ConcreteKind::AddGroups, ConcreteKind::TakeAway]);
    assert!(h.game.attempt_log.records().is_empty(),
        "bench practice is the parent's demo, not the kid's play, so it stays out of the attempt log");
}

// ─── The attempt log: what a parent's export will show ─────

/// A kid the game rates past the hands-on stage for small sums.
fn past_the_hands_on_stage(p: &mut robot_buddy_domain::learning::learner_profile::LearnerProfile) {
    use robot_buddy_domain::types::{CraStage, Operation};
    for op in [Operation::Add, Operation::Sub] {
        p.cra_stages.insert(op, CraStage::Abstract);
    }
}

fn show_me_is_offered(h: &Harness) -> bool {
    use robot_buddy_game::ui::challenge::ChallengeId;
    let views = h.game.ui_views(common::SCREEN);
    views.challenge.expect("a challenge is up").buttons().contains(&ChallengeId::ShowMe)
}

use robot_buddy_domain::types::Phase;

#[test]
fn a_miss_on_a_small_sum_brings_out_the_counters_at_any_stage() {
    let mut h = Harness::new(0);
    sparky_small_challenge_for(&mut h, past_the_hands_on_stage);
    assert!(h.game.challenge_workspace().is_none(), "nothing out before the kid tries");

    let mark = h.mark();
    h.advance(30);
    press_a_wrong_answer(&mut h);
    assert!(h.game.challenge_workspace().is_some(),
        "a wrong answer on a sum the ten-frames fit puts the counters out");
    assert!(h.events_since(mark).iter().any(|e| matches!(e, GameEvent::ManipulativeOpened { .. })));
    assert!(!show_me_is_offered(&h), "the counters are already out");

    h.build_the_model();
    h.answer_correctly();
    h.wait_until(|g| g.state == GameState::Playing);
    let r = &h.game.attempt_log.records()[0];
    assert_eq!(r.help, robot_buddy_domain::learning::attempt_log::Help::Workspace);
    assert!(r.help_ms.is_some(), "timed from when the counters came out");
    assert!(r.workspace.as_ref().is_some_and(|w| w.built_ms.is_some()));
    assert!(!r.first_try_correct());
}

#[test]
fn a_miss_on_the_last_try_still_gets_a_go_with_the_counters() {
    let mut h = Harness::new(0);
    // Where fast taps or frustration leave it: one miss and it's taught.
    sparky_small_challenge_for(&mut h, |p| p.wrongs_before_teach = 1);
    press_a_wrong_answer(&mut h);
    assert!(h.game.challenge_workspace().is_some());
    assert_eq!(h.game.challenge_phase(), Some(Phase::Feedback), "not straight to the answer");

    h.build_the_model();
    h.answer_correctly();
    h.wait_until(|g| g.state == GameState::Playing);
    assert!(h.game.attempt_log.records()[0].correct);
}

#[test]
fn a_second_miss_with_the_counters_out_goes_on_as_before() {
    let mut h = Harness::new(0);
    sparky_small_challenge(&mut h);
    press_a_wrong_answer(&mut h);
    assert!(h.game.challenge_workspace().is_some());
    h.advance(5);
    press_a_wrong_answer(&mut h);
    assert_eq!(h.game.challenge_phase(), Some(Phase::Teaching),
        "the counters come out once; the next miss is taught");
}

fn press_a_wrong_answer(h: &mut Harness) {
    use robot_buddy_game::input::KeyCode;
    let right = h.game.correct_choice_index().expect("a challenge is up");
    let key = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3][(right + 1) % 3];
    h.press(key);
}

#[test]
fn an_unaided_answer_is_logged_with_its_numbers_and_timing() {
    use robot_buddy_domain::learning::attempt_log::Help;
    use robot_buddy_domain::types::CraStage;
    let mut h = Harness::new(0);
    sparky_small_challenge(&mut h);
    h.advance(90); // the kid thinks for a second and a half
    h.answer_correctly();
    h.wait_until(|g| g.state == GameState::Playing);

    let log = h.game.attempt_log.records();
    assert_eq!(log.len(), 1);
    let r = &log[0];
    use robot_buddy_domain::types::Operation;
    let from_numbers = match r.operation {
        Operation::Add => r.a + r.b,
        Operation::Sub => r.a - r.b,
        _ => r.correct_answer,
    };
    assert_eq!(from_numbers, r.correct_answer, "the logged numbers give the logged answer");
    assert_eq!(r.answers.len(), 1);
    assert_eq!(r.answers[0].value, r.correct_answer);
    assert!(r.answers[0].ms >= 1400, "about a second and a half: {}ms", r.answers[0].ms);
    assert_eq!(r.help, Help::None);
    assert!(r.unaided() && r.first_try_correct() && r.correct);
    assert_eq!(r.cra_stage, CraStage::Concrete, "a fresh profile starts every operation concrete");
}

#[test]
fn the_parent_export_carries_the_log_in_the_shape_analyze_reads() {
    use robot_buddy_domain::learning::attempt_analysis::analyze;
    use robot_buddy_domain::learning::attempt_log::AttemptRecord;
    let mut h = Harness::new(0);
    sparky_small_challenge(&mut h);
    h.answer_correctly();
    h.wait_until(|g| g.state == GameState::Playing);

    let g = &h.game;
    let json = robot_buddy_game::session::build_export(
        &g.player_name, &g.session_log, g.attempt_log.records(), &g.gifts_given,
        g.dum_dums, g.play_time, &g.profile, g.map.id,
    );
    let export: serde_json::Value = serde_json::from_str(&json).unwrap();
    let history: Vec<AttemptRecord> = serde_json::from_value(export["attemptHistory"].clone())
        .expect("analyze deserializes attemptHistory as AttemptRecords");
    assert_eq!(history, g.attempt_log.records());
    assert_eq!(analyze(&history).attempts, 1);
}

#[test]
fn a_miss_then_a_hit_logs_both_answers() {
    let mut h = Harness::new(0);
    sparky_small_challenge(&mut h);
    press_a_wrong_answer(&mut h);
    h.advance(5);
    h.answer_correctly();
    h.wait_until(|g| g.state == GameState::Playing);

    let r = &h.game.attempt_log.records()[0];
    assert_eq!(r.answers.len(), 2);
    assert_ne!(r.answers[0].value, r.correct_answer);
    assert_eq!(r.answers[1].value, r.correct_answer);
    assert!(!r.first_try_correct());
}

#[test]
fn building_the_model_is_logged_as_workspace_help() {
    use robot_buddy_domain::learning::attempt_log::Help;
    let mut h = Harness::new(0);
    sparky_small_challenge(&mut h);
    h.advance(30);
    h.press_show_me();
    h.build_the_model();
    h.answer_correctly();
    h.wait_until(|g| g.state == GameState::Playing);

    let r = &h.game.attempt_log.records()[0];
    assert_eq!(r.help, Help::Workspace);
    assert!(r.help_ms.is_some_and(|ms| ms >= 450), "Show me came after half a second");
    let w = r.workspace.as_ref().expect("the workspace's use is logged");
    assert!(w.built_ms.is_some(), "the model was finished");
    assert!(w.singles + w.rows > 0, "counters were moved");
    assert!(!r.unaided());
}

// ─── Robot Land ─────────────────────────────────────────

#[test]
fn the_bot_pad_in_gizmos_lab_beams_you_to_robot_land_and_back() {
    use robot_buddy_game::input::KeyCode;
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;

    let mut h = Harness::new(5);
    h.start_dev_game();
    h.game.map = Map::lab();
    h.game.npcs = npc_mod::npcs_for_map("lab");
    h.game.npcs_offstage.clear();
    h.game.companion = None;
    park_sparky(&mut h);
    h.game.sparky.entity.tile_x = 3;
    h.game.sparky.entity.x = 3.0 * 48.0;
    h.game.sparky.entity.target_x = 3.0 * 48.0;

    // The pad sits in the lab's west corner at (1,2); step up onto it.
    snap_player(&mut h, 1, 3);
    h.step_through_portal(KeyCode::Up, "robot_land");
    assert_eq!(h.game.map.id, "robot_land");
    assert!(h.game.npcs.iter().any(|n| n.kind == NpcKind::Toaster),
        "Toasty is home to greet arrivals");

    // The return pad is right above the arrival tile.
    h.finish_dialogue();
    h.step_through_portal(KeyCode::Up, "lab");
    assert_eq!(h.game.map.id, "lab");
}

#[test]
fn every_robot_in_robot_land_can_be_walked_to_and_befriended() {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;

    let map = Map::robot_land();
    assert!(map.tiles.iter().all(|r| r.len() == map.width), "Robot Land rows are all the same width");

    let roster = npc_mod::npcs_for_map("robot_land");
    assert_eq!(roster.len(), 9);
    for npc in &roster {
        assert!(npc.can_receive_gifts, "{} should be giftable — every themed critter is a potential buddy", npc.name());
        assert!(!map.is_solid(npc.entity.tile_x, npc.entity.tile_y), "{} is standing inside a wall", npc.name());
    }

    // Walk to each robot in turn from the arrival tile.
    let mut h = Harness::new(9);
    h.start_dev_game();
    h.game.map = map;
    h.game.npcs = roster;
    h.game.npcs_offstage.clear();
    h.game.companion = None;
    park_sparky(&mut h);
    h.warp_to(5, 6);
    for kind in [NpcKind::Toaster, NpcKind::TinyBot, NpcKind::SpringBot, NpcKind::Roomba, NpcKind::SockBot, NpcKind::RustyBot,
                 NpcKind::Sprocket, NpcKind::Rivet, NpcKind::Boombox] {
        // Freeze the wanderers so the target doesn't step away mid-walk.
        for n in h.game.npcs.iter_mut() { n.wanders = false; }
        h.walk_to_npc(kind);
        h.interact();
        assert_eq!(h.game.state, GameState::InteractionMenu, "talking to {kind:?} opens the menu");
        h.press(robot_buddy_game::input::KeyCode::Escape);
        h.wait_until(|g| g.state == GameState::Playing);
    }
}

#[test]
fn every_house_in_robot_land_lets_you_in_to_meet_its_robots_and_back_out() {
    use robot_buddy_game::input::KeyCode;

    let houses = [
        ("bot_house_lamp", 8, [NpcKind::LampBot, NpcKind::HiccupBot]),
        ("bot_house_kitchen", 19, [NpcKind::FridgeBot, NpcKind::WashBot]),
        ("bot_house_bell", 30, [NpcKind::BellBot, NpcKind::MopBot]),
    ];
    let mut h = in_robot_land(13, 1);
    for (house, door_x, residents) in houses {
        // Stroll down to the village street, under the front door, and go in.
        h.walk_to(door_x, 25);
        h.step_through_portal(KeyCode::Up, house);
        h.finish_dialogue();
        for kind in residents {
            assert!(h.game.npcs.iter().any(|n| n.kind == kind), "{kind:?} lives in {house}");
        }
        for kind in residents {
            for n in h.game.npcs.iter_mut() { n.wanders = false; }
            assert!(!h.game.map.is_solid(
                h.game.npcs.iter().find(|n| n.kind == kind).unwrap().entity.tile_x,
                h.game.npcs.iter().find(|n| n.kind == kind).unwrap().entity.tile_y,
            ), "{kind:?} is standing inside the furniture");
            h.walk_to_npc(kind);
            h.interact();
            assert_eq!(h.game.state, GameState::InteractionMenu, "talking to {kind:?} opens the menu");
            h.press(KeyCode::Escape);
            h.wait_until(|g| g.state == GameState::Playing);
        }
        // Back out the door, onto the street just below it.
        h.walk_to(4, 5);
        h.step_through_portal(KeyCode::Down, "robot_land");
        h.finish_dialogue();
        assert_eq!((h.game.player.tile_x, h.game.player.tile_y), (door_x, 25), "you come out of {house} at its front door");
        for n in h.game.npcs.iter_mut() { n.wanders = false; }
    }
}

// ─── Sockbot's Sock Shop ────────────────────────────────

fn in_robot_land(seed: u64, band: u8) -> Harness {
    use robot_buddy_game::tilemap::Map;
    use robot_buddy_game::npc as npc_mod;
    let mut h = Harness::new(seed);
    h.start_dev_game();
    h.game.profile.math_band = band;
    h.game.map = Map::robot_land();
    h.game.npcs = npc_mod::npcs_for_map("robot_land");
    h.game.npcs_offstage.clear();
    h.game.companion = None;
    park_sparky(&mut h);
    for n in h.game.npcs.iter_mut() { n.wanders = false; }
    h.warp_to(5, 6);
    h
}

#[test]
fn sockbot_wears_a_game_here_beacon_and_talking_opens_his_shop() {
    let mut h = in_robot_land(3, 1);
    let sockbot = h.game.npcs.iter().find(|n| n.kind == NpcKind::SockBot).unwrap();
    assert!(sockbot.hosts_minigame().is_some(), "a kid can see there's a game at Sockbot's");
    let mark = h.mark();
    h.open_sock_shop();
    assert!(h.events_since(mark).iter().any(|e| matches!(e, GameEvent::SockShopStarted { .. })));
}

#[test]
fn the_right_number_of_pairs_socks_every_foot_and_pays_dum_dums() {
    for band in [1u8, 3, 5] {
        let mut h = in_robot_land(11, band);
        h.open_sock_shop();
        let before = h.game.dum_dums;
        h.give_the_right_pairs();
        let a = h.game.active_socks().unwrap();
        assert!(a.session.win_done(), "band {band}: every foot socked");
        assert_eq!(h.game.dum_dums, before + robot_buddy_game::game::SOCK_PAY + robot_buddy_game::game::SOCK_CLEAN_BONUS,
            "band {band}: paid, with the first-try bonus");

        // Next robot steps up.
        h.tap(robot_buddy_game::ui::UiAction::Socks(robot_buddy_game::ui::socks::SockId::Next));
        assert!(!h.game.active_socks().unwrap().session.win_done(), "band {band}: a fresh order");
        assert_eq!(h.game.state, GameState::SockShop);
    }
}

/// Too few and a foot stays cold; too many and the spares bounce back. The
/// kid's count is kept, and they go again. Never "wrong".
#[test]
fn a_miss_is_a_cold_foot_or_spare_socks_and_the_kid_goes_again() {
    use robot_buddy_domain::logic::socks::{Fit, SockPhase};
    let mut h = in_robot_land(5, 2);
    h.open_sock_shop();
    let need = h.sock_order().pairs_needed();
    let before = h.game.dum_dums;

    h.give_pairs(need + 1);
    let a = h.game.active_socks().unwrap();
    assert_eq!(a.session.phase, SockPhase::Choosing, "back at the counter, ready to go again");
    assert_eq!(a.session.sent, Some(Fit::Spare { pairs: 1 }));
    assert_eq!(a.session.pairs, need + 1, "the count is kept so the kid adjusts from it");
    assert!(!a.caption.to_lowercase().contains("wrong"), "{:?}", a.caption);

    h.give_pairs(need - 1);
    assert!(matches!(h.game.active_socks().unwrap().session.sent, Some(Fit::Short { .. })));

    h.give_pairs(need);
    assert!(h.game.active_socks().unwrap().session.win_done());
    assert_eq!(h.game.dum_dums, before + robot_buddy_game::game::SOCK_PAY, "socked on the third try: no first-try bonus");
}

/// Every order handed over is a pairing data point, and only that: it never
/// moves the math band, the rolling window, or skip counting.
#[test]
fn sock_orders_count_against_pairing_only() {
    let mut h = in_robot_land(8, 4);
    h.open_sock_shop();
    let (pairs, skip) = (h.game.profile.pairs_confidence, h.game.profile.skip_count_confidence);
    let need = h.sock_order().pairs_needed();
    for _ in 0..4 {
        h.give_pairs(need + 2);
    }
    h.give_pairs(need);

    assert_eq!(h.game.profile.math_band, 4, "four misses and a win leave the band alone");
    assert!(h.game.profile.rolling_window.entries.is_empty(), "nor reach the window the band is judged by");
    assert!(h.game.profile.pairs_confidence < pairs, "they do say pairing isn't there yet");
    assert_eq!(h.game.profile.skip_count_confidence, skip);
    let orders: Vec<_> = h.game.attempt_log.records().iter().filter(|r| r.is_pairing()).collect();
    assert_eq!(orders.len(), 5, "every hand-over is in the parent's log");
    assert_eq!(orders.iter().filter(|r| r.correct).count(), 1);
    assert!(orders.iter().all(|r| r.correct_answer == need as i32));
}

#[test]
fn the_sock_shop_can_be_left_by_tap_or_escape() {
    let mut h = in_robot_land(2, 1);
    h.open_sock_shop();
    h.tap(robot_buddy_game::ui::UiAction::Socks(robot_buddy_game::ui::socks::SockId::Leave));
    assert_eq!(h.game.state, GameState::Playing);
    assert!(h.game.active_socks().is_none());

    h.open_sock_shop();
    h.press(KeyCode::Escape);
    assert_eq!(h.game.state, GameState::Playing);
}

#[test]
fn the_sock_shop_plays_from_the_keyboard() {
    let mut h = in_robot_land(4, 3);
    h.open_sock_shop();
    let need = h.sock_order().pairs_needed();
    for _ in 0..need {
        h.press(KeyCode::Up);
    }
    h.press(KeyCode::Enter);
    h.wait_for_sockbot();
    assert!(h.game.active_socks().unwrap().session.win_done());
}

/// On the web the finger landing and Bevy's press on the answer button can
/// arrive a frame apart; the answer must still count, in the intake quiz and
/// in a challenge out in the world.
#[test]
fn tapping_an_answer_counts_when_the_press_trails_the_finger() {
    use robot_buddy_domain::types::Phase;

    let mut h = Harness::new(42);
    h.start_new_game("Test");
    h.finish_dialogue();
    h.wait_until(|g| g.correct_choice_index().is_some());
    h.tap_right_answer_split();
    assert_eq!(h.game.challenge_phase(), Some(Phase::Complete), "the intake answer tap didn't register");

    let mut h = Harness::new(0);
    h.start_dev_game();
    h.hold(KeyCode::Right);
    h.interact();
    h.select_option("talk");
    h.finish_dialogue();
    h.wait_until(|g| g.state == GameState::Challenge);
    h.tap_right_answer_split();
    assert_eq!(h.game.challenge_phase(), Some(Phase::Complete), "the challenge answer tap didn't register");
}

#[test]
fn the_music_follows_the_kid_from_place_to_puzzle_to_fanfare() {
    use robot_buddy_game::audio::music::Track;
    use robot_buddy_game::input::KeyCode;
    let mut h = Harness::new(0);
    assert_eq!(h.game.music(), Some(Track::Title), "the title screen has its theme");

    h.start_dev_game();
    assert_eq!(h.game.music(), Some(Track::Home), "the dev room is indoors");

    // A challenge swaps the place's tune for the quiet thinking music, and back.
    h.hold(KeyCode::Right);
    h.interact();
    h.select_option("talk");
    h.finish_dialogue();
    h.wait_until(|g| g.state == GameState::Challenge);
    assert_eq!(h.game.music(), Some(Track::Thinking), "no beat while the kid thinks");
    h.answer_correctly();
    h.wait_until(|g| g.state == GameState::Playing);
    assert_eq!(h.game.music(), Some(Track::Home), "the room's tune comes back");

    // Finishing a quest plays the fanfare once, then the place's tune again.
    let mut h = Harness::new(7);
    h.start_dev_game();
    h.walk_to(2, 9);
    h.step_through_portal(KeyCode::Left, "control");
    h.walk_to_npc(NpcKind::CtrlStartQuest);
    h.interact();
    h.wait_until(|g| g.state == GameState::Quest);
    assert_eq!(h.game.music(), Some(Track::Thinking));
    h.play_quest();
    assert_eq!(h.game.music(), Some(Track::Hooray), "a finished quest gets a fanfare");
    h.wait_until(|g| g.music() != Some(Track::Hooray));
    assert_eq!(h.game.music(), Some(Track::Home), "then the room's tune again");
}

/// The buddy sits in with the band: Sparky plays each tune as written, and a
/// new buddy brings their own groove to the very same tune.
#[test]
fn whoever_tags_along_plays_the_tune_their_own_way() {
    use robot_buddy_game::audio::music::{buddy_style, Buddy, Style};
    use robot_buddy_game::npc as npc_mod;
    use robot_buddy_game::tilemap::Map;
    let mut h = Harness::new(21);
    h.start_dev_game();
    h.game.dum_dums = 5;
    h.game.map = Map::home();
    h.game.npcs = npc_mod::npcs_for_map("home");
    h.game.npcs_offstage.clear();
    h.warp_to(5, 3);
    let before = h.game.music_cue();
    assert_eq!(before.buddy, Style::AS_WRITTEN, "Sparky plays it as written");

    h.walk_to_npc(NpcKind::Kid1);
    h.interact();
    h.select_option("give");
    h.finish_dialogue();
    let after = h.game.music_cue();
    assert_eq!(after.track, before.track, "same place, same tune");
    assert_eq!(after.buddy, buddy_style(Buddy::Npc(NpcKind::Kid1)), "Tali brings her own style");
    assert_ne!(after.buddy, before.buddy);
}

/// Misses run the buddy's battery down and the band thins out; a right answer
/// charges it again. A kid who's struggling gets the gentlest band. None of
/// it is on screen, and none of it ever goes silent or stings.
#[test]
fn misses_tire_the_band_and_a_right_answer_or_a_dum_dum_perks_it_up() {
    let mut h = Harness::new(0);
    h.start_dev_game();
    assert_eq!(h.game.music_cue().tired, 0);
    let keys = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3];
    // Talking to Sparky rolls a challenge now and then; chat until it does.
    let talk_to_sparky = |h: &mut Harness| {
        h.hold(KeyCode::Right);
        for _ in 0..20 {
            h.interact();
            h.select_option("talk");
            h.finish_dialogue();
            h.run_until(|g| g.state != GameState::Dialogue, 300);
            if h.game.state == GameState::Challenge { break; }
        }
        assert_eq!(h.game.state, GameState::Challenge);
        let right = h.game.correct_choice_index().unwrap();
        (0..3).filter(|&i| i != right).map(|i| keys[i]).collect::<Vec<_>>()
    };

    // A miss runs the battery down a notch; a right answer charges it full.
    let wrong = talk_to_sparky(&mut h);
    h.press(wrong[0]);
    assert_eq!(h.game.music_cue().tired, 1, "a miss runs the battery down a notch");
    h.advance(30);
    h.answer_correctly();
    assert_eq!(h.game.music_cue().tired, 0, "a right answer charges it full");
    h.wait_until(|g| g.state == GameState::Playing);

    // Two misses: the band thins more, but the tune itself carries on.
    let wrong = talk_to_sparky(&mut h);
    h.press(wrong[0]);
    h.advance(30);
    h.press(wrong[1]);
    assert_eq!(h.game.music_cue().tired, 2, "another, and the band thins more");
    let m = h.game.music_cue().arrangement().mix;
    assert!(m[0] > 0.5 && m[2] > 0.5, "never silent: the tune and the bass play on");

    // A Dum Dum for Sparky is a full charge too.
    while h.game.state != GameState::Playing {
        h.press(KeyCode::Space);
        h.advance(10);
    }
    assert!(h.game.music_cue().gentle, "a struggling kid gets the gentlest band, before any help shows");
    h.game.dum_dums = 3;
    h.interact();
    h.select_option("give");
    h.finish_dialogue();
    assert_eq!(h.game.music_cue().tired, 0, "a Dum Dum charges the battery");
}

/// Counting plays the melody: each hop Shelly counts rings the next note.
#[test]
fn shellys_counted_hops_ring_climbing_notes() {
    let mut h = on_the_reef(41, 1);
    h.open_pearl_hop();
    h.skip_shelly_demo();
    h.game.take_score_notes();
    let aim = h.winning_aim();
    h.toss_shelly(aim);
    let notes = h.game.take_score_notes();
    assert!(!notes.is_empty(), "the counted stones ring out");
    assert_eq!(notes, (1..=notes.len() as u32).collect::<Vec<_>>(), "one, two, three… each the next note up");
}

// ─── The wedding dance ──────────────────────────────────

#[test]
fn boombox_wears_a_game_here_beacon_and_everyone_at_the_wedding_starts_the_dance() {
    let mut h = in_robot_land(3, 1);
    let boombox = h.game.npcs.iter().find(|n| n.kind == NpcKind::Boombox).unwrap();
    assert!(boombox.hosts_minigame().is_some(), "a kid can see there's a game at the wedding");
    for who in [NpcKind::Boombox, NpcKind::Sprocket, NpcKind::Rivet] {
        let mark = h.mark();
        h.open_wedding_dance(who);
        assert!(h.events_since(mark).iter().any(|e| matches!(e, GameEvent::DanceStarted { .. })), "{who:?}");
        h.press(KeyCode::Escape);
        assert_eq!(h.game.state, GameState::Playing);
    }
}

/// The heart of it: dance the right number of steps, land on your partner,
/// catch a toffee, and the next dance is called straight away.
#[test]
fn landing_on_your_partner_catches_a_toffee_and_the_dancing_goes_on() {
    for band in [0u8, 1, 3, 5, 7] {
        let mut h = in_robot_land(11 + band as u64, band);
        h.open_wedding_dance(NpcKind::Boombox);
        let (toffees, dum_dums) = (h.game.toffees, h.game.dum_dums);
        let mark = h.mark();
        h.dance_to_partner();
        assert_eq!(h.game.toffees, toffees + 1, "band {band}: caught a toffee");
        assert_eq!(h.game.dum_dums, dum_dums, "band {band}: toffees, not Dum Dums, from dancing");
        assert!(h.events_since(mark).iter().any(|e| matches!(e, GameEvent::DanceWon { tries: 1, .. })), "band {band}");

        h.wait_for_next_dance();
        assert_eq!(h.game.state, GameState::WeddingDance, "band {band}: the dancing goes on");
        assert_eq!(h.game.active_dance().unwrap().session.tries, 0, "band {band}: a fresh dance");
    }
}

/// Short and you're still on your side of your partner; past and you're on
/// the far side. Either way you stay where you landed and dance again from
/// there. Never "wrong".
#[test]
fn a_miss_leaves_you_where_you_landed_and_you_dance_again() {
    use robot_buddy_domain::logic::dance::{DancePhase, Landing};
    let mut h = in_robot_land(5, 3);
    h.open_wedding_dance(NpcKind::Rivet);
    let r = h.dance_round();
    let need = r.steps_needed();
    let toffees = h.game.toffees;

    h.dance_steps(need + 2);
    let a = h.game.active_dance().unwrap();
    assert_eq!(a.session.phase, DancePhase::Choosing, "ready to go again");
    assert_eq!(a.session.landing, Some(Landing::Past { steps: 2 }));
    assert_eq!(a.session.round.steps_from(a.session.at), 2, "you're two steps past, and dance from there");
    assert!(!a.caption.to_lowercase().contains("wrong"), "{:?}", a.caption);

    h.dance_steps(1);
    assert_eq!(h.game.active_dance().unwrap().session.landing, Some(Landing::Short { steps: 1 }));
    h.dance_steps(1);
    assert!(h.game.active_dance().unwrap().session.phase == DancePhase::Won);
    assert_eq!(h.game.toffees, toffees + 1, "a toffee however many goes it took");
}

/// Every dance is a distance data point, and only that: never the math band,
/// the rolling window, or another minigame's skill.
#[test]
fn dances_count_against_distances_only() {
    let mut h = in_robot_land(8, 4);
    h.open_wedding_dance(NpcKind::Boombox);
    let (dist, pairs) = (h.game.profile.distance_confidence, h.game.profile.pairs_confidence);
    let need = h.dance_round().steps_needed();
    for _ in 0..3 {
        // Short every time: a step's worth at a time.
        h.dance_steps(1);
    }
    let left = h.game.active_dance().unwrap().session.round.steps_from(h.game.active_dance().unwrap().session.at);
    h.dance_steps(left);

    assert_eq!(h.game.profile.math_band, 4, "misses and a win leave the band alone");
    assert!(h.game.profile.rolling_window.entries.is_empty(), "nor reach the window the band is judged by");
    assert!(h.game.profile.distance_confidence < dist, "they do say distances aren't there yet");
    assert_eq!(h.game.profile.pairs_confidence, pairs);
    let dances: Vec<_> = h.game.attempt_log.records().iter().filter(|r| r.is_dancing()).collect();
    assert_eq!(dances.len(), 4, "every dance is in the parent's log");
    assert_eq!(dances.iter().filter(|r| r.correct).count(), 1);
    assert_eq!(dances[0].correct_answer, need as i32);
}

#[test]
fn the_dance_can_be_left_by_tap_or_escape_and_plays_from_the_keyboard() {
    let mut h = in_robot_land(2, 2);
    h.open_wedding_dance(NpcKind::Boombox);
    h.tap(robot_buddy_game::ui::UiAction::Dance(robot_buddy_game::ui::dance::DanceId::Leave));
    assert_eq!(h.game.state, GameState::Playing);
    assert!(h.game.active_dance().is_none());

    h.open_wedding_dance(NpcKind::Boombox);
    let need = h.dance_round().steps_needed();
    for _ in 0..need {
        h.press(KeyCode::Up);
    }
    h.press(KeyCode::Enter);
    h.wait_for_dance();
    assert_eq!(h.game.active_dance().unwrap().session.phase, robot_buddy_domain::logic::dance::DancePhase::Won);
    h.press(KeyCode::Escape);
    assert_eq!(h.game.state, GameState::Playing);
}

/// Sparky LOVES toffee: give him one and a Dum Dum comes back.
#[test]
fn a_toffee_for_sparky_gets_you_a_dum_dum() {
    let mut h = Harness::new(42);
    h.start_dev_game();
    h.game.toffees = 2;
    let dum_dums = h.game.dum_dums;
    // Player spawns next to Sparky; turn to face him.
    h.hold(KeyCode::Right);
    let mark = h.mark();
    h.interact();
    h.select_option("toffee");
    h.wait_until(|g| g.state == GameState::Dialogue);
    h.finish_dialogue();
    h.wait_until(|g| g.state == GameState::Playing);
    assert_eq!(h.game.toffees, 1);
    assert_eq!(h.game.dum_dums, dum_dums + 1);
    assert!(h.events_since(mark).iter().any(|e| matches!(e, GameEvent::ToffeeGiven { toffees_left: 1, dum_dums: 1 })));
}

/// The band at the wedding plays the hora; picking steps rings them out as
/// notes, and landing on your partner gets the fanfare, then the hora again.
#[test]
fn the_wedding_band_plays_the_hora_and_cheers_a_landed_dance() {
    use robot_buddy_game::audio::music::Track;
    let mut h = in_robot_land(11, 1);
    h.open_wedding_dance(NpcKind::Boombox);
    assert_eq!(h.game.music(), Some(Track::Wedding));
    h.game.take_score_notes();
    h.dance_to_partner();
    assert!(!h.game.take_score_notes().is_empty(), "each step counted rings a note");
    assert_eq!(h.game.music(), Some(Track::Hooray), "a landed dance gets the fanfare");
    h.wait_until(|g| g.music() != Some(Track::Hooray));
    assert_eq!(h.game.music(), Some(Track::Wedding), "then the hora plays on");
}
