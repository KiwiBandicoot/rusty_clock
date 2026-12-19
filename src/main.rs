use bevy::prelude::*;
use bevy::sprite::Anchor;
use chrono::{Local, Timelike};
use std::f32::consts::PI;

#[derive(Component)]
struct DigitalClockText;

#[derive(Component)]
enum ClockHand {
    Hour,
    Minute,
    Second,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Rusty Clock".into(),
                resolution: (520.0, 460.0).into(),
                ..default()
            }),
            ..default()
        }))
        // Making my background colour rusty crab orange :)
        .insert_resource(ClearColor(Color::srgb_u8(183, 65, 14)))
        .add_systems(Startup, setup)
        .add_systems(Update, update_clock)
        .run();
}

//spawn My Clock face and hands, and the digital readout
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    // 2D camera spaning in because we are using 2D sprites for the clock hands and UI text
    commands.spawn(Camera2d);

    // Title and Digital readout Because I know youth can't read analog
    commands
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(20.0),
            padding: UiRect::top(Val::Px(24.0)),
            ..default()
        })
        .with_children(|parent| {
            parent.spawn((
                Text::new("Rusty Clock"),
                TextFont {
                    font_size: 26.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));

            parent.spawn((
                DigitalClockText,
                Text::new("00:00:00"),
                TextFont {
                    font_size: 42.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });

    // Artistic license to shift this down because it works
    let clock_center = Vec3::new(0.0, -55.0, 0.0);

    // shading for my clock (Reference lower circle) to create 3d effect.
    commands.spawn((
        Mesh2d(meshes.add(Annulus::new(112.0, 129.0))),
        MeshMaterial2d(materials.add(Color::srgba(0.0, 0.0, 0.0, 0.18))),
        Transform::from_translation(clock_center + Vec3::new(2.0, -3.0, -1.0)),
    ));

    // Thick white outer ring (Annulus = ring shape)
    commands.spawn((
        Mesh2d(meshes.add(Annulus::new(112.0, 128.0))),
        MeshMaterial2d(materials.add(Color::WHITE)),
        Transform::from_translation(clock_center),
    ));
    
    // Hour tick marks around the clock face for my sanity
    let tick_radius = 104.0;
    for i in 0..12 {
        let is_cardinal = i % 3 == 0;
        let angle = -(i as f32 / 12.0) * 2.0 * PI;

        // Place each tick along the circle (angle = 0 points straight up)
        let offset = Vec3::new(
            -angle.sin() * tick_radius,
            angle.cos() * tick_radius,
            0.5,
        );

        let size = if is_cardinal {
            Vec2::new(4.0, 12.0)
        } else {
            Vec2::new(2.0, 8.0)
        };

        commands.spawn((
            Sprite {
                color: Color::WHITE,
                custom_size: Some(size),
                ..default()
            },
            Transform::from_translation(clock_center + offset)
                .with_rotation(Quat::from_rotation_z(angle)),
        ));
    }

// Hour Hand (Thick black, shorter)
    commands.spawn((
        ClockHand::Hour,
        Sprite {
            color: Color::BLACK,
            custom_size: Some(Vec2::new(7.5, 68.0)),
            anchor: Anchor::BottomCenter,
            ..default()
        },
        Transform::from_translation(clock_center + Vec3::new(0.0, 0.0, 1.0)),
    ));

    // Minute Hand (Medium black, longer)
    commands.spawn((
        ClockHand::Minute,
        Sprite {
            color: Color::BLACK,
            custom_size: Some(Vec2::new(5.0, 96.0)),
            anchor: Anchor::BottomCenter,
            ..default()
        },
        Transform::from_translation(clock_center + Vec3::new(0.0, 0.0, 2.0)),
    ));

    // Second Hand (Thin bright red-orange, longest)
    commands.spawn((
        ClockHand::Second,
        Sprite {
            color: Color::srgb_u8(255, 50, 20),
            custom_size: Some(Vec2::new(2.0, 100.0)),
            anchor: Anchor::BottomCenter,
            ..default()
        },
        Transform::from_translation(clock_center + Vec3::new(0.0, 0.0, 3.0)),
    ));
}

//Calculate clock hands, digital readout and update the transforms of the hands and text
fn update_clock(
    mut digital_query: Query<&mut Text, With<DigitalClockText>>,
    mut hands_query: Query<(&mut Transform, &ClockHand)>,
) {
    let now = Local::now();

    for mut text in &mut digital_query {
        **text = now.format("%H:%M:%S").to_string();
    }

    let sec = now.second() as f32;
    let min = now.minute() as f32 + sec / 60.0;
    let hour = (now.hour() % 12) as f32 + min / 60.0;

    for (mut transform, hand) in &mut hands_query {
        let angle = match hand {
            ClockHand::Hour => -(hour / 12.0) * 2.0 * PI,
            ClockHand::Minute => -(min / 60.0) * 2.0 * PI,
            ClockHand::Second => -(sec / 60.0) * 2.0 * PI,
        };
        transform.rotation = Quat::from_rotation_z(angle);
    }
}