use bevy::prelude::*;
use chevy::colours;

const BOARD_SIZE: u8 = 8;
const TILE_SIZE: f32 = 50.;

#[derive(Component)]
struct Tile;

#[derive(Component)]
struct Position {
    x: u8,
    y: u8,
}

fn setup_board(mut commands: Commands) {
    commands.spawn(Camera2d::default());

    let board_width = BOARD_SIZE as f32 * TILE_SIZE;
    let center_offset = (board_width - TILE_SIZE) / 2.;

    for x in 0..BOARD_SIZE {
        for y in 0..BOARD_SIZE {
            let light = (x + y) % 2 == 0;
            let color = if light { colours::LIGHT } else { colours::DARK };

            let transform = Transform::from_translation(Vec3::new(
                x as f32 * TILE_SIZE - center_offset,
                y as f32 * TILE_SIZE - center_offset,
                0.0,
            ));

            commands.spawn((
                Tile,
                Sprite {
                    color,
                    custom_size: Some(Vec2::new(TILE_SIZE, TILE_SIZE)),
                    ..default()
                },
                transform,
                Position { x, y },
            ));
        }
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(ClearColor(colours::BACKGROUND))
        .add_systems(Startup, setup_board)
        .run();
}
