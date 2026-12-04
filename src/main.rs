use bevy::{
    color::palettes::basic::{BLUE, RED, YELLOW},
    prelude::*,
    window::WindowResized,
};

const SPEED: f32 = 25.0;
const UP_VEC: Vec2 = Vec2::new(0., SPEED);
const DOWN_VEC: Vec2 = Vec2::new(0., -SPEED);
const ZERO_VEC: Vec2 = Vec2::new(0., 0.);
const PADDLE_BASE_SIZE: Vec2 = Vec2::new(0.20, 1.40);
const PADDLE_SCALE: f32 = 200.;

#[derive(PartialEq)]
enum Player {
    One,
    Two,
}

#[derive(Component, Default)]
struct Velocity(Vec2);

#[derive(Component)]
struct Paddle {
    size: Vec2,
    color: Color,
    player: Player,
}

pub fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                fit_canvas_to_parent: true,
                canvas: Some("#bevy".into()),
                prevent_default_event_handling: false,
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup)
        .add_systems(FixedUpdate, (handle_input, move_paddles).chain())
        .add_systems(Update, resize)
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    window: Single<&Window>,
) {
    let paddles: [Paddle; 2] = [
        Paddle {
            size: PADDLE_BASE_SIZE * PADDLE_SCALE,
            color: Color::from(BLUE),
            player: Player::One,
        },
        Paddle {
            size: PADDLE_BASE_SIZE * PADDLE_SCALE,
            color: Color::from(RED),
            player: Player::Two,
        },
    ];
    commands.spawn(Camera2d);
    for paddle in paddles.into_iter() {
        commands.spawn((
            Mesh2d(meshes.add(Rectangle::from_size(paddle.size))),
            MeshMaterial2d(materials.add(paddle.color)),
            Transform::from_xyz(
                new_paddle_x(&paddle.player, &window.resolution.width()),
                0.0,
                0.0,
            ),
            Velocity::default(),
            paddle,
        ));
    }
    commands.spawn((
        Mesh2d(meshes.add(Circle::new(40.))),
        MeshMaterial2d(materials.add(Color::from(YELLOW))),
        Transform::from_xyz(0., 0., 0.),
        Velocity::default(),
    ));
}

fn resize(
    mut paddles: Query<(&mut Transform, &Paddle), With<Velocity>>,
    mut resize_reader: MessageReader<WindowResized>,
) {
    for resize in resize_reader.read() {
        for (mut transform, paddle) in paddles.iter_mut() {
            transform.translation = Vec3 {
                x: new_paddle_x(&paddle.player, &resize.width),
                y: 0.0,
                z: 0.0,
            }
        }
    }
}

fn handle_input(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut paddles: Query<(&Paddle, &mut Velocity)>,
) {
    for (paddle, mut velocity) in paddles.iter_mut() {
        match paddle.player {
            Player::One => {
                if keyboard_input.pressed(KeyCode::KeyW) {
                    velocity.0 = UP_VEC;
                } else if keyboard_input.pressed(KeyCode::KeyS) {
                    velocity.0 = DOWN_VEC;
                } else {
                    velocity.0 = ZERO_VEC;
                }
            }
            Player::Two => {
                if keyboard_input.pressed(KeyCode::ArrowUp) {
                    velocity.0 = UP_VEC;
                } else if keyboard_input.pressed(KeyCode::ArrowDown) {
                    velocity.0 = DOWN_VEC;
                } else {
                    velocity.0 = ZERO_VEC;
                }
            }
        }
    }
}

fn move_paddles(mut paddles: Query<(&Velocity, &mut Transform, &Paddle)>, window: Single<&Window>) {
    let resolution = &window.into_inner().resolution;
    for (velocity, mut transform, paddle) in paddles.iter_mut() {
        let half_paddle_length = paddle.size.y / 2.;
        let paddle_bottom = transform.translation.y - half_paddle_length;

        if paddle_bottom <= -(resolution.height() / 2.) && velocity.0 == DOWN_VEC {
            return;
        }
        let paddle_top = transform.translation.y + half_paddle_length;
        if paddle_top >= (resolution.height() / 2.) && velocity.0 == UP_VEC {
            return;
        }

        transform.translation += Vec3 {
            x: velocity.0.x,
            y: velocity.0.y,
            ..default()
        }
    }
}

fn new_paddle_x(player: &Player, screen_width: &f32) -> f32 {
    let normal_width = screen_width / 2.;
    if *player == Player::One {
        return -normal_width + 0.1 * normal_width;
    }
    normal_width - 0.1 * normal_width
}
