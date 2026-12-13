pub mod editor_bridge;
pub mod mobile_panel;
pub mod presets;

use std::fmt;

use rbx_dom_weak::types::Ref;

/// All supported Roblox Studio VFX & Light instance classes in the Mobile VFX Studio.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VfxClass {
    ParticleEmitter,
    Beam,
    Trail,
    Fire,
    Smoke,
    Sparkles,
    PointLight,
    SpotLight,
    SurfaceLight,
}

impl VfxClass {
    pub const ALL: [VfxClass; 9] = [
        VfxClass::ParticleEmitter,
        VfxClass::Beam,
        VfxClass::Trail,
        VfxClass::Fire,
        VfxClass::Smoke,
        VfxClass::Sparkles,
        VfxClass::PointLight,
        VfxClass::SpotLight,
        VfxClass::SurfaceLight,
    ];

    pub fn class_name(self) -> &'static str {
        match self {
            Self::ParticleEmitter => "ParticleEmitter",
            Self::Beam => "Beam",
            Self::Trail => "Trail",
            Self::Fire => "Fire",
            Self::Smoke => "Smoke",
            Self::Sparkles => "Sparkles",
            Self::PointLight => "PointLight",
            Self::SpotLight => "SpotLight",
            Self::SurfaceLight => "SurfaceLight",
        }
    }

    pub fn category(self) -> VfxCategory {
        match self {
            Self::ParticleEmitter | Self::Fire | Self::Smoke | Self::Sparkles => {
                VfxCategory::Particles
            }
            Self::Beam | Self::Trail => VfxCategory::Ribbons,
            Self::PointLight | Self::SpotLight | Self::SurfaceLight => VfxCategory::Lights,
        }
    }

    pub fn supports_emit(self) -> bool {
        matches!(self, Self::ParticleEmitter)
    }
}

impl fmt::Display for VfxClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.class_name())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VfxCategory {
    All,
    Particles,
    Ribbons,
    Lights,
    Presets,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetSnap {
    Collapsed,
    Half,
    Full,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RgbColor {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

impl RgbColor {
    pub const fn new(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b }
    }
    pub const WHITE: Self = Self::new(1.0, 1.0, 1.0);
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorKeypoint {
    pub time: f32,
    pub color: RgbColor,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NumberKeypoint {
    pub time: f32,
    pub value: f32,
    pub envelope: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RangeF32 {
    pub min: f32,
    pub max: f32,
}

impl RangeF32 {
    pub const fn new(min: f32, max: f32) -> Self {
        Self { min, max }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NormalId {
    Right = 0,
    Top = 1,
    Back = 2,
    Left = 3,
    Bottom = 4,
    Front = 5,
}

/// Complete editable descriptor for any Roblox VFX / Light instance.
#[derive(Clone, Debug)]
pub struct VfxSpec {
    pub name: String,
    pub class: VfxClass,
    pub enabled: bool,
    pub texture: String,
    pub color: Vec<ColorKeypoint>,
    pub secondary_color: RgbColor,
    pub size: Vec<NumberKeypoint>,
    pub transparency: Vec<NumberKeypoint>,
    pub squash: Vec<NumberKeypoint>,
    pub lifetime: RangeF32,
    pub speed: RangeF32,
    pub rotation: RangeF32,
    pub rot_speed: RangeF32,
    pub rate: f32,
    pub drag: f32,
    pub acceleration: [f32; 3],
    pub spread_angle: [f32; 2],
    pub emission_direction: NormalId,
    pub light_emission: f32,
    pub light_influence: f32,
    pub z_offset: f32,
    pub locked_to_part: bool,
    pub time_scale: f32,
    // Beam & Trail properties
    pub width0: f32,
    pub width1: f32,
    pub curve_size0: f32,
    pub curve_size1: f32,
    pub segments: u32,
    pub texture_speed: f32,
    pub texture_length: f32,
    pub face_camera: bool,
    pub min_length: f32,
    // Fire & Smoke properties
    pub heat: f32,
    pub opacity: f32,
    pub rise_velocity: f32,
    pub scalar_size: f32,
    // Light properties
    pub brightness: f32,
    pub range: f32,
    pub angle: f32,
    pub shadows: bool,
    pub face: NormalId,
}

impl VfxSpec {
    pub fn default_for(class: VfxClass) -> Self {
        Self {
            name: class.class_name().to_string(),
            class,
            enabled: true,
            texture: "rbxasset://textures/particles/sparkles_main.dds".to_string(),
            color: vec![
                ColorKeypoint { time: 0.0, color: RgbColor::WHITE },
                ColorKeypoint { time: 1.0, color: RgbColor::WHITE },
            ],
            secondary_color: RgbColor::new(1.0, 0.35, 0.05),
            size: vec![
                NumberKeypoint { time: 0.0, value: 1.0, envelope: 0.0 },
                NumberKeypoint { time: 1.0, value: 0.2, envelope: 0.0 },
            ],
            transparency: vec![
                NumberKeypoint { time: 0.0, value: 0.0, envelope: 0.0 },
                NumberKeypoint { time: 1.0, value: 1.0, envelope: 0.0 },
            ],
            squash: vec![
                NumberKeypoint { time: 0.0, value: 0.0, envelope: 0.0 },
                NumberKeypoint { time: 1.0, value: 0.0, envelope: 0.0 },
            ],
            lifetime: RangeF32::new(0.8, 1.5),
            speed: RangeF32::new(4.0, 8.0),
            rotation: RangeF32::new(0.0, 360.0),
            rot_speed: RangeF32::new(-45.0, 45.0),
            rate: 25.0,
            drag: 0.5,
            acceleration: [0.0, 0.0, 0.0],
            spread_angle: [25.0, 25.0],
            emission_direction: NormalId::Top,
            light_emission: 0.6,
            light_influence: 0.4,
            z_offset: 0.0,
            locked_to_part: false,
            time_scale: 1.0,
            width0: 1.5,
            width1: 1.5,
            curve_size0: 2.0,
            curve_size1: -2.0,
            segments: 16,
            texture_speed: 1.5,
            texture_length: 1.0,
            face_camera: true,
            min_length: 0.1,
            heat: 9.0,
            opacity: 0.5,
            rise_velocity: 2.0,
            scalar_size: 5.0,
            brightness: 2.0,
            range: 16.0,
            angle: 90.0,
            shadows: true,
            face: NormalId::Front,
        }
    }

    pub fn color_seq_xml(&self) -> String {
        self.color
            .iter()
            .map(|k| format!("{} {} {} {} 0 ", k.time, k.color.r, k.color.g, k.color.b))
            .collect()
    }

    pub fn number_seq_xml(seq: &[NumberKeypoint]) -> String {
        seq.iter()
            .map(|k| format!("{} {} {} ", k.time, k.value, k.envelope))
            .collect()
    }

    /// Exports this VFX spec as a valid Roblox Studio `.rbxmx` XML model file.
    pub fn to_rbxmx(&self) -> String {
        let props = match self.class {
            VfxClass::ParticleEmitter => format!(
                r#"      <string name="Name">{name}</string>
      <bool name="Enabled">{enabled}</bool>
      <Content name="Texture"><url>{tex}</url></Content>
      <ColorSequence name="Color">{col}</ColorSequence>
      <NumberSequence name="Size">{size}</NumberSequence>
      <NumberSequence name="Transparency">{trans}</NumberSequence>
      <NumberSequence name="Squash">{squash}</NumberSequence>
      <NumberRange name="Lifetime">{l0} {l1} </NumberRange>
      <NumberRange name="Speed">{s0} {s1} </NumberRange>
      <NumberRange name="Rotation">{r0} {r1} </NumberRange>
      <NumberRange name="RotSpeed">{rs0} {rs1} </NumberRange>
      <float name="Rate">{rate}</float>
      <float name="Drag">{drag}</float>
      <Vector3 name="Acceleration"><X>{ax}</X><Y>{ay}</Y><Z>{az}</Z></Vector3>
      <Vector2 name="SpreadAngle"><X>{sx}</X><Y>{sy}</Y></Vector2>
      <token name="EmissionDirection">{dir}</token>
      <float name="LightEmission">{le}</float>
      <float name="LightInfluence">{li}</float>
      <float name="ZOffset">{z}</float>
      <bool name="LockedToPart">{locked}</bool>
      <float name="TimeScale">{ts}</float>"#,
                name = self.name,
                enabled = self.enabled,
                tex = self.texture,
                col = self.color_seq_xml(),
                size = Self::number_seq_xml(&self.size),
                trans = Self::number_seq_xml(&self.transparency),
                squash = Self::number_seq_xml(&self.squash),
                l0 = self.lifetime.min,
                l1 = self.lifetime.max,
                s0 = self.speed.min,
                s1 = self.speed.max,
                r0 = self.rotation.min,
                r1 = self.rotation.max,
                rs0 = self.rot_speed.min,
                rs1 = self.rot_speed.max,
                rate = self.rate,
                drag = self.drag,
                ax = self.acceleration[0],
                ay = self.acceleration[1],
                az = self.acceleration[2],
                sx = self.spread_angle[0],
                sy = self.spread_angle[1],
                dir = self.emission_direction as u32,
                le = self.light_emission,
                li = self.light_influence,
                z = self.z_offset,
                locked = self.locked_to_part,
                ts = self.time_scale,
            ),
            VfxClass::Beam => format!(
                r#"      <string name="Name">{name}</string>
      <bool name="Enabled">{enabled}</bool>
      <Content name="Texture"><url>{tex}</url></Content>
      <ColorSequence name="Color">{col}</ColorSequence>
      <NumberSequence name="Transparency">{trans}</NumberSequence>
      <float name="Width0">{w0}</float>
      <float name="Width1">{w1}</float>
      <float name="CurveSize0">{c0}</float>
      <float name="CurveSize1">{c1}</float>
      <int name="Segments">{seg}</int>
      <float name="TextureSpeed">{tspd}</float>
      <float name="TextureLength">{tlen}</float>
      <bool name="FaceCamera">{fc}</bool>
      <float name="LightEmission">{le}</float>"#,
                name = self.name,
                enabled = self.enabled,
                tex = self.texture,
                col = self.color_seq_xml(),
                trans = Self::number_seq_xml(&self.transparency),
                w0 = self.width0,
                w1 = self.width1,
                c0 = self.curve_size0,
                c1 = self.curve_size1,
                seg = self.segments,
                tspd = self.texture_speed,
                tlen = self.texture_length,
                fc = self.face_camera,
                le = self.light_emission,
            ),
            VfxClass::Trail => format!(
                r#"      <string name="Name">{name}</string>
      <bool name="Enabled">{enabled}</bool>
      <Content name="Texture"><url>{tex}</url></Content>
      <ColorSequence name="Color">{col}</ColorSequence>
      <NumberSequence name="Transparency">{trans}</NumberSequence>
      <NumberSequence name="WidthScale">{size}</NumberSequence>
      <float name="Lifetime">{life}</float>
      <float name="MinLength">{min_len}</float>
      <bool name="FaceCamera">{fc}</bool>
      <float name="LightEmission">{le}</float>"#,
                name = self.name,
                enabled = self.enabled,
                tex = self.texture,
                col = self.color_seq_xml(),
                trans = Self::number_seq_xml(&self.transparency),
                size = Self::number_seq_xml(&self.size),
                life = self.lifetime.max,
                min_len = self.min_length,
                fc = self.face_camera,
                le = self.light_emission,
            ),
            VfxClass::Fire => {
                let c = self.color.first().map(|k| k.color).unwrap_or(RgbColor::WHITE);
                let s = self.secondary_color;
                format!(
                    r#"      <string name="Name">{name}</string>
      <bool name="Enabled">{enabled}</bool>
      <Color3 name="Color"><R>{cr}</R><G>{cg}</G><B>{cb}</B></Color3>
      <Color3 name="SecondaryColor"><R>{sr}</R><G>{sg}</G><B>{sb}</B></Color3>
      <float name="Heat">{heat}</float>
      <float name="Size">{size}</float>
      <float name="TimeScale">{ts}</float>"#,
                    name = self.name,
                    enabled = self.enabled,
                    cr = c.r, cg = c.g, cb = c.b,
                    sr = s.r, sg = s.g, sb = s.b,
                    heat = self.heat,
                    size = self.scalar_size,
                    ts = self.time_scale,
                )
            }
            VfxClass::Smoke => {
                let c = self.color.first().map(|k| k.color).unwrap_or(RgbColor::WHITE);
                format!(
                    r#"      <string name="Name">{name}</string>
      <bool name="Enabled">{enabled}</bool>
      <Color3 name="Color"><R>{cr}</R><G>{cg}</G><B>{cb}</B></Color3>
      <float name="Opacity">{op}</float>
      <float name="RiseVelocity">{rv}</float>
      <float name="Size">{size}</float>
      <float name="TimeScale">{ts}</float>"#,
                    name = self.name,
                    enabled = self.enabled,
                    cr = c.r, cg = c.g, cb = c.b,
                    op = self.opacity,
                    rv = self.rise_velocity,
                    size = self.scalar_size,
                    ts = self.time_scale,
                )
            }
            VfxClass::Sparkles => {
                let c = self.color.first().map(|k| k.color).unwrap_or(RgbColor::WHITE);
                format!(
                    r#"      <string name="Name">{name}</string>
      <bool name="Enabled">{enabled}</bool>
      <Color3 name="SparkleColor"><R>{cr}</R><G>{cg}</G><B>{cb}</B></Color3>
      <float name="TimeScale">{ts}</float>"#,
                    name = self.name,
                    enabled = self.enabled,
                    cr = c.r, cg = c.g, cb = c.b,
                    ts = self.time_scale,
                )
            }
            VfxClass::PointLight | VfxClass::SpotLight | VfxClass::SurfaceLight => {
                let c = self.color.first().map(|k| k.color).unwrap_or(RgbColor::WHITE);
                let extra = if matches!(self.class, VfxClass::SpotLight | VfxClass::SurfaceLight) {
                    format!(
                        "\n      <float name=\"Angle\">{}</float>\n      <token name=\"Face\">{}</token>",
                        self.angle, self.face as u32
                    )
                } else {
                    String::new()
                };
                format!(
                    r#"      <string name="Name">{name}</string>
      <bool name="Enabled">{enabled}</bool>
      <Color3 name="Color"><R>{cr}</R><G>{cg}</G><B>{cb}</B></Color3>
      <float name="Brightness">{br}</float>
      <float name="Range">{range}</float>
      <bool name="Shadows">{sh}</bool>{extra}"#,
                    name = self.name,
                    enabled = self.enabled,
                    cr = c.r, cg = c.g, cb = c.b,
                    br = self.brightness,
                    range = self.range,
                    sh = self.shadows,
                    extra = extra,
                )
            }
        };

        format!(
            "<roblox version=\"4\">\n  <Item class=\"{}\">\n    <Properties>\n{}\n    </Properties>\n  </Item>\n</roblox>\n",
            self.class.class_name(),
            props
        )
    }
}

/// Actions emitted by the Mobile VFX Studio panel for `Editor` to apply to the DataModel.
#[derive(Clone, Debug)]
pub enum VfxStudioAction {
    /// Insert a new VFX instance under the currently selected BasePart/Attachment (or a new Part in Workspace).
    InsertInstance(VfxSpec),
    /// Insert a multi-layer VFX preset (e.g. Explosion = Shockwave + Smoke + PointLight).
    InsertPreset { preset_id: &'static str, layers: Vec<VfxSpec> },
    /// Apply live property edits to the currently selected VFX instance.
    UpdateSelected(VfxSpec),
    /// 1-tap burst emit (`ParticleEmitter:Emit(count)`).
    EmitBurst { count: u32 },
    /// Clear / pause active emission on the selected emitter(s).
    ClearParticles,
    /// Toggle continuous preview playback on the active emitter.
    SetPreviewPlaying(bool),
    /// Export the current VFX spec as `.rbxmx` XML.
    ExportRbxmx { filename: String, xml: String },
}

/// Persistent UI state for the Mobile VFX Studio panel.
#[derive(Clone, Debug)]
pub struct VfxStudioState {
    pub open: bool,
    pub snap: SheetSnap,
    pub active_tab: VfxCategory,
    pub search_query: String,
    pub custom_emit_count: u32,
    pub preview_playing: bool,
    pub auto_attach_endpoints: bool,
    pub active_ref: Option<Ref>,
    pub selected: VfxSpec,
    pub last_status: Option<String>,
}

impl Default for VfxStudioState {
    fn default() -> Self {
        Self {
            open: false,
            snap: SheetSnap::Half,
            active_tab: VfxCategory::Presets,
            search_query: String::new(),
            custom_emit_count: 25,
            preview_playing: true,
            auto_attach_endpoints: true,
            active_ref: None,
            selected: VfxSpec::default_for(VfxClass::ParticleEmitter),
            last_status: None,
        }
    }
}
