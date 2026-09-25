#![allow(dead_code)]
#![allow(unused)]

use bevy::prelude::*;

#[derive(Component, Default)]
#[require(Transform)]
pub struct Velocity(pub Vec3);

#[derive(Component)]
pub struct Player {
    pub max_speed: f32,
    pub rotation_speed: f32,
}

pub fn player_movement(
    time: Res<Time>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    query: Single<(&Player, &mut Transform, &mut Velocity)>,
    window: Single<&Window>,
) {
    let (player, mut transform, mut velocity) = query.into_inner();
    let dt = time.delta_secs();
    let mut rotation_factor: f32 = 0.;
    let mut movement_factor: f32 = 0.;
    let is_moving = velocity.0.length_squared() > 0.1;

    if keyboard_input.pressed(KeyCode::KeyW) {
        movement_factor += 1.;
    }

    if keyboard_input.pressed(KeyCode::KeyS) {
        movement_factor -= 1.;
    }
    if keyboard_input.pressed(KeyCode::KeyA) && is_moving {
        rotation_factor += 1.;
    }
    if keyboard_input.pressed(KeyCode::KeyD) && is_moving {
        rotation_factor -= 1.;
    }

    transform.rotate_z(rotation_factor * player.rotation_speed * dt);
    let forward = transform.rotation * Vec3::Y;

    velocity.0 += forward * movement_factor * player.max_speed * dt;
    velocity.0 = velocity.0.clamp_length_max(player.max_speed);

    if movement_factor == 0.0 {
        velocity.0 *= (1.0 - dt * 10.0).max(0.0);
    }

    transform.translation += velocity.0 * dt;

    let win = Vec2::new(window.width(), window.height());
    let scale = (MAP_SIZE.x / win.x).min(MAP_SIZE.y / win.y);
    let half = win * scale / 2.;
    let xy = transform.translation.truncate().clamp(-half, half);
    transform.translation.x = xy.x;
    transform.translation.y = xy.y;
}

pub const MAP_SIZE: Vec2 = Vec2::new(1440., 960.);
