mod camera;
mod cubes;
mod io;

use bevy::prelude::*;
use camera::CameraPlugin;
use cubes::StressPoints;
use io::{ingest_wasm_points, load_stress_points};
fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins)
        .add_plugins(CameraPlugin)
        .insert_resource(load_stress_points())
        .add_systems(Startup, setup)
        .add_systems(Update, spawn_on_stress_update);;

    #[cfg(target_arch = "wasm32")]
    app.add_systems(Update, ingest_wasm_points);
        

    app.run();
}
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut stress_points: Res<StressPoints>,
) {
    commands.spawn((
        Name::new("Light"),
        PointLight::default(),
        Transform::from_xyz(3.0, 8.0, 5.0),
    ));

    
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.1, 0.1, 0.1))),
        MeshMaterial3d(materials.add(Color::srgb_u8(124, 144, 255))),
        Transform::from_xyz(0.0, 0.5, 0.0),
    )); 
    #[cfg(not(target_arch = "wasm32"))]
    stress_points.spawn_cubes(&mut commands, &mut meshes, &mut materials);
}


fn spawn_on_stress_update(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    stress: Res<StressPoints>,
) {
    if !stress.is_changed() {
        return;
    }

    info!("Spawning {} cubes", stress.points.len());
    stress.spawn_cubes(&mut commands, &mut meshes, &mut materials);
}
