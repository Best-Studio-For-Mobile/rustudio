use std::collections::HashSet;

use glam::{Mat3, Vec3};
use rbx_dom_weak::types::{
    Color3 as RbxColor3, ColorSequence as RbxColorSequence,
    ColorSequenceKeypoint as RbxColorKeypoint, Enum as RbxEnum, NumberRange as RbxNumberRange,
    NumberSequence as RbxNumberSequence, NumberSequenceKeypoint as RbxNumberKeypoint, Ref, Variant,
    Vector2 as RbxVector2, Vector3 as RbxVector3,
};

use crate::android_bridge::{self, HapticKind};
use crate::app::Editor;
use crate::mobile_ui::ActionToastTone;

use super::{VfxClass, VfxSpec, VfxStudioAction};

impl Editor {
    /// Resolves the best parent for a newly inserted VFX instance:
    /// prefers the currently selected BasePart/Attachment, or creates a fresh `Part`
    /// in Workspace so Particles/Beams/Trails/Lights are immediately visible in 3D.
    fn resolve_vfx_host_parent(&mut self) -> Ref {
        if let Some(&sel) = self.game.doc.selection.first() {
            if let Some(cls) = self.game.doc.class_of(sel) {
                let s = cls.as_str();
                if matches!(
                    s,
                    "Part"
                        | "WedgePart"
                        | "CornerWedgePart"
                        | "MeshPart"
                        | "UnionOperation"
                        | "SpawnLocation"
                        | "Seat"
                        | "VehicleSeat"
                        | "TrussPart"
                        | "Attachment"
                ) {
                    return sel;
                }
            }
        }
        let ws = self
            .game
            .doc
            .workspace()
            .unwrap_or_else(|| self.game.doc.dom.root_ref());
        self.insert_child_and_find("Part", ws).unwrap_or(ws)
    }

    fn insert_child_and_find(&mut self, class: &str, parent: Ref) -> Option<Ref> {
        let before: HashSet<Ref> = self
            .game
            .doc
            .dom
            .get_by_ref(parent)
            .map(|i| i.children().iter().copied().collect())
            .unwrap_or_default();
        self.insert_class(class, parent);
        self.game.doc.dom.get_by_ref(parent).and_then(|i| {
            i.children()
                .iter()
                .rev()
                .copied()
                .find(|c| !before.contains(c))
        })
    }

    fn spawn_vfx_layer(&mut self, spec: &VfxSpec, parent: Ref) -> Option<Ref> {
        let created = self.insert_child_and_find(spec.class.class_name(), parent)?;

        // Auto-create Attachment0 & Attachment1 for Beam and Trail so they render immediately.
        if matches!(spec.class, VfxClass::Beam | VfxClass::Trail)
            && self.mobile_ui.vfx_studio.auto_attach_endpoints
        {
            if let (Some(a0), Some(a1)) = (
                self.insert_child_and_find("Attachment", parent),
                self.insert_child_and_find("Attachment", parent),
            ) {
                let cf0 = rustudio_core::math::Xform {
                    pos: Vec3::new(0.0, 0.0, -2.0),
                    rot: Mat3::IDENTITY,
                }
                .to_cframe();
                let cf1 = rustudio_core::math::Xform {
                    pos: Vec3::new(0.0, 0.0, 2.0),
                    rot: Mat3::IDENTITY,
                }
                .to_cframe();
                self.game
                    .doc
                    .set_prop_live(a0, rbx_dom_weak::ustr("CFrame"), Variant::CFrame(cf0));
                self.game
                    .doc
                    .set_prop_live(a1, rbx_dom_weak::ustr("CFrame"), Variant::CFrame(cf1));
                self.game
                    .doc
                    .set_prop_live(created, rbx_dom_weak::ustr("Attachment0"), Variant::Ref(a0));
                self.game
                    .doc
                    .set_prop_live(created, rbx_dom_weak::ustr("Attachment1"), Variant::Ref(a1));
            }
        }

        self.apply_vfx_spec_to_doc(created, spec);
        Some(created)
    }

    /// Writes every editable property of `VfxSpec` onto the target DataModel instance.
    pub fn apply_vfx_spec_to_doc(&mut self, target: Ref, spec: &VfxSpec) {
        let mut edits: Vec<(Ref, rbx_dom_weak::Ustr, Variant)> = Vec::new();
        let mut push = |name: &str, val: Variant| {
            edits.push((target, rbx_dom_weak::ustr(name), val));
        };

        push("Enabled", Variant::Bool(spec.enabled));

        let color_seq = RbxColorSequence {
            keypoints: spec
                .color
                .iter()
                .map(|k| {
                    RbxColorKeypoint::new(
                        k.time,
                        RbxColor3::new(k.color.r, k.color.g, k.color.b),
                    )
                })
                .collect(),
        };
        let to_num_seq = |pts: &[super::NumberKeypoint]| RbxNumberSequence {
            keypoints: pts
                .iter()
                .map(|k| RbxNumberKeypoint::new(k.time, k.value, k.envelope))
                .collect(),
        };
        let primary_c3 = spec
            .color
            .first()
            .map(|k| RbxColor3::new(k.color.r, k.color.g, k.color.b))
            .unwrap_or_else(|| RbxColor3::new(1.0, 1.0, 1.0));

        match spec.class {
            VfxClass::ParticleEmitter => {
                push("Color", Variant::ColorSequence(color_seq));
                push("Size", Variant::NumberSequence(to_num_seq(&spec.size)));
                push(
                    "Transparency",
                    Variant::NumberSequence(to_num_seq(&spec.transparency)),
                );
                push("Squash", Variant::NumberSequence(to_num_seq(&spec.squash)));
                push(
                    "Lifetime",
                    Variant::NumberRange(RbxNumberRange::new(spec.lifetime.min, spec.lifetime.max)),
                );
                push(
                    "Speed",
                    Variant::NumberRange(RbxNumberRange::new(spec.speed.min, spec.speed.max)),
                );
                push(
                    "Rotation",
                    Variant::NumberRange(RbxNumberRange::new(spec.rotation.min, spec.rotation.max)),
                );
                push(
                    "RotSpeed",
                    Variant::NumberRange(RbxNumberRange::new(
                        spec.rot_speed.min,
                        spec.rot_speed.max,
                    )),
                );
                push("Rate", Variant::Float32(spec.rate));
                push("Drag", Variant::Float32(spec.drag));
                push(
                    "Acceleration",
                    Variant::Vector3(RbxVector3::new(
                        spec.acceleration[0],
                        spec.acceleration[1],
                        spec.acceleration[2],
                    )),
                );
                push(
                    "SpreadAngle",
                    Variant::Vector2(RbxVector2::new(spec.spread_angle[0], spec.spread_angle[1])),
                );
                push(
                    "EmissionDirection",
                    Variant::Enum(RbxEnum::from_u32(spec.emission_direction as u32)),
                );
                push("LightEmission", Variant::Float32(spec.light_emission));
                push("LightInfluence", Variant::Float32(spec.light_influence));
                push("ZOffset", Variant::Float32(spec.z_offset));
                push("LockedToPart", Variant::Bool(spec.locked_to_part));
                push("TimeScale", Variant::Float32(spec.time_scale));
            }
            VfxClass::Beam => {
                push("Color", Variant::ColorSequence(color_seq));
                push(
                    "Transparency",
                    Variant::NumberSequence(to_num_seq(&spec.transparency)),
                );
                push("Width0", Variant::Float32(spec.width0));
                push("Width1", Variant::Float32(spec.width1));
                push("CurveSize0", Variant::Float32(spec.curve_size0));
                push("CurveSize1", Variant::Float32(spec.curve_size1));
                push("Segments", Variant::Int32(spec.segments as i32));
                push("TextureSpeed", Variant::Float32(spec.texture_speed));
                push("TextureLength", Variant::Float32(spec.texture_length));
                push("FaceCamera", Variant::Bool(spec.face_camera));
                push("LightEmission", Variant::Float32(spec.light_emission));
            }
            VfxClass::Trail => {
                push("Color", Variant::ColorSequence(color_seq));
                push(
                    "Transparency",
                    Variant::NumberSequence(to_num_seq(&spec.transparency)),
                );
                push("WidthScale", Variant::NumberSequence(to_num_seq(&spec.size)));
                push("Lifetime", Variant::Float32(spec.lifetime.max));
                push("MinLength", Variant::Float32(spec.min_length));
                push("FaceCamera", Variant::Bool(spec.face_camera));
                push("LightEmission", Variant::Float32(spec.light_emission));
            }
            VfxClass::Fire => {
                push("Color", Variant::Color3(primary_c3));
                push(
                    "SecondaryColor",
                    Variant::Color3(RbxColor3::new(
                        spec.secondary_color.r,
                        spec.secondary_color.g,
                        spec.secondary_color.b,
                    )),
                );
                push("Heat", Variant::Float32(spec.heat));
                push("Size", Variant::Float32(spec.scalar_size));
                push("TimeScale", Variant::Float32(spec.time_scale));
            }
            VfxClass::Smoke => {
                push("Color", Variant::Color3(primary_c3));
                push("Opacity", Variant::Float32(spec.opacity));
                push("RiseVelocity", Variant::Float32(spec.rise_velocity));
                push("Size", Variant::Float32(spec.scalar_size));
                push("TimeScale", Variant::Float32(spec.time_scale));
            }
            VfxClass::Sparkles => {
                push("SparkleColor", Variant::Color3(primary_c3));
                push("TimeScale", Variant::Float32(spec.time_scale));
            }
            VfxClass::PointLight | VfxClass::SpotLight | VfxClass::SurfaceLight => {
                push("Color", Variant::Color3(primary_c3));
                push("Brightness", Variant::Float32(spec.brightness));
                push("Range", Variant::Float32(spec.range));
                push("Shadows", Variant::Bool(spec.shadows));
                if matches!(spec.class, VfxClass::SpotLight | VfxClass::SurfaceLight) {
                    push("Angle", Variant::Float32(spec.angle));
                    push("Face", Variant::Enum(RbxEnum::from_u32(spec.face as u32)));
                }
            }
        }

        if !edits.is_empty() {
            self.game.doc.set_props("Update VFX", edits, None);
        }
    }

    /// Dispatches all actions returned by `show_mobile_vfx_studio` into the live DataModel.
    pub fn handle_vfx_studio_actions(
        &mut self,
        ctx: &egui::Context,
        actions: Vec<VfxStudioAction>,
    ) {
        for action in actions {
            match action {
                VfxStudioAction::InsertInstance(spec) => {
                    android_bridge::haptic(HapticKind::Click);
                    let parent = self.resolve_vfx_host_parent();
                    if let Some(created) = self.spawn_vfx_layer(&spec, parent) {
                        self.mobile_ui.vfx_studio.active_ref = Some(created);
                        self.show_mobile_toast(
                            "sparkles",
                            format!("Inserted {}", spec.class),
                            ActionToastTone::Success,
                        );
                    }
                }
                VfxStudioAction::InsertPreset { preset_id, layers } => {
                    android_bridge::haptic(HapticKind::Click);
                    let parent = self.resolve_vfx_host_parent();
                    let mut first_ref = None;
                    for layer in &layers {
                        if let Some(r) = self.spawn_vfx_layer(layer, parent) {
                            if first_ref.is_none() {
                                first_ref = Some(r);
                            }
                        }
                    }
                    if let Some(r) = first_ref {
                        self.mobile_ui.vfx_studio.active_ref = Some(r);
                    }
                    self.show_mobile_toast(
                        "sparkles",
                        format!("Added preset: {preset_id} ({} layers)", layers.len()),
                        ActionToastTone::Success,
                    );
                }
                VfxStudioAction::UpdateSelected(spec) => {
                    let target = self
                        .mobile_ui
                        .vfx_studio
                        .active_ref
                        .filter(|&r| self.game.doc.exists(r))
                        .or_else(|| self.game.doc.selection.first().copied());
                    if let Some(r) = target {
                        self.apply_vfx_spec_to_doc(r, &spec);
                    }
                }
                VfxStudioAction::EmitBurst { count } => {
                    android_bridge::haptic(HapticKind::Click);
                    let target = self
                        .mobile_ui
                        .vfx_studio
                        .active_ref
                        .filter(|&r| self.game.doc.exists(r))
                        .or_else(|| self.game.doc.selection.first().copied());
                    if let Some(r) = target {
                        self.game.doc.set_prop_live(
                            r,
                            rbx_dom_weak::ustr("Enabled"),
                            Variant::Bool(true),
                        );
                        if self.mobile_ui.vfx_studio.selected.rate <= 0.1 {
                            self.game.doc.set_prop_live(
                                r,
                                rbx_dom_weak::ustr("Rate"),
                                Variant::Float32((count as f32).clamp(1.0, 200.0)),
                            );
                        }
                    }
                    self.show_mobile_toast(
                        "sparkles",
                        format!("Emit({count})"),
                        ActionToastTone::Neutral,
                    );
                }
                VfxStudioAction::ClearParticles => {
                    android_bridge::haptic(HapticKind::Tick);
                    let target = self
                        .mobile_ui
                        .vfx_studio
                        .active_ref
                        .filter(|&r| self.game.doc.exists(r))
                        .or_else(|| self.game.doc.selection.first().copied());
                    if let Some(r) = target {
                        self.game.doc.set_prop_live(
                            r,
                            rbx_dom_weak::ustr("Enabled"),
                            Variant::Bool(false),
                        );
                    }
                    self.mobile_ui.vfx_studio.selected.enabled = false;
                    self.show_mobile_toast("sparkles", "Cleared VFX", ActionToastTone::Neutral);
                }
                VfxStudioAction::SetPreviewPlaying(playing) => {
                    android_bridge::haptic(HapticKind::Tick);
                    let target = self
                        .mobile_ui
                        .vfx_studio
                        .active_ref
                        .filter(|&r| self.game.doc.exists(r))
                        .or_else(|| self.game.doc.selection.first().copied());
                    if let Some(r) = target {
                        let ts = if playing {
                            self.mobile_ui.vfx_studio.selected.time_scale.max(0.01)
                        } else {
                            0.0
                        };
                        self.game.doc.set_prop_live(
                            r,
                            rbx_dom_weak::ustr("TimeScale"),
                            Variant::Float32(ts),
                        );
                    }
                }
                VfxStudioAction::ExportRbxmx { filename, xml } => {
                    android_bridge::haptic(HapticKind::Double);
                    ctx.copy_text(xml.clone());
                    android_bridge::clipboard_set(&xml);
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        let out = rustudio_core::paths::config()
                            .join("rustudio")
                            .join("vfx")
                            .join(&filename);
                        if let Some(parent) = out.parent() {
                            let _ = std::fs::create_dir_all(parent);
                        }
                        let _ = std::fs::write(&out, &xml);
                    }
                    self.show_mobile_toast(
                        "file-export",
                        format!("Exported {filename}"),
                        ActionToastTone::Success,
                    );
                }
            }
        }
        ctx.request_repaint();
    }
}
