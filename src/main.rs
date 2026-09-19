#![allow(dead_code)]
#![allow(unused)]

use bevy::{input::keyboard, prelude::*};

#[derive(Component, Default)]
#[require(Transform)]
struct Velocity(Vec3);

#[derive(Component)]
struct Player {
    max_speed: f32,
    rotation_speed: f32,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(FixedUpdate, player_movement)
        .run();
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((Camera2d, Transform::from_xyz(0., 0., 0.)));

    let car_sprite = Sprite::from_image(asset_server.load("car.png"));
    commands.spawn((
        car_sprite,
        Transform::from_scale(Vec3::new(0.175, 0.175, 1.0)),
        Player {
            max_speed: 1000.,
            rotation_speed: f32::to_radians(90.),
        },
        Velocity(Vec3::ZERO),
    ));
}

fn player_movement(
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

    let half_size = Vec3::new(window.width() / 2., window.height() / 2., 0.);
    transform.translation = transform.translation.min(half_size).max(-half_size);
}
