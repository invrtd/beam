use bevy::prelude::*;
use bevy_panorbit_camera::{PanOrbitCamera, PanOrbitCameraPlugin, TouchControls};
use std::f32::consts::{TAU};


const DEFAULT_YAW: f32 = std::f32::consts::TAU / 8.0;
const DEFAULT_PITCH: f32 = std::f32::consts::TAU / 8.0;
const DEFAULT_RADIUS: f32 = 25.0;


pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app
        .add_plugins(PanOrbitCameraPlugin)
        .add_systems(Startup, setup)
        .add_systems(Update, (reset_position,toggle_camera_controls_system));

    }
}

fn setup(
    mut commands: Commands,
) {
commands.spawn((
        // Note we're setting the initial position below with yaw, pitch, and radius, hence
        // we don't set transform on the camera.
        PanOrbitCamera {
            // Set focal point (what the camera should look at)
            focus: Vec3::new(0.0, 1.0, 0.0),
            // Set the starting position, relative to focus (overrides camera's transform).
            yaw: Some(DEFAULT_YAW),
            pitch: Some(DEFAULT_PITCH),
            radius: Some(DEFAULT_RADIUS),
            // Set limits on rotation and zoom
            yaw_upper_limit: Some(TAU / 4.0),
            yaw_lower_limit: Some(-TAU / 4.0),
            pitch_upper_limit: Some(TAU / 3.0),
            pitch_lower_limit: Some(-TAU / 3.0),
            zoom_upper_limit: Some(50.0),
            zoom_lower_limit: 1.0,
            // Adjust sensitivity of controls
            orbit_sensitivity: 1.5,
            pan_sensitivity: 0.5,
            zoom_sensitivity: 0.5,
            // Allow the camera to go upside down
            allow_upside_down: true,
            // Change the controls (these match Blender)
            button_orbit: MouseButton::Left,
            button_pan: MouseButton::Middle,
            //modifier_pan: Some(KeyCode::ShiftLeft),
            // Also enable zooming by holding right click and moving the mouse
            button_zoom: Some(MouseButton::Right),
            // Optionally configure button zoom to use left-right mouse movement
            // button_zoom_axis: ButtonZoomAxis::X,
            // Optionally reverse the button-based zoom independently to `reversed_zoom`
            // button_zoom_reverse: true,
            // Reverse the zoom direction
            reversed_zoom: true,
            // Use alternate touch controls
            touch_controls: TouchControls::TwoFingerOrbit,
            ..default()
        },
    ));
}
fn toggle_camera_controls_system(
    key_input: Res<ButtonInput<KeyCode>>,
    mut pan_orbit_query: Query<&mut PanOrbitCamera>,
) {
    if key_input.just_pressed(KeyCode::KeyT) {
        for mut pan_orbit in pan_orbit_query.iter_mut() {
            pan_orbit.enabled = !pan_orbit.enabled;
        }
    }
}

fn reset_position(
    key_input: Res<ButtonInput<KeyCode>>,
    mut pan_orbit_query: Query<&mut PanOrbitCamera>,
) {
    if key_input.just_pressed(KeyCode::KeyR) {
        for mut cam in &mut pan_orbit_query {
            
            cam.target_yaw = DEFAULT_YAW;
            cam.target_pitch = DEFAULT_PITCH;
            cam.target_radius = DEFAULT_RADIUS;
            cam.force_update = true;
        }
    }
}