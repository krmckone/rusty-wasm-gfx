use bevy::{
    color::palettes::basic::{BLUE, RED, YELLOW},
    prelude::*,
    window::{WindowResized, WindowResolution},
};
use bevy_rapier2d::prelude::*;

const PIXELS_PER_METER: f32 = 100.;
const PADDLE_SPEED: f32 = PIXELS_PER_METER * 4.;
const BALL_SPEED: f32 = PIXELS_PER_METER * 4.;
const UP_VEC: Vec2 = Vec2::new(0., PADDLE_SPEED);
const DOWN_VEC: Vec2 = Vec2::new(0., -PADDLE_SPEED);
const ZERO_VEC: Vec2 = Vec2::new(0., 0.);
const PADDLE_BASE_SIZE: Vec2 = Vec2::new(0.20, 1.40);
const PADDLE_SCALE: f32 = 200.;

#[derive(Component)]
struct Border();

#[derive(PartialEq, Debug)]
enum Player {
    One,
    Two,
}

#[derive(Component, Debug)]
struct Paddle {
    size: Vec2,
    color: Color,
    player: Player,
}

#[derive(Component)]
struct Ball {
    radius: f32,
    color: Color,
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
        .add_plugins(RapierPhysicsPlugin::<NoUserData>::pixels_per_meter(
            PIXELS_PER_METER,
        ))
        .add_plugins(RapierDebugRenderPlugin::default())
        .add_systems(Startup, setup)
        .add_systems(FixedUpdate, handle_input)
        .add_systems(Update, resize)
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    window: Single<&Window>,
) {
    let resolution = &window.resolution;
    spawn_fixed_border(&mut commands, resolution);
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
    let ball = Ball {
        radius: 40.,
        color: Color::from(YELLOW),
    };
    commands.spawn(Camera2d);
    for paddle in paddles.into_iter() {
        commands.spawn((
            Mesh2d(meshes.add(Rectangle::from_size(paddle.size))),
            MeshMaterial2d(materials.add(paddle.color)),
            Velocity::zero(),
            Transform::from_xyz(
                new_paddle_x(&paddle.player, &window.resolution.width()),
                0.0,
                0.0,
            ),
            RigidBody::KinematicVelocityBased,
            Collider::cuboid(paddle.size.x / 2., paddle.size.y / 2.),
            paddle,
        ));
    }
    commands.spawn((
        Mesh2d(meshes.add(Circle::new(ball.radius))),
        MeshMaterial2d(materials.add(ball.color)),
        Transform::from_xyz(0., 0., 0.),
        Velocity::linear(Vec2::new(-BALL_SPEED, 0.)),
        RigidBody::Dynamic,
        Collider::ball(ball.radius),
        GravityScale(0.),
        Restitution {
            coefficient: 1.,
            combine_rule: CoefficientCombineRule::Max,
        },
        ball,
    ));
}

fn resize(
    mut commands: Commands,
    mut paddles: Query<(&mut Transform, &Paddle)>,
    mut resize_reader: MessageReader<WindowResized>,
    window: Single<&Window>,
) {
    commands.despawn_all::<With<Border>>();
    spawn_fixed_border(&mut commands, &window.resolution);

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
        velocity.linear = match paddle.player {
            Player::One => {
                if keyboard_input.pressed(KeyCode::KeyW) {
                    UP_VEC
                } else if keyboard_input.pressed(KeyCode::KeyS) {
                    DOWN_VEC
                } else {
                    ZERO_VEC
                }
            }
            Player::Two => {
                if keyboard_input.pressed(KeyCode::ArrowUp) {
                    UP_VEC
                } else if keyboard_input.pressed(KeyCode::ArrowDown) {
                    DOWN_VEC
                } else {
                    ZERO_VEC
                }
            }
        };
    }
}

fn new_paddle_x(player: &Player, screen_width: &f32) -> f32 {
    let normal_width = screen_width / 2.;
    if *player == Player::One {
        return -normal_width + 0.1 * normal_width;
    }
    normal_width - 0.1 * normal_width
}

fn spawn_fixed_border(commands: &mut Commands, resolution: &WindowResolution) {
    commands.spawn((
        RigidBody::Fixed,
        Collider::cuboid(resolution.width() / 2., 0.),
        Transform::from_xyz(0., resolution.height() / 2., 0.),
        Border {},
    ));
    commands.spawn((
        RigidBody::Fixed,
        Collider::cuboid(resolution.width() / 2., 0.),
        Transform::from_xyz(0., -resolution.height() / 2., 0.),
        Border {},
    ));
    commands.spawn((
        RigidBody::Fixed,
        Collider::cuboid(0., resolution.height() / 2.),
        Transform::from_xyz(-resolution.width() / 2., 0., 0.),
        Border {},
    ));
    commands.spawn((
        RigidBody::Fixed,
        Collider::cuboid(0., resolution.height() / 2.),
        Transform::from_xyz(resolution.width() / 2., 0., 0.),
        Border {},
    ));
}
