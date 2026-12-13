use super::presets::builtin_presets;
use super::{
    NormalId, RgbColor, SheetSnap, VfxCategory, VfxClass, VfxSpec, VfxStudioAction,
    VfxStudioState,
};

const TOUCH_BTN_HEIGHT: f32 = 40.0;

/// Renders the floating viewport Emit pill + collapsible Mobile VFX Studio bottom sheet.
/// Returns all actions triggered this frame for `app.rs` to apply to the DataModel/Renderer.
pub fn show_mobile_vfx_studio(
    ctx: &egui::Context,
    state: &mut VfxStudioState,
) -> Vec<VfxStudioAction> {
    let mut actions = Vec::new();

    // 1. Floating 1-tap Emit & Clear bar (always reachable when a ParticleEmitter is active)
    if state.selected.class.supports_emit() {
        egui::Area::new(egui::Id::new("mobile_vfx_emit_pill"))
            .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 56.0))
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style())
                    .rounding(egui::Rounding::same(18.0))
                    .inner_margin(egui::Margin::symmetric(10.0, 6.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if ui
                                .add_sized([54.0, 34.0], egui::Button::new("Emit 1"))
                                .clicked()
                            {
                                actions.push(VfxStudioAction::EmitBurst { count: 1 });
                            }
                            if ui
                                .add_sized([62.0, 34.0], egui::Button::new("Emit 10"))
                                .clicked()
                            {
                                actions.push(VfxStudioAction::EmitBurst { count: 10 });
                            }
                            if ui
                                .add_sized([62.0, 34.0], egui::Button::new("Emit 50"))
                                .clicked()
                            {
                                actions.push(VfxStudioAction::EmitBurst { count: 50 });
                            }
                            if ui
                                .add_sized([56.0, 34.0], egui::Button::new("Clear"))
                                .clicked()
                            {
                                actions.push(VfxStudioAction::ClearParticles);
                            }
                        });
                    });
            });
    }

    if !state.open {
        return actions;
    }

    let screen_h = ctx.screen_rect().height();
    let target_h = match state.snap {
        SheetSnap::Collapsed => 60.0,
        SheetSnap::Half => (screen_h * 0.44).clamp(240.0, 460.0),
        SheetSnap::Full => (screen_h * 0.84).max(360.0),
    };

    egui::TopBottomPanel::bottom("mobile_vfx_studio_sheet")
        .exact_height(target_h)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("VFX Studio");

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add_sized([36.0, 32.0], egui::Button::new("X")).clicked() {
                        state.open = false;
                    }
                    let snap_label = match state.snap {
                        SheetSnap::Collapsed => "Expand",
                        SheetSnap::Half => "Full",
                        SheetSnap::Full => "Mini",
                    };
                    if ui.add_sized([58.0, 32.0], egui::Button::new(snap_label)).clicked() {
                        state.snap = match state.snap {
                            SheetSnap::Collapsed => SheetSnap::Half,
                            SheetSnap::Half => SheetSnap::Full,
                            SheetSnap::Full => SheetSnap::Collapsed,
                        };
                    }
                    let play_label = if state.preview_playing { "Pause" } else { "Play" };
                    if ui.add_sized([56.0, 32.0], egui::Button::new(play_label)).clicked() {
                        state.preview_playing = !state.preview_playing;
                        actions.push(VfxStudioAction::SetPreviewPlaying(state.preview_playing));
                    }
                    if ui.add_sized([74.0, 32.0], egui::Button::new(".rbxmx")).clicked() {
                        let xml = state.selected.to_rbxmx();
                        let filename = format!("{}.rbxmx", state.selected.name);
                        state.last_status = Some(format!("Exported {filename}"));
                        actions.push(VfxStudioAction::ExportRbxmx { filename, xml });
                    }
                });
            });

            if state.snap == SheetSnap::Collapsed {
                return;
            }

            ui.separator();

            ui.horizontal_wrapped(|ui| {
                for (tab, label) in [
                    (VfxCategory::Presets, "Presets"),
                    (VfxCategory::All, "Insert"),
                    (VfxCategory::Particles, "Particles"),
                    (VfxCategory::Ribbons, "Beams/Trails"),
                    (VfxCategory::Lights, "Lights"),
                ] {
                    let selected = state.active_tab == tab;
                    if ui
                        .add_sized([82.0, 34.0], egui::SelectableLabel::new(selected, label))
                        .clicked()
                    {
                        state.active_tab = tab;
                    }
                }
            });

            ui.add_space(4.0);

            egui::ScrollArea::vertical().show(ui, |ui| {
                match state.active_tab {
                    VfxCategory::Presets => render_presets_tab(ui, state, &mut actions),
                    _ => {
                        render_insert_grid(ui, state, &mut actions);
                        ui.add_space(10.0);
                        ui.separator();
                        render_inspector(ui, state, &mut actions);
                    }
                }

                if let Some(status) = &state.last_status {
                    ui.add_space(6.0);
                    ui.weak(status);
                }
            });
        });

    actions
}

fn render_presets_tab(
    ui: &mut egui::Ui,
    state: &mut VfxStudioState,
    actions: &mut Vec<VfxStudioAction>,
) {
    ui.horizontal(|ui| {
        ui.label("Search:");
        ui.text_edit_singleline(&mut state.search_query);
    });
    ui.add_space(6.0);

    let q = state.search_query.to_lowercase();
    for preset in builtin_presets() {
        if !q.is_empty()
            && !preset.title.to_lowercase().contains(&q)
            && !preset.tag.to_lowercase().contains(&q)
        {
            continue;
        }

        let accent = to_color32(preset.accent);
        egui::Frame::group(ui.style())
            .rounding(egui::Rounding::same(10.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (rect, _) =
                        ui.allocate_exact_size(egui::vec2(10.0, 42.0), egui::Sense::hover());
                    ui.painter().rect_filled(rect, 4.0, accent);

                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.strong(preset.title);
                            ui.weak(format!("[{}]", preset.tag));
                        });
                        ui.small(preset.subtitle);
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add_sized([82.0, TOUCH_BTN_HEIGHT], egui::Button::new("+ Add"))
                            .clicked()
                        {
                            if let Some(first) = preset.layers.first() {
                                state.selected = first.clone();
                            }
                            state.last_status =
                                Some(format!("Inserted preset: {}", preset.title));
                            actions.push(VfxStudioAction::InsertPreset {
                                preset_id: preset.id,
                                layers: preset.layers.clone(),
                            });
                        }
                    });
                });
            });
        ui.add_space(4.0);
    }
}

fn render_insert_grid(
    ui: &mut egui::Ui,
    state: &mut VfxStudioState,
    actions: &mut Vec<VfxStudioAction>,
) {
    ui.horizontal_wrapped(|ui| {
        for class in VfxClass::ALL {
            if state.active_tab != VfxCategory::All && class.category() != state.active_tab {
                continue;
            }
            if ui
                .add_sized([124.0, TOUCH_BTN_HEIGHT], egui::Button::new(format!("+ {}", class)))
                .clicked()
            {
                let spec = VfxSpec::default_for(class);
                state.selected = spec.clone();
                state.last_status = Some(format!("Inserted {}", class));
                actions.push(VfxStudioAction::InsertInstance(spec));
            }
        }
    });
}

fn render_inspector(
    ui: &mut egui::Ui,
    state: &mut VfxStudioState,
    actions: &mut Vec<VfxStudioAction>,
) {
    let mut changed = false;
    let spec = &mut state.selected;

    ui.horizontal(|ui| {
        ui.strong(format!("Inspector: {}", spec.class));
        changed |= ui.checkbox(&mut spec.enabled, "Enabled").changed();
    });

    ui.horizontal(|ui| {
        ui.label("Name:");
        changed |= ui.text_edit_singleline(&mut spec.name).changed();
    });

    if let Some(first) = spec.color.first_mut() {
        let mut rgb = [first.color.r, first.color.g, first.color.b];
        ui.horizontal(|ui| {
            ui.label("Color:");
            if ui.color_edit_button_rgb(&mut rgb).changed() {
                first.color = RgbColor::new(rgb[0], rgb[1], rgb[2]);
                changed = true;
            }
        });
    }

    match spec.class {
        VfxClass::ParticleEmitter => {
            changed |= ui
                .add(egui::Slider::new(&mut spec.rate, 0.0..=200.0).text("Rate"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut spec.lifetime.min, 0.05..=10.0).text("Lifetime Min"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut spec.lifetime.max, 0.05..=10.0).text("Lifetime Max"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut spec.speed.min, 0.0..=60.0).text("Speed Min"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut spec.speed.max, 0.0..=60.0).text("Speed Max"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut spec.drag, 0.0..=15.0).text("Drag"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut spec.spread_angle[0], 0.0..=360.0).text("Spread X"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut spec.spread_angle[1], 0.0..=360.0).text("Spread Y"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut spec.light_emission, 0.0..=1.0).text("LightEmission"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut spec.time_scale, 0.0..=3.0).text("TimeScale"))
                .changed();
            changed |= ui.checkbox(&mut spec.locked_to_part, "LockedToPart").changed();

            ui.horizontal(|ui| {
                ui.label("Custom Burst:");
                ui.add(egui::DragValue::new(&mut state.custom_emit_count).range(1..=500));
                if ui
                    .add_sized([88.0, 34.0], egui::Button::new("Emit Burst"))
                    .clicked()
                {
                    actions.push(VfxStudioAction::EmitBurst {
                        count: state.custom_emit_count,
                    });
                }
            });
        }
        VfxClass::Beam => {
            changed |= ui.add(egui::Slider::new(&mut spec.width0, 0.05..=20.0).text("Width0")).changed();
            changed |= ui.add(egui::Slider::new(&mut spec.width1, 0.05..=20.0).text("Width1")).changed();
            changed |= ui.add(egui::Slider::new(&mut spec.curve_size0, -20.0..=20.0).text("CurveSize0")).changed();
            changed |= ui.add(egui::Slider::new(&mut spec.curve_size1, -20.0..=20.0).text("CurveSize1")).changed();
            changed |= ui.add(egui::Slider::new(&mut spec.segments, 2..=64).text("Segments")).changed();
            changed |= ui.add(egui::Slider::new(&mut spec.texture_speed, -10.0..=10.0).text("TextureSpeed")).changed();
            changed |= ui.add(egui::Slider::new(&mut spec.light_emission, 0.0..=1.0).text("LightEmission")).changed();
            changed |= ui.checkbox(&mut spec.face_camera, "FaceCamera").changed();
        }
        VfxClass::Trail => {
            changed |= ui.add(egui::Slider::new(&mut spec.lifetime.max, 0.05..=5.0).text("Lifetime")).changed();
            changed |= ui.add(egui::Slider::new(&mut spec.min_length, 0.01..=2.0).text("MinLength")).changed();
            changed |= ui.add(egui::Slider::new(&mut spec.light_emission, 0.0..=1.0).text("LightEmission")).changed();
            changed |= ui.checkbox(&mut spec.face_camera, "FaceCamera").changed();
        }
        VfxClass::Fire => {
            changed |= ui.add(egui::Slider::new(&mut spec.heat, -25.0..=25.0).text("Heat")).changed();
            changed |= ui.add(egui::Slider::new(&mut spec.scalar_size, 1.0..=30.0).text("Size")).changed();
            changed |= ui.add(egui::Slider::new(&mut spec.time_scale, 0.0..=3.0).text("TimeScale")).changed();
        }
        VfxClass::Smoke => {
            changed |= ui.add(egui::Slider::new(&mut spec.opacity, 0.0..=1.0).text("Opacity")).changed();
            changed |= ui.add(egui::Slider::new(&mut spec.rise_velocity, -25.0..=25.0).text("RiseVelocity")).changed();
            changed |= ui.add(egui::Slider::new(&mut spec.scalar_size, 0.5..=30.0).text("Size")).changed();
        }
        VfxClass::Sparkles => {
            changed |= ui.add(egui::Slider::new(&mut spec.time_scale, 0.0..=3.0).text("TimeScale")).changed();
        }
        VfxClass::PointLight | VfxClass::SpotLight | VfxClass::SurfaceLight => {
            changed |= ui.add(egui::Slider::new(&mut spec.brightness, 0.0..=20.0).text("Brightness")).changed();
            changed |= ui.add(egui::Slider::new(&mut spec.range, 1.0..=60.0).text("Range")).changed();
            if matches!(spec.class, VfxClass::SpotLight | VfxClass::SurfaceLight) {
                changed |= ui.add(egui::Slider::new(&mut spec.angle, 1.0..=180.0).text("Angle")).changed();
                ui.horizontal(|ui| {
                    ui.label("Face:");
                    for face in [
                        NormalId::Front,
                        NormalId::Back,
                        NormalId::Top,
                        NormalId::Bottom,
                        NormalId::Left,
                        NormalId::Right,
                    ] {
                        if ui.selectable_label(spec.face == face, format!("{face:?}")).clicked() {
                            spec.face = face;
                            changed = true;
                        }
                    }
                });
            }
            changed |= ui.checkbox(&mut spec.shadows, "Shadows").changed();
        }
    }

    if changed {
        actions.push(VfxStudioAction::UpdateSelected(spec.clone()));
    }
}

fn to_color32(c: RgbColor) -> egui::Color32 {
    egui::Color32::from_rgb(
        (c.r.clamp(0.0, 1.0) * 255.0) as u8,
        (c.g.clamp(0.0, 1.0) * 255.0) as u8,
        (c.b.clamp(0.0, 1.0) * 255.0) as u8,
    )
}
