use bevy::{prelude::*, window::EnabledButtons};

mod board;
mod piece;

pub const BACKGROUND: Color = from_hex(0x1e1e2e); // base

#[derive(Clone, Copy, Component)]
struct BoardPosition {
    x: u8,
    y: u8,
}

impl BoardPosition {
    fn is_light(&self) -> bool {
        (self.x + self.y) % 2 == 0
    }
}

/// Create a [Color] from a hex value.
const fn from_hex(value: u32) -> Color {
    let r = ((value >> 16) & 0xFF) as u8;
    let g = ((value >> 8) & 0xFF) as u8;
    let b = (value & 0xFF) as u8;
    Color::srgb_u8(r, g, b)
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "chevy".into(),
                resolution: (600.0, 600.0).into(),
                resizable: false,
                enabled_buttons: EnabledButtons {
                    minimize: false,
                    maximize: false,
                    ..default()
                },
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(BACKGROUND))
        .add_systems(Startup, (board::setup, piece::setup))
        .run();
}
