use bevy::prelude::*;

use std::collections::HashMap;

#[derive(Debug, Resource, Default)]
pub struct StressPoints {
    pub points: Vec<Vec4>,
    pub min_stress: f32,
    pub max_stress: f32,
}

impl StressPoints {
    pub fn spawn_cubes(
        &self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) {
        if self.points.is_empty() {
            return;
        }
        // pick a sane cube size (fallback if <2 points)
        let size = if self.points.len() >= 2 {
            (self.points[0].z - self.points[1].z).abs().max(1e-3)
        } else {
            0.1
        };

        let cube = meshes.add(Cuboid::new(size, size, size));

        const BUCKETS: u32 = 16;
        let mut mat_cache: HashMap<u32, Handle<StandardMaterial>> = HashMap::new();
        let mut bundles = Vec::with_capacity(self.points.len());
        for p in &self.points {
            // keep your filter if you want
            if p.y != 0.05 {
                let s = p.w.clamp(0.0, 1.0);
                let bucket = (s * (BUCKETS as f32 - 1.0)).round() as u32;

                let mat = mat_cache
                    .entry(bucket)
                    .or_insert_with(|| {
                        let c = jet_colormap(bucket as f32 / (BUCKETS as f32 - 1.0));
                        materials.add(StandardMaterial {
                            base_color: c,
                            cull_mode: None,
                            ..Default::default()
                        })
                    })
                    .clone();

                bundles.push((
                    Name::new("Cube"),
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(mat),
                    Transform::from_xyz(p.x, p.y, p.z).with_scale(Vec3::splat(0.995)),
                ));
            }
        }

        commands.spawn_batch(bundles);
    }
}

fn jet_colormap(value: f32) -> Color {
    let v = value;
    if v < 0.25 {
        Color::srgb(0.0, 0.0, 1.0).mix(&Color::srgb(0.0, 1.0, 1.0), v / 0.25)
    } else if v < 0.5 {
        Color::srgb(0.0, 1.0, 1.0).mix(&Color::srgb(1.0, 1.0, 0.0), (v - 0.25) / 0.25)
    } else if v < 0.75 {
        Color::srgb(1.0, 1.0, 0.0).mix(&Color::srgb(1.0, 0.0, 0.0), (v - 0.5) / 0.25)
    } else {
        Color::srgb(1.0, 0.0, 0.0)
    }
}
