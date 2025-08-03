use crate::{BoardPosition, from_hex};
use bevy::prelude::*;

pub const BOARD_SIZE: u8 = 8;
const TILE_SIZE: f32 = 65.;
const CENTER_OFFSET: f32 = ((BOARD_SIZE - 1) as f32 * TILE_SIZE) / 2.;

#[derive(Component)]
pub struct Tile;

impl Tile {
    const LIGHT: Color = from_hex(0xf5e0dc); // rosewater
    const DARK: Color = from_hex(0x6c7086); // overlay0

    pub fn transform(BoardPosition { x, y }: BoardPosition) -> Transform {
        Transform::from_translation(Vec3::new(
            x as f32 * TILE_SIZE - CENTER_OFFSET,
            y as f32 * TILE_SIZE - CENTER_OFFSET,
            0.0,
        ))
    }
}

pub(super) fn setup(mut commands: Commands) {
    commands.spawn(Camera2d::default());

    for x in 0..BOARD_SIZE {
        for y in 0..BOARD_SIZE {
            let position = BoardPosition { x, y };
            let color = if position.is_light() {
                Tile::LIGHT
            } else {
                Tile::DARK
            };

            commands.spawn((
                Tile,
                Sprite {
                    color,
                    custom_size: Some(Vec2::new(TILE_SIZE, TILE_SIZE)),
                    ..default()
                },
                Tile::transform(position),
                position,
            ));
        }
    }
}
