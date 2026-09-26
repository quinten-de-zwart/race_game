#![allow(dead_code)]
#![allow(unused)]

use bevy::{input::keyboard, prelude::*};
use bevy_ecs_tiled::prelude::*;
use bevy_ecs_tilemap::prelude::*;
use race_game::*;

const MAX_SPEED: f32 = 500.;
const ROTATION_SPEED: f32 = f32::to_radians(120.);

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.build().set(ImagePlugin::default_nearest()))
        .add_plugins(TiledPlugin::default())
        .add_systems(Startup, setup)
        .add_systems(FixedUpdate, player_movement)
        .run();
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    let car_sprite1 = Sprite::from_image(asset_server.load("car1.png"));
    let car_sprite2 = Sprite::from_image(asset_server.load("car2.png"));
    let car_size = Vec3::new(1., 1., 1.);

    let map = TiledMap(asset_server.load("world/untitled.tmx"));

    commands.spawn((Camera2d, Transform::from_xyz(0., 0., 0.)));
    commands.spawn((
        car_sprite2,
        PlayerId::Two,
        Transform::from_xyz(-15., 253., 0.)
            .with_scale(car_size)
            .with_rotation(Quat::from_rotation_z(1.570796)),
        Player {
            max_speed: MAX_SPEED,
            rotation_speed: ROTATION_SPEED,
        },
        Velocity(Vec3::ZERO),
    ));
    commands.spawn((
        car_sprite1,
        PlayerId::One,
        Transform::from_xyz(50., 190., 0.)
            .with_scale(car_size)
            .with_rotation(Quat::from_rotation_z(1.570796)),
        Player {
            max_speed: MAX_SPEED,
            rotation_speed: ROTATION_SPEED,
        },
        Velocity(Vec3::ZERO),
    ));
    commands.spawn((map, TilemapAnchor::Center, Transform::from_xyz(0., 0., -1.)));
}
