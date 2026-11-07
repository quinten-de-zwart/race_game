#![allow(dead_code)]
#![allow(unused)]

use bevy::{gizmos::cross, light::gizmos, prelude::*};
use bevy_ecs_tilemap::helpers::transform;

#[derive(Component, Default)]
#[require(Transform)]
pub struct Velocity(pub Vec3);

#[derive(Component)]
pub struct Player {
    pub max_speed: f32,
    pub rotation_speed: f32,
}

#[derive(Component, Clone, Copy)]
pub enum PlayerId {
    One,
    Two,
}

#[derive(Component, Default)]
pub struct Score(pub u32);

#[derive(Component)]
pub struct ScoreboardText;

#[derive(Component, Default)]
pub struct RaceProgress {
    pub laps: u32,
    pub next_checkpoint: usize,
    previous_position: Vec2,
    initialized: bool,
}

#[derive(Clone, Copy)]
pub struct CheckpointGate {
    pub start: Vec2,
    pub end: Vec2,
}

#[derive(Resource, Default)]
pub struct Checkpoints(pub Vec<CheckpointGate>);

pub const MAP_SIZE: Vec2 = Vec2::new(1440., 960.);

fn crossed_gate_forward(from: Vec2, to: Vec2, gate: &CheckpointGate) -> bool {
    let movement = to - from;
    let line = gate.end - gate.start;
    let denominator = movement.perp_dot(line);

    if denominator.abs() < 0.0001 {
        return false;
    }

    let offset = gate.start - from;

    let t = offset.perp_dot(line) / denominator;
    let u = offset.perp_dot(movement) / denominator;

    let from_side = line.perp_dot(from - gate.start);
    let to_side = line.perp_dot(to - gate.start);

    (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) && from_side <= 0.0 && to_side > 0.0
}

pub fn update_race_progress(
    checkpoints: Res<Checkpoints>,
    mut cars: Query<(&Transform, &mut RaceProgress, &mut Score)>,
) {
    if checkpoints.0.is_empty() {
        return;
    }

    for (transform, mut progress, mut score) in &mut cars {
        let current_position = transform.translation.truncate();

        if !progress.initialized {
            progress.previous_position = current_position;
            progress.initialized = true;
            continue;
        }

        let previous_position = progress.previous_position;

        let gate = &checkpoints.0[progress.next_checkpoint];

        if crossed_gate_forward(previous_position, current_position, gate) {
            progress.next_checkpoint += 1;

            if progress.next_checkpoint == checkpoints.0.len() {
                progress.laps += 1;
                score.0 += 1;

                progress.next_checkpoint = 0;

                info!("Player completed a lap! Score: {}", score.0);
            }
        }

        progress.previous_position = current_position;
    }
}

pub fn update_scoreboard(
    scores: Query<(&PlayerId, &Score)>,
    mut scoreboard: Query<&mut Text, With<ScoreboardText>>,
) {
    let mut player1_score = 0;
    let mut player2_score = 0;

    for (player_id, score) in &scores {
        match *player_id {
            PlayerId::One => player1_score = score.0,
            PlayerId::Two => player2_score = score.0,
        }
    }
    for mut text in &mut scoreboard {
        text.0 = format!(
            "Player1: {}        Player2:{}",
            player1_score, player2_score
        )
    }
}

pub fn player_movement(
    time: Res<Time>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut query: Query<(&Player, &PlayerId, &mut Transform, &mut Velocity)>,
    window: Single<&Window>,
) {
    let dt = time.delta_secs();
    let win = Vec2::new(window.width(), window.height());

    for (player, player_id, mut transform, mut velocity) in &mut query {
        let (up, down, left, right) = match player_id {
            PlayerId::One => (
                keyboard_input.pressed(KeyCode::KeyW),
                keyboard_input.pressed(KeyCode::KeyS),
                keyboard_input.pressed(KeyCode::KeyA),
                keyboard_input.pressed(KeyCode::KeyD),
            ),
            PlayerId::Two => (
                keyboard_input.pressed(KeyCode::ArrowUp),
                keyboard_input.pressed(KeyCode::ArrowDown),
                keyboard_input.pressed(KeyCode::ArrowLeft),
                keyboard_input.pressed(KeyCode::ArrowRight),
            ),
        };

        let is_moving = velocity.0.length_squared() > 0.1;
        let mut movement_factor: f32 = 0.0;
        let mut rotation_factor: f32 = 0.0;

        if up {
            movement_factor += 0.5;
        }
        if down {
            movement_factor -= 0.5;
        }
        if left && is_moving {
            rotation_factor += 1.0;
        }
        if right && is_moving {
            rotation_factor -= 1.0;
        }

        transform.rotate_z(rotation_factor * player.rotation_speed * dt);
        let forward = transform.rotation * Vec3::Y;

        velocity.0 += forward * movement_factor * player.max_speed * dt;
        velocity.0 = velocity.0.clamp_length_max(player.max_speed);

        if movement_factor == 0.0 {
            velocity.0 *= (1.0 - dt * 5.0).max(0.0);
        }

        transform.translation += velocity.0 * dt;

        let half = MAP_SIZE / 2.;
        let car_half = 0.5;
        let next = transform.translation.truncate() + velocity.0.truncate() * dt;
        let clamped = next.clamp(-half + car_half, half - car_half);

        if (clamped.x - next.x).abs() > f32::EPSILON {
            velocity.0.x = 0.;
        }
        if (clamped.y - next.y).abs() > f32::EPSILON {
            velocity.0.y = 0.;
        }
        transform.translation.x = clamped.x;
        transform.translation.y = clamped.y;
    }
}

// for testing
pub fn draw_checkpoints(mut gizmos: Gizmos, checkpoints: Res<Checkpoints>) {
    for (index, gate) in checkpoints.0.iter().enumerate() {
        let color = if index + 1 == checkpoints.0.len() {
            Color::srgb(1., 0., 0.)
        } else {
            Color::srgb(1., 1., 0.)
        };

        gizmos.line_2d(gate.start, gate.end, color);
    }
}
