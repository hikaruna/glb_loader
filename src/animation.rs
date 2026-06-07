use glam::{Mat4, Quat, Vec3};

#[derive(Clone)]
pub enum Interpolation {
    Linear,
    Step,
    CubicSpline,
}

#[derive(Clone)]
pub enum Channel {
    Translation(Vec<f32>, Vec<Vec3>, Interpolation),
    Rotation(Vec<f32>, Vec<Quat>, Interpolation),
    Scale(Vec<f32>, Vec<Vec3>, Interpolation),
}

impl Channel {
    fn times(&self) -> &[f32] {
        match self {
            Channel::Translation(t, _, _) => t,
            Channel::Rotation(t, _, _) => t,
            Channel::Scale(t, _, _) => t,
        }
    }

    fn duration(&self) -> f32 {
        self.times().last().copied().unwrap_or(0.0)
    }
}

#[derive(Clone)]
pub struct AnimationTrack {
    pub target_node: usize,
    pub channel: Channel,
}

#[derive(Clone)]
pub struct Animation {
    pub name: String,
    pub tracks: Vec<AnimationTrack>,
    pub duration: f32,
}

impl Animation {
    pub fn new(name: String, tracks: Vec<AnimationTrack>) -> Self {
        let duration = tracks
            .iter()
            .map(|t| t.channel.duration())
            .fold(0.0f32, f32::max);
        Self {
            name,
            tracks,
            duration,
        }
    }
}

#[derive(Clone)]
pub struct Joint {
    pub node_index: usize,
    pub inverse_bind_matrix: Mat4,
}

#[derive(Clone)]
pub struct Skin {
    pub joints: Vec<Joint>,
}

pub struct AnimationState {
    pub playing: Option<usize>,
    pub time: f32,
    pub looping: bool,
}

impl Default for AnimationState {
    fn default() -> Self {
        Self::new()
    }
}

impl AnimationState {
    pub fn new() -> Self {
        Self {
            playing: None,
            time: 0.0,
            looping: true,
        }
    }

    pub fn play(&mut self, index: usize) {
        self.playing = Some(index);
        self.time = 0.0;
    }

    pub fn update(&mut self, dt: f32, animations: &[Animation]) {
        if let Some(idx) = self.playing {
            let anim = &animations[idx];
            self.time += dt;
            if self.looping && anim.duration > 0.0 {
                self.time %= anim.duration;
            }
        }
    }
}

pub fn compute_bone_matrices(skin: &Skin, node_transforms: &[Mat4]) -> Vec<Mat4> {
    skin.joints
        .iter()
        .map(|j| {
            let global = node_transforms
                .get(j.node_index)
                .copied()
                .unwrap_or(Mat4::IDENTITY);
            global * j.inverse_bind_matrix
        })
        .collect()
}

pub fn sample_node_transforms(
    nodes: &[NodeData],
    animation: Option<(&Animation, f32)>,
) -> Vec<Mat4> {
    let mut local: Vec<(Vec3, Quat, Vec3)> = nodes
        .iter()
        .map(|n| (n.translation, n.rotation, n.scale))
        .collect();

    if let Some((anim, t)) = animation {
        for track in &anim.tracks {
            let idx = track.target_node;
            if idx >= local.len() {
                continue;
            }
            match &track.channel {
                Channel::Translation(times, values, interp) => {
                    local[idx].0 = sample_vec3(times, values, interp, t);
                }
                Channel::Rotation(times, values, interp) => {
                    local[idx].1 = sample_quat(times, values, interp, t);
                }
                Channel::Scale(times, values, interp) => {
                    local[idx].2 = sample_vec3(times, values, interp, t);
                }
            }
        }
    }

    let mut global = vec![Mat4::IDENTITY; nodes.len()];
    for (i, node) in nodes.iter().enumerate() {
        let (t, r, s) = local[i];
        let local_mat = Mat4::from_scale_rotation_translation(s, r, t);
        let parent_mat = node.parent.map(|p| global[p]).unwrap_or(Mat4::IDENTITY);
        global[i] = parent_mat * local_mat;
    }
    global
}

fn find_segment(times: &[f32], t: f32) -> usize {
    let t = t.clamp(times[0], *times.last().unwrap());
    times
        .partition_point(|&v| v <= t)
        .saturating_sub(1)
        .min(times.len() - 2)
}

fn alpha(times: &[f32], i: usize, t: f32) -> f32 {
    let dt = times[i + 1] - times[i];
    if dt == 0.0 {
        0.0
    } else {
        (t - times[i]) / dt
    }
}

fn sample_vec3(times: &[f32], values: &[Vec3], interp: &Interpolation, t: f32) -> Vec3 {
    if times.is_empty() {
        return Vec3::ZERO;
    }
    let t = t.clamp(times[0], *times.last().unwrap());
    let i = find_segment(times, t);
    match interp {
        Interpolation::Step => values[i],
        Interpolation::Linear | Interpolation::CubicSpline => {
            values[i].lerp(values[i + 1], alpha(times, i, t))
        }
    }
}

fn sample_quat(times: &[f32], values: &[Quat], interp: &Interpolation, t: f32) -> Quat {
    if times.is_empty() {
        return Quat::IDENTITY;
    }
    let t = t.clamp(times[0], *times.last().unwrap());
    let i = find_segment(times, t);
    match interp {
        Interpolation::Step => values[i],
        Interpolation::Linear | Interpolation::CubicSpline => {
            values[i].slerp(values[i + 1], alpha(times, i, t))
        }
    }
}

#[derive(Clone)]
pub struct NodeData {
    pub translation: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
    pub parent: Option<usize>,
}
