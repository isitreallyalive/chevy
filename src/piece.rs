use crate::{
    board::{Tile, BOARD_SIZE}, from_hex, BoardPosition
};
use bevy::prelude::*;

enum PieceColour {
    White,
    Black,
}

enum PieceType {
    Pawn,
    Rook,
    Knight,
    Bishop,
    Queen,
    King,
}

#[derive(Component)]
struct Piece {
    colour: PieceColour,
    piece_type: PieceType,
}

impl Piece {
    const WHITE: Color = from_hex(0xcdd6f4); // text
    const BLACK: Color = from_hex(0x313244); // surface0
}

fn spawn_piece(
    commands: &mut Commands,
    position: BoardPosition,
    colour: PieceColour,
    piece_type: PieceType,
) {
    let mut transform = Tile::transform(position);
    transform.translation.z = 1.0; // above tiles

    commands.spawn((Piece { colour, piece_type }, transform, position));
}

pub(super) fn setup(mut commands: Commands) {
    for x in 0..BOARD_SIZE {
        // pawns
        spawn_piece(
            &mut commands,
            BoardPosition { x, y: 1 },
            PieceColour::White,
            PieceType::Pawn,
        );
        spawn_piece(
            &mut commands,
            BoardPosition { x, y: 6 },
            PieceColour::Black,
            PieceType::Pawn,
        );
    }
}
