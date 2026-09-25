#![allow(dead_code)]
#![allow(unused)]

use bevy::{input::keyboard, prelude::*};
use bevy_ecs_tiled::prelude::*;
use race_game::*;

const MAX_SPEED: f32 = 800.;
const ROTATION_SPEED: f32 = f32::to_radians(120.);

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(TiledPlugin::default())
        .add_systems(Startup, setup)
        .add_systems(FixedUpdate, player_movement)
        .run();
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    let car_sprite = Sprite::from_image(asset_server.load("car.png"));
    let car_size = Vec3::new(1., 1., 1.);
    commands.spawn((Camera2d, Transform::from_xyz(0., 0., 0.)));

    commands.spawn((
        car_sprite,
        Transform::from_scale(car_size),
        Player {
            max_speed: MAX_SPEED,
            rotation_speed: ROTATION_SPEED,
        },
        Velocity(Vec3::ZERO),
    ));
}
