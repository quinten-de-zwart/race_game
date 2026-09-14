#![allow(dead_code)]
#![allow(unused)]

use bevy::{input::keyboard, prelude::*};

#[derive(Component, Default)]
#[require(Transform)]
struct Position(Vec3);

#[derive(Component)]
struct Player {
    movement_speed: f32,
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
            movement_speed: 200.,
            rotation_speed: f32::to_radians(360.),
        },
        Position(Vec3::ZERO),
    ));
}

fn player_movement(
    time: Res<Time>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    query: Single<(&Player, &mut Transform, &mut Position)>,
    window: Single<&Window>,
) {
    let (player, mut transform, mut position) = query.into_inner();
    let delta = player.movement_speed * time.delta_secs();

    if keyboard_input.pressed(KeyCode::KeyW) {
        position.0.y += delta;
    }

    if keyboard_input.pressed(KeyCode::KeyS) {
        position.0.y -= delta;
    }
    if keyboard_input.pressed(KeyCode::KeyA) {
        position.0.x -= delta;
    }
    if keyboard_input.pressed(KeyCode::KeyD) {
        position.0.x += delta;
    }

    transform.translation = position.0;

    let half_size = Vec3::new(window.width() / 2., window.height() / 2., 0.);
    position.0 = position.0.min(half_size).max(-half_size);
    transform.translation = position.0;
}
