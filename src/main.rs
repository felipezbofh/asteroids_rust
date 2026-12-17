use asteroids_rust::audio_macos::AudioOutput;
use asteroids_rust::controller::{ControllerManager, ControllerProfile};
use asteroids_rust::game::{AsteroidsGame, GameInputs, GameMode, SCREEN_HEIGHT, SCREEN_WIDTH};
use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "Asteroids (1979) — Native Rust Clone".to_owned(),
        window_width: 1120,
        window_height: 860,
        window_resizable: true,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = AsteroidsGame::new(true);
    let audio = AudioOutput::new();
    let mut controllers = ControllerManager::new();

    let mut screen_img = Image::gen_image_color(SCREEN_WIDTH as u16, SCREEN_HEIGHT as u16, BLACK);
    screen_img.bytes.copy_from_slice(&game.framebuffer);
    let screen_tex = Texture2D::from_image(&screen_img);
    screen_tex.set_filter(FilterMode::Linear);

    let mut paused = false;
    let mut muted = false;
    let mut show_panel = false;
    let mut show_help = true;
    let mut accum = 0.0f32;
    let mut status_msg = String::new();
    let mut status_timer = 0.0f32;
    let mut startup_frames: u32 = 0;
    let mut start_armed = false;
    let mut prev_pad_start1 = false;
    let mut prev_pad_start2 = false;
    let mut pending_start1 = false;
    let mut pending_start2 = false;

    loop {
        let dt = get_frame_time().min(0.05);
        let (pad_inputs, pad_ui) = controllers.poll();
        startup_frames = startup_frames.saturating_add(1);

        let raw_start1 =
            is_key_down(KeyCode::Key1) || is_key_down(KeyCode::Enter) || pad_inputs.start1;
        let raw_start2 = is_key_down(KeyCode::Key2) || pad_inputs.start2;
        if startup_frames > 15 && !raw_start1 && !raw_start2 {
            start_armed = true;
        }
        if start_armed {
            let pad_s1_edge = pad_inputs.start1 && !prev_pad_start1;
            let pad_s2_edge = pad_inputs.start2 && !prev_pad_start2;
            if is_key_pressed(KeyCode::Key1) || is_key_pressed(KeyCode::Enter) || pad_s1_edge {
                pending_start1 = true;
            }
            if is_key_pressed(KeyCode::Key2) || pad_s2_edge {
                pending_start2 = true;
            }
        }
        prev_pad_start1 = pad_inputs.start1;
        prev_pad_start2 = pad_inputs.start2;

        if is_key_pressed(KeyCode::Tab) || is_key_pressed(KeyCode::E) || pad_ui.toggle_panel {
            show_panel = !show_panel;
        }
        if is_key_pressed(KeyCode::M) {
            muted = !muted;
        }
        if is_key_pressed(KeyCode::P) {
            paused = !paused;
        }
        if is_key_pressed(KeyCode::H) {
            show_help = !show_help;
        }
        if is_key_pressed(KeyCode::F5) || pad_ui.cycle_profile {
            controllers.selected_profile = controllers.selected_profile.next();
            status_msg = format!(
                "Controller Profile: {} (Active: {})",
                controllers.selected_profile.label(),
                controllers.active_profile_label()
            );
            status_timer = 2.5;
        }
        if is_key_pressed(KeyCode::F3) {
            game.free_play = !game.free_play;
            status_msg = if game.free_play {
                "Mode: FREE PLAY".to_string()
            } else {
                "Mode: 1 COIN 1 PLAY".to_string()
            };
            status_timer = 2.0;
        }
        if is_key_pressed(KeyCode::R) {
            game.reset();
            paused = false;
            status_msg = "Game Reset".to_string();
            status_timer = 1.8;
        }

        let inputs = GameInputs {
            rotate_left: is_key_down(KeyCode::Left)
                || is_key_down(KeyCode::A)
                || pad_inputs.rotate_left,
            rotate_right: is_key_down(KeyCode::Right)
                || is_key_down(KeyCode::D)
                || pad_inputs.rotate_right,
            thrust: is_key_down(KeyCode::Up) || is_key_down(KeyCode::W) || pad_inputs.thrust,
            fire: is_key_down(KeyCode::Space)
                || is_key_down(KeyCode::Z)
                || is_key_down(KeyCode::LeftControl)
                || pad_inputs.fire,
            hyperspace: is_key_down(KeyCode::Down)
                || is_key_down(KeyCode::S)
                || is_key_down(KeyCode::X)
                || is_key_down(KeyCode::LeftShift)
                || pad_inputs.hyperspace,
            p2_rotate_left: is_key_down(KeyCode::J) || pad_inputs.p2_rotate_left,
            p2_rotate_right: is_key_down(KeyCode::L) || pad_inputs.p2_rotate_right,
            p2_thrust: is_key_down(KeyCode::I) || pad_inputs.p2_thrust,
            p2_fire: is_key_down(KeyCode::K) || pad_inputs.p2_fire,
            p2_hyperspace: is_key_down(KeyCode::O) || pad_inputs.p2_hyperspace,
            start1: pending_start1,
            start2: pending_start2,
            coin1: is_key_down(KeyCode::Key5) || is_key_down(KeyCode::C) || pad_inputs.coin1,
            coin2: is_key_down(KeyCode::Key6) || pad_inputs.coin2,
        };

        let mut stepped = false;
        if paused {
            if is_key_pressed(KeyCode::Period) {
                game.step_frame(inputs);
                pending_start1 = false;
                pending_start2 = false;
                stepped = true;
            }
        } else {
            accum += dt;
            let frame_step = 1.0f32 / 60.0f32;
            let mut steps = 0;
            while accum >= frame_step && steps < 3 {
                accum -= frame_step;
                let step_inputs = GameInputs {
                    start1: pending_start1,
                    start2: pending_start2,
                    ..inputs
                };
                game.step_frame(step_inputs);
                pending_start1 = false;
                pending_start2 = false;
                if !muted {
                    audio.push_samples(&game.audio_samples);
                }
                stepped = true;
                steps += 1;
            }
        }

        if stepped {
            screen_img.bytes.copy_from_slice(&game.framebuffer);
            screen_tex.update(&screen_img);
        }

        if status_timer > 0.0 {
            status_timer = (status_timer - dt).max(0.0);
        }

        clear_background(Color::from_rgba(11, 13, 20, 255));

        let win_w = screen_width();
        let win_h = screen_height();
        let has_pad = !controllers.controllers.is_empty();
        let footer_h = if show_help {
            if has_pad { 52.0 } else { 32.0 }
        } else {
            0.0
        };
        let panel_w = if show_panel {
            (win_w * 0.40).clamp(360.0, 520.0)
        } else {
            0.0
        };
        let play_area_w = (win_w - panel_w).max(200.0);
        let play_area_h = (win_h - footer_h).max(200.0);

        let pad = 16.0;
        let avail_w = (play_area_w - pad * 2.0).max(100.0);
        let avail_h = (play_area_h - pad * 2.0).max(100.0);
        let scale = (avail_w / SCREEN_WIDTH as f32).min(avail_h / SCREEN_HEIGHT as f32);
        let draw_w = (SCREEN_WIDTH as f32 * scale).floor();
        let draw_h = (SCREEN_HEIGHT as f32 * scale).floor();
        let draw_x = ((play_area_w - draw_w) * 0.5).floor();
        let draw_y = ((play_area_h - draw_h) * 0.5).floor();

        draw_rectangle(
            draw_x - 6.0,
            draw_y - 6.0,
            draw_w + 12.0,
            draw_h + 12.0,
            Color::from_rgba(18, 22, 34, 255),
        );
        draw_rectangle_lines(
            draw_x - 6.0,
            draw_y - 6.0,
            draw_w + 12.0,
            draw_h + 12.0,
            2.0,
            Color::from_rgba(65, 95, 145, 255),
        );

        draw_texture_ex(
            &screen_tex,
            draw_x,
            draw_y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(draw_w, draw_h)),
                ..Default::default()
            },
        );

        if paused {
            draw_rectangle(
                draw_x + 16.0,
                draw_y + 12.0,
                180.0,
                28.0,
                Color::from_rgba(0, 0, 0, 200),
            );
            draw_text("PAUSED (. step)", draw_x + 24.0, draw_y + 31.0, 18.0, YELLOW);
        }

        if status_timer > 0.0 {
            draw_rectangle(
                draw_x + 10.0,
                draw_y + draw_h - 38.0,
                draw_w - 20.0,
                28.0,
                Color::from_rgba(15, 22, 38, 220),
            );
            draw_text(
                &status_msg,
                draw_x + 18.0,
                draw_y + draw_h - 19.0,
                16.0,
                SKYBLUE,
            );
        }

        if show_panel {
            draw_side_panel(
                play_area_w,
                0.0,
                panel_w,
                win_h - footer_h,
                &game,
                &mut controllers,
                muted,
            );
        }

        if show_help {
            draw_rectangle(
                0.0,
                win_h - footer_h,
                win_w,
                footer_h,
                Color::from_rgba(17, 20, 30, 255),
            );
            draw_line(
                0.0,
                win_h - footer_h,
                win_w,
                win_h - footer_h,
                1.0,
                Color::from_rgba(45, 55, 80, 255),
            );
            let mode_str = if game.free_play { "FREE" } else { "1C/1C" };
            let legend = format!(
                "[5/C] Coin ({})  [1/Enter] 1P  [2] 2P  [A/D, L/R] Rot  [W/Up] Thrust  [Space/Z] Fire  [S/Dn/Shift] Hyper  |  [Tab] Panel  [F5] Pad: {}  [M] Mute  [F3] {}  [R] Reset",
                game.credits,
                controllers.active_profile_label(),
                mode_str
            );
            let top_y = if has_pad { win_h - 32.0 } else { win_h - 11.0 };
            draw_text(
                &legend,
                12.0,
                top_y,
                13.5,
                Color::from_rgba(195, 205, 225, 255),
            );
            if has_pad {
                let pad_name = &controllers.controllers[0].name;
                let pad_line = format!(
                    "Pad ({} - {}): {}",
                    pad_name,
                    controllers.active_profile_label(),
                    controllers.active_controls_summary()
                );
                draw_text(
                    &pad_line,
                    12.0,
                    win_h - 11.0,
                    13.5,
                    Color::from_rgba(120, 225, 175, 255),
                );
            }
        }

        next_frame().await;
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_side_panel(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    game: &AsteroidsGame,
    controllers: &mut ControllerManager,
    muted: bool,
) {
    draw_rectangle(x, y, w, h, Color::from_rgba(16, 19, 28, 255));
    draw_line(x, y, x, y + h, 1.5, Color::from_rgba(50, 62, 92, 255));

    let pad = 14.0;
    let mut cy = y + 26.0;
    draw_text("ASTEROIDS CLONE — STATUS & CONTROLLERS", x + pad, cy, 17.0, SKYBLUE);
    cy += 22.0;

    let p = game.cur_player();
    let mode_name = match game.mode {
        GameMode::Attract => "Attract",
        GameMode::PlayerBanner => "Player Banner",
        GameMode::Playing => "Playing",
        GameMode::PlayerDeath => "Player Death",
        GameMode::HighScoreEntry => "High Score Entry",
        GameMode::GameOver => "Game Over",
    };
    let saucer_str = match &game.saucer {
        Some(s) => match s.kind {
            asteroids_rust::game::SaucerKind::Large => "Large (200)",
            asteroids_rust::game::SaucerKind::Small => "Small (1000)",
        },
        None => "None",
    };
    draw_text(
        &format!(
            "State: {}  |  Wave: {}  Lives: {}  Rocks: {}",
            mode_name,
            p.wave,
            p.lives,
            p.asteroids.len()
        ),
        x + pad,
        cy,
        14.0,
        LIGHTGRAY,
    );
    cy += 20.0;
    draw_text(
        &format!(
            "Audio: {}  |  Saucer: {}",
            if muted { "MUTED" } else { "ON" },
            saucer_str,
        ),
        x + pad,
        cy,
        14.0,
        LIGHTGRAY,
    );
    cy += 20.0;
    draw_text(
        &format!(
            "P1: {}  |  P2: {}  |  High: {}",
            game.players[0].score, game.players[1].score, game.high_score
        ),
        x + pad,
        cy,
        14.0,
        LIGHTGRAY,
    );
    cy += 28.0;

    draw_text(
        "Controller Profile ([F5] or R3 to cycle):",
        x + pad,
        cy,
        14.5,
        SKYBLUE,
    );
    cy += 10.0;
    let profiles = [
        ControllerProfile::Auto,
        ControllerProfile::Ps5,
        ControllerProfile::Xbox,
        ControllerProfile::Generic,
    ];
    let pw = (w - pad * 2.0 - 18.0) / 4.0;
    let mouse = mouse_position();
    let clicked = is_mouse_button_pressed(MouseButton::Left);

    for (i, prof) in profiles.iter().enumerate() {
        let px = x + pad + i as f32 * (pw + 6.0);
        let active = controllers.selected_profile == *prof;
        let hovered =
            mouse.0 >= px && mouse.0 <= px + pw && mouse.1 >= cy && mouse.1 <= cy + 26.0;
        if clicked && hovered {
            controllers.selected_profile = *prof;
        }
        let bg = if active {
            Color::from_rgba(48, 120, 90, 255)
        } else if hovered {
            Color::from_rgba(36, 44, 68, 255)
        } else {
            Color::from_rgba(24, 29, 44, 255)
        };
        draw_rectangle(px, cy, pw, 26.0, bg);
        draw_text(prof.label(), px + 6.0, cy + 17.0, 12.5, WHITE);
    }
    cy += 40.0;

    if controllers.controllers.is_empty() {
        draw_rectangle(
            x + pad,
            cy,
            w - pad * 2.0,
            56.0,
            Color::from_rgba(24, 28, 42, 255),
        );
        draw_text(
            "No game controller detected.",
            x + pad + 10.0,
            cy + 22.0,
            15.0,
            YELLOW,
        );
        draw_text(
            "Pair/plug PS5 DualSense, Xbox, or USB/BT HID gamepad.",
            x + pad + 10.0,
            cy + 42.0,
            13.0,
            LIGHTGRAY,
        );
        cy += 72.0;
    } else {
        for (idx, c) in controllers.controllers.iter().enumerate() {
            let eff = c.effective_kind(controllers.selected_profile);
            let mapped = asteroids_rust::controller::map_snapshot_with_kind(&c.state, eff);
            draw_rectangle(
                x + pad,
                cy,
                w - pad * 2.0,
                76.0,
                Color::from_rgba(24, 29, 44, 255),
            );
            draw_text(
                &format!("P{}: {} [{} -> {}]", idx + 1, c.name, c.backend, eff.label()),
                x + pad + 8.0,
                cy + 18.0,
                13.5,
                Color::from_rgba(120, 225, 175, 255),
            );
            draw_text(
                &format!(
                    "Stick ({:+.2},{:+.2}) | L:{} R:{} T:{} F:{} H:{} | Coin:{} 1P:{} 2P:{}",
                    c.state.stick_x,
                    c.state.stick_y,
                    mapped.rotate_left as u8,
                    mapped.rotate_right as u8,
                    mapped.thrust as u8,
                    mapped.fire as u8,
                    mapped.hyperspace as u8,
                    mapped.coin as u8,
                    mapped.start1 as u8,
                    mapped.start2 as u8
                ),
                x + pad + 8.0,
                cy + 40.0,
                12.0,
                LIGHTGRAY,
            );
            draw_text(
                &format!(
                    "S:{} E:{} W:{} N:{} L1:{} R1:{} L2:{} R2:{} Sel:{} St:{}",
                    c.state.south as u8,
                    c.state.east as u8,
                    c.state.west as u8,
                    c.state.north as u8,
                    c.state.l1 as u8,
                    c.state.r1 as u8,
                    c.state.l2 as u8,
                    c.state.r2 as u8,
                    c.state.select as u8,
                    c.state.start as u8
                ),
                x + pad + 8.0,
                cy + 60.0,
                12.5,
                Color::from_rgba(180, 200, 225, 255),
            );
            cy += 86.0;
        }
    }

    cy += 8.0;
    draw_text("Controller Profile Reference:", x + pad, cy, 14.5, SKYBLUE);
    cy += 20.0;
    let specs = [
        ("PS5 DualSense", "Rot: D-Pad/Stick | Thrust: Up/R2/Tri | Fire: X/Sq | Hyper: O/Dn"),
        ("  Menu/System", "Coin: Create/L1 | 1P: Options | 2P: R1/Pad | Panel: L3/PS"),
        ("Xbox Series/One", "Rot: D-Pad/Stick | Thrust: Up/RT/Y | Fire: A/X | Hyper: B/Dn"),
        ("  Menu/System", "Coin: View/LB | 1P: Menu | 2P: RB/Share | Panel: L3/Xbox"),
        ("Generic Pad/Stick", "Rot: D-Pad/Stick | Thrust: Up/R2/N | Fire: S/W | Hyper: E/Dn"),
        ("  Menu/System", "Coin: Sel/L1 | 1P: Start | 2P: R1 | Panel: L3/Home"),
    ];
    for (title, desc) in specs {
        draw_text(title, x + pad, cy, 13.0, Color::from_rgba(240, 210, 120, 255));
        cy += 16.0;
        draw_text(
            desc,
            x + pad + 8.0,
            cy,
            11.8,
            Color::from_rgba(190, 200, 220, 255),
        );
        cy += 20.0;
    }
}
