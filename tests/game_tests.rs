use asteroids_rust::assets::{
    glyph_for_char, ASTEROID_SHAPES, COPYRIGHT_SEGS, FONT_GLYPHS, SAUCER_SEGS, SHIP_SEGS,
    SHRAPNEL_FRAMES, THRUST_SEGS,
};
use asteroids_rust::audio::{
    AsteroidsAudio, ExplosionSize, SaucerSound, SfxKind, SAMPLES_PER_FRAME,
};
use asteroids_rust::controller::{
    detect_controller_kind, map_snapshot_with_kind, ControllerInfo, ControllerManager,
    ControllerProfile, DetectedKind, GamepadSnapshot,
};
use asteroids_rust::game::{
    Asteroid, AsteroidSize, AsteroidsGame, GameInputs, GameMode, Saucer, SaucerKind, SCREEN_HEIGHT,
    SCREEN_WIDTH,
};

fn enter_playing(game: &mut AsteroidsGame, two_players: bool) {
    assert!(game.start_game(two_players));
    for _ in 0..80 {
        if game.mode == GameMode::Playing {
            break;
        }
        game.step_frame(GameInputs::default());
    }
    assert_eq!(game.mode, GameMode::Playing);
}

#[test]
fn assets_decoded_cleanly_and_polygons_valid() {
    assert_eq!(SHIP_SEGS.len(), 5);
    assert_eq!(THRUST_SEGS.len(), 2);
    assert_eq!(SAUCER_SEGS.len(), 10);
    assert_eq!(COPYRIGHT_SEGS.len(), 9);
    assert_eq!(ASTEROID_SHAPES.len(), 4);
    assert_eq!(SHRAPNEL_FRAMES.len(), 4);
    assert_eq!(FONT_GLYPHS.len(), 37);

    // Every asteroid shape is a closed loop in [-32, 32]
    for shape in ASTEROID_SHAPES {
        assert!(shape.len() >= 10);
        for seg in shape {
            assert!(seg.x0.abs() <= 32 && seg.y0.abs() <= 32);
            assert!(seg.x1.abs() <= 32 && seg.y1.abs() <= 32);
            assert!(seg.z > 0);
        }
        assert_eq!(shape.first().unwrap().x0, shape.last().unwrap().x1);
        assert_eq!(shape.first().unwrap().y0, shape.last().unwrap().y1);
    }

    // Distinct font glyphs
    assert_ne!(glyph_for_char('A'), glyph_for_char('B'));
    assert_ne!(glyph_for_char('0'), glyph_for_char('9'));
    assert!(glyph_for_char(' ').is_empty());
    for ch in '0'..='9' {
        assert!(!glyph_for_char(ch).is_empty());
    }
    for ch in 'A'..='Z' {
        assert!(!glyph_for_char(ch).is_empty());
    }
}

#[test]
fn audio_all_voices_and_sfx_produce_valid_pcm() {
    let mut out = Vec::new();

    for high in [false, true] {
        let mut audio = AsteroidsAudio::new();
        audio.trigger_thump(high);
        audio.step_frame_audio(&mut out);
        assert_eq!(out.len(), SAMPLES_PER_FRAME);
        let peak = out.iter().map(|s| s.abs()).fold(0.0f32, f32::max);
        assert!(peak > 0.02, "Thump ({high}) produced near-zero output");
        assert!(out.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
    }

    for sfx in [
        SfxKind::Coin,
        SfxKind::Fire,
        SfxKind::SaucerFire,
        SfxKind::Hyperspace,
        SfxKind::ExtraLife,
        SfxKind::Explosion(ExplosionSize::Small),
        SfxKind::Explosion(ExplosionSize::Medium),
        SfxKind::Explosion(ExplosionSize::Large),
        SfxKind::Explosion(ExplosionSize::Ship),
    ] {
        let mut audio = AsteroidsAudio::new();
        audio.play_sfx(sfx);
        let mut peak = 0.0f32;
        for _ in 0..4 {
            audio.step_frame_audio(&mut out);
            assert_eq!(out.len(), SAMPLES_PER_FRAME);
            for &s in &out {
                assert!(s.is_finite() && s.abs() <= 1.0);
                peak = peak.max(s.abs());
            }
        }
        assert!(peak > 0.01, "SFX {:?} produced near-zero output", sfx);
    }

    for mode in [SaucerSound::Large, SaucerSound::Small] {
        let mut audio = AsteroidsAudio::new();
        audio.set_saucer(mode);
        audio.step_frame_audio(&mut out);
        let peak = out.iter().map(|s| s.abs()).fold(0.0f32, f32::max);
        assert!(peak > 0.01, "Saucer {:?} produced near-zero output", mode);
    }

    let mut audio = AsteroidsAudio::new();
    audio.set_thrust(true);
    let mut peak = 0.0f32;
    for _ in 0..4 {
        audio.step_frame_audio(&mut out);
        peak = peak.max(out.iter().map(|s| s.abs()).fold(0.0f32, f32::max));
    }
    assert!(peak > 0.01, "Thrust noise produced near-zero output");
}

#[test]
fn controller_detection_profiles_and_mappings() {
    assert_eq!(
        detect_controller_kind("DualSense Wireless Controller", "Gamepad", Some(0x054C)),
        DetectedKind::Ps5
    );
    assert_eq!(
        detect_controller_kind("Xbox Wireless Controller", "Gamepad", Some(0x045E)),
        DetectedKind::Xbox
    );
    assert_eq!(
        detect_controller_kind("8BitDo Arcade Stick", "HID", Some(0x2DC8)),
        DetectedKind::Generic
    );

    let snap = GamepadSnapshot {
        stick_x: -0.8,
        stick_y: 0.7,
        south: true,
        east: true,
        l1: true,
        start: true,
        touchpad: true,
        l3: true,
        l2: true,
        r3: true,
        ..Default::default()
    };

    let ps5 = map_snapshot_with_kind(&snap, DetectedKind::Ps5);
    assert!(ps5.rotate_left);
    assert!(!ps5.rotate_right);
    assert!(ps5.thrust);
    assert!(ps5.fire);
    assert!(ps5.hyperspace);
    assert!(ps5.coin);
    assert!(ps5.start1);
    assert!(ps5.start2);
    assert!(ps5.toggle_panel);
    assert!(ps5.toggle_scanlines);
    assert!(ps5.cycle_profile);

    let mut mgr = ControllerManager::new();
    mgr.controllers.push(ControllerInfo {
        name: "DualSense Wireless Controller".to_string(),
        category: "Gamepad".to_string(),
        backend: "GameController",
        vendor_id: Some(0x054C),
        detected_kind: DetectedKind::Ps5,
        state: snap,
    });
    let (inputs, ui) = mgr.evaluate_controllers();
    assert!(inputs.rotate_left && inputs.thrust && inputs.fire && inputs.hyperspace);
    assert!(inputs.coin1 && inputs.start1 && inputs.start2);
    assert!(ui.toggle_panel && ui.toggle_scanlines && ui.cycle_profile);

    // Second frame with held buttons should not re-trigger edge UI events.
    let (_inputs2, ui2) = mgr.evaluate_controllers();
    assert!(!ui2.toggle_panel && !ui2.toggle_scanlines && !ui2.cycle_profile);

    assert_eq!(ControllerProfile::Auto.next(), ControllerProfile::Ps5);
}

#[test]
fn free_play_vs_coin_mode_and_start_gating() {
    let mut game = AsteroidsGame::new(false);
    assert_eq!(game.mode, GameMode::Attract);
    assert!(!game.start_game(false));

    game.insert_coin();
    assert_eq!(game.credits, 1);
    assert!(!game.start_game(true)); // 2P needs 2 credits
    assert!(game.start_game(false));
    assert_eq!(game.credits, 0);

    // Free Play allows 1P and 2P with 0 credits
    let mut fp_game = AsteroidsGame::new(true);
    assert!(fp_game.start_game(true));
    assert_eq!(fp_game.num_players, 2);
}

#[test]
fn ship_rotation_thrust_wrap_and_bullet_cap() {
    let mut game = AsteroidsGame::new(true);
    enter_playing(&mut game, false);
    game.cur_player_mut().asteroids.clear();
    game.cur_player_mut().saucer_timer = 9999;

    // Rotate right then thrust
    for _ in 0..10 {
        game.step_frame(GameInputs {
            rotate_right: true,
            thrust: true,
            ..Default::default()
        });
    }
    assert!(game.ship.angle > 0.5);
    assert!(game.ship.vx > 0.2);

    // Wrap around right edge
    game.ship.x = SCREEN_WIDTH as f32 - 2.0;
    game.ship.vx = 5.0;
    game.step_frame(GameInputs::default());
    assert!(game.ship.x < 10.0);

    // Fire cap: tapping fire 6 times yields at most 4 bullets
    for _ in 0..6 {
        game.step_frame(GameInputs {
            fire: true,
            ..Default::default()
        });
        game.step_frame(GameInputs::default());
    }
    assert_eq!(game.bullets.len(), 4);
}

#[test]
fn asteroid_splitting_scoring_and_wave_progression() {
    assert_eq!(AsteroidsGame::wave_asteroid_count(1), 4);
    assert_eq!(AsteroidsGame::wave_asteroid_count(2), 6);
    assert_eq!(AsteroidsGame::wave_asteroid_count(3), 8);
    assert_eq!(AsteroidsGame::wave_asteroid_count(4), 10);
    assert_eq!(AsteroidsGame::wave_asteroid_count(5), 11);
    assert_eq!(AsteroidsGame::wave_asteroid_count(9), 11);

    let mut game = AsteroidsGame::new(true);
    enter_playing(&mut game, false);
    game.cur_player_mut().asteroids.clear();
    game.cur_player_mut().saucer_timer = 9999;

    // Place 1 large asteroid directly in front of the upright ship
    let (sx, sy) = (game.ship.x, game.ship.y);
    game.cur_player_mut().asteroids.push(Asteroid {
        x: sx,
        y: sy - 80.0,
        vx: 0.0,
        vy: 0.0,
        size: AsteroidSize::Large,
        shape_idx: 0,
    });

    // Fire bullet straight up
    game.step_frame(GameInputs {
        fire: true,
        ..Default::default()
    });
    for _ in 0..15 {
        game.step_frame(GameInputs::default());
    }

    assert_eq!(game.cur_player().score, 20);
    assert_eq!(game.cur_player().asteroids.len(), 2);
    assert!(game
        .cur_player()
        .asteroids
        .iter()
        .all(|a| a.size == AsteroidSize::Medium));

    // Destroy both medium -> 4 small -> wave clear -> wave 2 (6 large)
    game.cur_player_mut().asteroids.clear();
    for _ in 0..100 {
        game.step_frame(GameInputs::default());
    }
    assert_eq!(game.cur_player().wave, 2);
    assert_eq!(game.cur_player().asteroids.len(), 6);
}

#[test]
fn extra_life_at_10000_and_saucer_kill() {
    let mut game = AsteroidsGame::new(true);
    enter_playing(&mut game, false);
    game.cur_player_mut().asteroids.clear();
    game.cur_player_mut().saucer_timer = 9999;
    game.cur_player_mut().score = 9_500;
    assert_eq!(game.cur_player().lives, 3);

    // Spawn small saucer (1,000 pts) directly above ship
    game.saucer = Some(Saucer {
        x: game.ship.x,
        y: game.ship.y - 70.0,
        vx: 0.0,
        vy: 0.0,
        kind: SaucerKind::Small,
        fire_timer: 999,
        steer_timer: 999,
    });

    game.step_frame(GameInputs {
        fire: true,
        ..Default::default()
    });
    for _ in 0..12 {
        game.step_frame(GameInputs::default());
    }

    assert!(game.saucer.is_none());
    assert_eq!(game.cur_player().score, 10_500);
    assert_eq!(game.cur_player().lives, 4);
}

#[test]
fn two_player_alternating_and_high_score_entry() {
    let mut game = AsteroidsGame::new(true);
    enter_playing(&mut game, true);
    assert_eq!(game.current_player, 0);

    // Give P1 a score and collide with an asteroid so P1 loses a life
    game.cur_player_mut().asteroids.clear();
    game.cur_player_mut().saucer_timer = 9999;
    game.players[0].score = 1_500;
    game.players[0].lives = 1;
    game.players[1].lives = 1;

    let (sx, sy) = (game.ship.x, game.ship.y);
    game.cur_player_mut().asteroids.push(Asteroid {
        x: sx,
        y: sy,
        vx: 0.0,
        vy: 0.0,
        size: AsteroidSize::Small,
        shape_idx: 1,
    });

    for _ in 0..100 {
        game.step_frame(GameInputs::default());
        if game.mode == GameMode::PlayerBanner {
            break;
        }
    }
    assert_eq!(game.mode, GameMode::PlayerBanner);
    assert_eq!(game.current_player, 1);

    // Let P2 lose their last life too -> should enter HighScoreEntry for P1 (1,600 pts)
    for _ in 0..80 {
        game.step_frame(GameInputs::default());
    }
    assert_eq!(game.mode, GameMode::Playing);
    game.cur_player_mut().asteroids.clear();
    let (sx, sy) = (game.ship.x, game.ship.y);
    game.cur_player_mut().asteroids.push(Asteroid {
        x: sx,
        y: sy,
        vx: 0.0,
        vy: 0.0,
        size: AsteroidSize::Small,
        shape_idx: 0,
    });
    for _ in 0..120 {
        game.step_frame(GameInputs::default());
        if game.mode == GameMode::HighScoreEntry {
            break;
        }
    }
    assert_eq!(game.mode, GameMode::HighScoreEntry);

    // Select 'B', 'C', 'A' and confirm all 3 letters
    game.step_frame(GameInputs {
        rotate_right: true,
        ..Default::default()
    });
    game.step_frame(GameInputs {
        hyperspace: true,
        ..Default::default()
    });
    game.step_frame(GameInputs::default());
    game.step_frame(GameInputs {
        rotate_right: true,
        ..Default::default()
    });
    game.step_frame(GameInputs::default());
    game.step_frame(GameInputs {
        rotate_right: true,
        ..Default::default()
    });
    game.step_frame(GameInputs {
        hyperspace: true,
        ..Default::default()
    });
    game.step_frame(GameInputs::default());
    game.step_frame(GameInputs {
        hyperspace: true,
        ..Default::default()
    });

    assert!(!game.high_scores.is_empty());
    assert_eq!(game.high_scores[0].initials, ['B', 'C', 'A']);
    assert_eq!(game.high_scores[0].score, 1_600);
}

#[test]
fn framebuffer_dimensions_and_attract_renders_non_black() {
    let mut game = AsteroidsGame::new(true);
    assert_eq!(game.framebuffer.len(), SCREEN_WIDTH * SCREEN_HEIGHT * 4);
    for _ in 0..10 {
        game.step_frame(GameInputs::default());
    }
    let lit_pixels = game
        .framebuffer
        .chunks_exact(4)
        .filter(|px| px[0] > 20 || px[1] > 20 || px[2] > 20)
        .count();
    assert!(lit_pixels > 500, "Expected visible vector artwork, got {lit_pixels} lit pixels");
}
