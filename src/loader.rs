use glam::{Mat4, Quat, Vec3, Vec4};
use gltf::animation::util::ReadOutputs;
use gltf::animation::Interpolation as GltfInterp;

use crate::animation::{Animation, AnimationTrack, Channel, Interpolation, Joint, NodeData, Skin};
use crate::mesh::Vertex;
use crate::GlbResult;

pub struct LoadedPrimitive {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub base_color: Vec4,
    pub texture_img: Option<(u32, u32, Vec<u8>)>, // width, height, rgba
    pub skin_index: Option<usize>,
}

pub struct LoadedModel {
    pub primitives: Vec<LoadedPrimitive>,
    pub animations: Vec<Animation>,
    pub skins: Vec<Skin>,
    pub nodes: Vec<NodeData>,
}

pub fn load_glb(path: &str) -> GlbResult<LoadedModel> {
    let (doc, buffers, images) = gltf::import(path)?;
    load_document(doc, buffers, images)
}

pub fn load_glb_bytes(data: &[u8]) -> GlbResult<LoadedModel> {
    let (doc, buffers, images) = gltf::import_slice(data)?;
    load_document(doc, buffers, images)
}

fn load_document(
    doc: gltf::Document,
    buffers: Vec<gltf::buffer::Data>,
    images: Vec<gltf::image::Data>,
) -> GlbResult<LoadedModel> {
    // --- ノード階層 ---
    let nodes: Vec<NodeData> = doc
        .nodes()
        .map(|n| {
            let (t, r, s) = n.transform().decomposed();
            NodeData {
                translation: Vec3::from(t),
                rotation: Quat::from_array(r),
                scale: Vec3::from(s),
                parent: None,
            }
        })
        .collect();

    // 親子関係を解決
    let mut nodes = nodes;
    for node in doc.nodes() {
        for child in node.children() {
            nodes[child.index()].parent = Some(node.index());
        }
    }

    // --- スキン ---
    let skins: Vec<Skin> = doc
        .skins()
        .map(|skin| {
            let reader = skin.reader(|buf| Some(&buffers[buf.index()]));
            let ibms: Vec<Mat4> = reader
                .read_inverse_bind_matrices()
                .map(|iter| iter.map(|m| Mat4::from_cols_array_2d(&m)).collect())
                .unwrap_or_default();

            let joints: Vec<Joint> = skin
                .joints()
                .enumerate()
                .map(|(i, joint_node)| Joint {
                    node_index: joint_node.index(),
                    inverse_bind_matrix: ibms.get(i).copied().unwrap_or(Mat4::IDENTITY),
                })
                .collect();
            Skin { joints }
        })
        .collect();

    // --- メッシュ / プリミティブ ---
    let mut primitives = Vec::new();
    for node in doc.nodes() {
        let skin_index = node.skin().map(|s| s.index());
        if let Some(mesh) = node.mesh() {
            for prim in mesh.primitives() {
                let reader = prim.reader(|buf| Some(&buffers[buf.index()]));

                let positions: Vec<[f32; 3]> = reader
                    .read_positions()
                    .map(|it| it.collect())
                    .unwrap_or_default();
                let normals: Vec<[f32; 3]> = reader
                    .read_normals()
                    .map(|it| it.collect())
                    .unwrap_or_else(|| vec![[0., 1., 0.]; positions.len()]);
                let uvs: Vec<[f32; 2]> = reader
                    .read_tex_coords(0)
                    .map(|it| it.into_f32().collect())
                    .unwrap_or_else(|| vec![[0., 0.]; positions.len()]);
                let joints: Vec<[u16; 4]> = reader
                    .read_joints(0)
                    .map(|it| it.into_u16().collect())
                    .unwrap_or_else(|| vec![[0; 4]; positions.len()]);
                let weights: Vec<[f32; 4]> = reader
                    .read_weights(0)
                    .map(|it| it.into_f32().collect())
                    .unwrap_or_else(|| vec![[1., 0., 0., 0.]; positions.len()]);

                let vertices: Vec<Vertex> = (0..positions.len())
                    .map(|i| Vertex {
                        pos: positions[i],
                        normal: normals[i],
                        uv: uvs[i],
                        joints: [
                            joints[i][0] as f32,
                            joints[i][1] as f32,
                            joints[i][2] as f32,
                            joints[i][3] as f32,
                        ],
                        weights: weights[i],
                    })
                    .collect();

                let indices: Vec<u32> = reader
                    .read_indices()
                    .map(|it| it.into_u32().collect())
                    .unwrap_or_else(|| (0..positions.len() as u32).collect());

                // マテリアル
                let mat = prim.material();
                let pbr = mat.pbr_metallic_roughness();
                let c = pbr.base_color_factor();
                let base_color = Vec4::from(c);

                let texture_img = pbr.base_color_texture().and_then(|info| {
                    let img_idx = info.texture().source().index();
                    let img = &images[img_idx];
                    let rgba = to_rgba8(img);
                    Some((img.width, img.height, rgba))
                });

                primitives.push(LoadedPrimitive {
                    vertices,
                    indices,
                    base_color,
                    texture_img,
                    skin_index,
                });
            }
        }
    }

    // --- アニメーション ---
    let animations: Vec<Animation> = doc
        .animations()
        .map(|anim| {
            let name = anim.name().unwrap_or("").to_string();
            let tracks: Vec<AnimationTrack> = anim
                .channels()
                .map(|ch| {
                    let target_node = ch.target().node().index();
                    let reader = ch.reader(|buf| Some(&buffers[buf.index()]));
                    let times: Vec<f32> = reader.read_inputs().unwrap().collect();
                    let interp = match ch.sampler().interpolation() {
                        GltfInterp::Linear => Interpolation::Linear,
                        GltfInterp::Step => Interpolation::Step,
                        GltfInterp::CubicSpline => Interpolation::CubicSpline,
                    };
                    let channel = match reader.read_outputs().unwrap() {
                        ReadOutputs::Translations(it) => {
                            Channel::Translation(times, it.map(Vec3::from).collect(), interp)
                        }
                        ReadOutputs::Rotations(it) => {
                            let quats = it.into_f32().map(|q| Quat::from_array(q)).collect();
                            Channel::Rotation(times, quats, interp)
                        }
                        ReadOutputs::Scales(it) => {
                            Channel::Scale(times, it.map(Vec3::from).collect(), interp)
                        }
                        ReadOutputs::MorphTargetWeights(_) => {
                            Channel::Translation(times, vec![], interp)
                        }
                    };
                    AnimationTrack {
                        target_node,
                        channel,
                    }
                })
                .collect();
            Animation::new(name, tracks)
        })
        .collect();

    Ok(LoadedModel {
        primitives,
        animations,
        skins,
        nodes,
    })
}

fn to_rgba8(img: &gltf::image::Data) -> Vec<u8> {
    use gltf::image::Format;
    match img.format {
        Format::R8G8B8A8 => img.pixels.clone(),
        Format::R8G8B8 => img
            .pixels
            .chunks(3)
            .flat_map(|c| [c[0], c[1], c[2], 255])
            .collect(),
        Format::R8 => img.pixels.iter().flat_map(|&v| [v, v, v, 255]).collect(),
        Format::R8G8 => img
            .pixels
            .chunks(2)
            .flat_map(|c| [c[0], c[0], c[0], c[1]])
            .collect(),
        Format::R16G16B16A16 => img
            .pixels
            .chunks(8)
            .flat_map(|c| {
                let r = (u16::from_le_bytes([c[0], c[1]]) >> 8) as u8;
                let g = (u16::from_le_bytes([c[2], c[3]]) >> 8) as u8;
                let b = (u16::from_le_bytes([c[4], c[5]]) >> 8) as u8;
                let a = (u16::from_le_bytes([c[6], c[7]]) >> 8) as u8;
                [r, g, b, a]
            })
            .collect(),
        _ => vec![255u8; (img.width * img.height * 4) as usize],
    }
}
