#![allow(dead_code)]
#![allow(unused)]

use std::f32;

use bevy::prelude::*;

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

pub const MAP_SIZE: Vec2 = Vec2::new(1440., 960.);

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
