#![allow(dead_code)]
#![allow(unused)]

use bevy::ecs::system::command;
use bevy::ui_widgets::{Activate, Button};
use bevy::{input::keyboard, prelude::*};
use bevy_ecs_tiled::prelude::*;
use bevy_ecs_tilemap::prelude::*;
use race_game::*;

pub const MAX_SPEED: f32 = 250.;
pub const ROTATION_SPEED: f32 = f32::to_radians(120.);

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb_u8(47, 107, 38)))
        .insert_resource(Checkpoints(vec![
            CheckpointGate {
                start: Vec2::new(-300., 128.),
                end: Vec2::new(-300., 320.),
            },
            CheckpointGate {
                start: Vec2::new(-500.0, 0.0),
                end: Vec2::new(-700.0, 0.0),
            },
            CheckpointGate {
                start: Vec2::new(0.0, -140.0),
                end: Vec2::new(0.0, -340.0),
            },
            CheckpointGate {
                start: Vec2::new(440.0, 0.0),
                end: Vec2::new(690.0, 0.0),
            },
            CheckpointGate {
                start: Vec2::new(-128.0, 128.0),
                end: Vec2::new(-128.0, 320.0),
            },
        ]))
        .add_plugins(DefaultPlugins.build().set(ImagePlugin::default_nearest()))
        .add_plugins(TiledPlugin::default())
        .add_systems(Startup, setup)
        .add_systems(FixedUpdate, (player_movement, update_race_progress).chain())
        .add_systems(Update, update_scoreboard)
        .run();
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((Camera2d, Transform::from_xyz(0., 0., 0.)));
    let map = TiledMap(asset_server.load("world/untitled.tmx"));
    commands.spawn((map, TilemapAnchor::Center, Transform::from_xyz(0., 0., 0.)));

    commands
        .spawn((Node {
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },))
        .with_children(|parent| {
            parent
                .spawn((
                    Button,
                    Node {
                        width: px(150),
                        height: px(65),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0., 0., 0.)),
                    children![(Text::new("Start"), TextColor::WHITE)],
                ))
                .observe(
                    |activate: On<Activate>,
                     mut commands: Commands,
                     asset_server: Res<AssetServer>| {
                        startup(commands.reborrow(), asset_server);
                        commands.entity(activate.entity).despawn();
                    },
                );
        });

    commands.spawn((
        ScoreboardText,
        Text::new("Player 1: 0      Player 2: 0"),
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            top: px(12.),
            left: px(12.),
            ..default()
        },
    ));
}

fn startup(mut commands: Commands, asset_server: Res<AssetServer>) {
    let car_sprite1 = Sprite::from_image(asset_server.load("car1.png"));
    let car_sprite2 = Sprite::from_image(asset_server.load("car2.png"));
    let car_size = Vec3::new(1., 1., 1.);
    let car_rotation: f32 = 1.570796;

    // let map = TiledMap(asset_server.load("world/untitled.tmx"));

    commands.spawn((
        car_sprite2,
        PlayerId::Two,
        Score::default(),
        RaceProgress::default(),
        Transform::from_xyz(-15., 253., 1.)
            .with_scale(car_size)
            .with_rotation(Quat::from_rotation_z(car_rotation)),
        Player {
            max_speed: MAX_SPEED,
            rotation_speed: ROTATION_SPEED,
        },
        Velocity(Vec3::ZERO),
    ));
    commands.spawn((
        car_sprite1,
        PlayerId::One,
        Score::default(),
        RaceProgress::default(),
        Transform::from_xyz(50., 190., 1.)
            .with_scale(car_size)
            .with_rotation(Quat::from_rotation_z(car_rotation)),
        Player {
            max_speed: MAX_SPEED,
            rotation_speed: ROTATION_SPEED,
        },
        Velocity(Vec3::ZERO),
    ));
}
