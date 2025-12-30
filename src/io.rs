use crate::cubes::StressPoints;
use bevy::prelude::*;
use std::cmp::Ordering;

#[cfg(target_arch = "wasm32")]
mod wasm_io {
    use super::*;
    use std::cell::RefCell;
    use wasm_bindgen::prelude::*;

    // Thread-local buffer to store stress points submitted from the WASM host.
    // Conceptually similar to a per-thread global in C.
    // On current wasm32 targets this behaves like a single global,
    // though not applicable in this case it is written this way for safety with multi-threaded WASM.
    thread_local! {
        static WORLD_BUFFER: RefCell<StressPoints> =
            RefCell::new(StressPoints {
                points: Vec::new(),
                min_stress: 0.0,
                max_stress: 0.0,
            });
    }

    /// Ingest stress points from wasm host environment and store them in a thread-local buffer.
    #[wasm_bindgen]
    pub fn submit_nn_points(data: Vec<f32>) {
        let mut points = Vec::with_capacity(data.len() / 4);
        for c in data.chunks_exact(4) {
            points.push(Vec4::from_slice(c));
        }

        let (min_s, max_s) = compute_min_max_stress(&points);
        normalize_stress_values(&mut points, min_s, max_s);
        sort_vec4s(&mut points);

        WORLD_BUFFER.with(|buf| {
            *buf.borrow_mut() = StressPoints {
                points,
                min_stress: min_s,
                max_stress: max_s,
            };
        });
    }

    /// System to ingest stress points from the thread-local buffer into Bevy resource.
    pub fn ingest_wasm_points(mut res: ResMut<StressPoints>) {
        WORLD_BUFFER.with(|buf| {
            let mut b = buf.borrow_mut();
            if !b.points.is_empty() {
                *res = std::mem::take(&mut *b);
            }
        });
    }

    pub fn load_stress_points() -> StressPoints {
        // dummy function for wasm implementation
        StressPoints::default()
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod native_io {
    pub fn load_stress_points() -> StressPoints {
        let input = load_debug_points();
        assert!(input.len() % 4 == 0, "invalid nn_dump.bin length");

        let mut points = Vec::with_capacity(input.len() / 4);
        for chunk in input.chunks_exact(4) {
            points.push(Vec4::from_slice(chunk));
        }

        sort_vec4s(&mut points);

        let (min_stress, max_stress) = compute_min_max_stress(&points);
        normalize_stress_values(&mut points, min_stress, max_stress);

        StressPoints {
            points,
            min_stress,
            max_stress,
        }
    }

    fn load_debug_points() -> Vec<f32> {
        let bytes = std::fs::read("assets/nn_dump.bin").expect("nn_dump.bin not found");
        debug!("dump {:?}=", bytes);
        bytes
            .chunks_exact(4)
            .map(|b| f32::from_le_bytes(b.try_into().unwrap()))
            .collect()
    }
}

// ===== re-export to abstract the different implementations =====
#[cfg(target_arch = "wasm32")]
pub use wasm_io::{ingest_wasm_points, load_stress_points};

#[cfg(not(target_arch = "wasm32"))]
pub use native_io::{ingest_wasm_points, load_stress_points};
// (submit_nn_points intentionally absent on native)

fn sort_vec4s(input: &mut Vec<Vec4>) {
    input.sort_by(|a, b| {
        a.x.partial_cmp(&b.x)
            .unwrap_or(Ordering::Equal)
            .then_with(|| a.y.partial_cmp(&b.y).unwrap_or(Ordering::Equal))
            .then_with(|| a.z.partial_cmp(&b.z).unwrap_or(Ordering::Equal))
            .then_with(|| a.w.partial_cmp(&b.w).unwrap_or(Ordering::Equal))
    });
}
fn normalize_stress_values(v: &mut [Vec4], min_w: f32, max_w: f32) {
    let range = (max_w - min_w).max(1e-9);
    for p in v {
        p.w = (p.w - min_w) / range;
    }
}
fn compute_min_max_stress(v: &[Vec4]) -> (f32, f32) {
    if v.is_empty() {
        return (0.0, 0.0);
    }

    let (mut min_w, mut max_w) = (v[0].w, v[0].w);
    for p in v {
        min_w = min_w.min(p.w);
        max_w = max_w.max(p.w);
    }

    (min_w, max_w)
}
