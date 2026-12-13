use super::{
    ColorKeypoint, NormalId, NumberKeypoint, RangeF32, RgbColor, VfxClass, VfxSpec,
};

#[derive(Clone, Debug)]
pub struct VfxPreset {
    pub id: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub tag: &'static str,
    pub accent: RgbColor,
    pub layers: Vec<VfxSpec>,
}

pub fn builtin_presets() -> Vec<VfxPreset> {
    vec![
        preset_inferno_fire(),
        preset_divine_aura(),
        preset_katana_slash(),
        preset_shockwave_explosion(),
        preset_electric_hit_spark(),
        preset_plasma_beam(),
        preset_blade_trail(),
        preset_campfire_smoke(),
        preset_magic_sparkles(),
        preset_neon_spotlight(),
    ]
}

fn preset_inferno_fire() -> VfxPreset {
    let mut flames = VfxSpec::default_for(VfxClass::ParticleEmitter);
    flames.name = "InfernoFlames".into();
    flames.rate = 55.0;
    flames.lifetime = RangeF32::new(0.45, 0.9);
    flames.speed = RangeF32::new(4.0, 7.5);
    flames.drag = 1.2;
    flames.spread_angle = [18.0, 18.0];
    flames.light_emission = 1.0;
    flames.color = vec![
        ColorKeypoint { time: 0.0, color: RgbColor::new(1.0, 0.95, 0.55) },
        ColorKeypoint { time: 0.4, color: RgbColor::new(1.0, 0.42, 0.05) },
        ColorKeypoint { time: 1.0, color: RgbColor::new(0.35, 0.05, 0.02) },
    ];
    flames.size = vec![
        NumberKeypoint { time: 0.0, value: 0.8, envelope: 0.2 },
        NumberKeypoint { time: 0.5, value: 1.8, envelope: 0.3 },
        NumberKeypoint { time: 1.0, value: 0.0, envelope: 0.0 },
    ];

    let mut glow = VfxSpec::default_for(VfxClass::PointLight);
    glow.name = "FireGlow".into();
    glow.color = vec![ColorKeypoint { time: 0.0, color: RgbColor::new(1.0, 0.52, 0.12) }];
    glow.brightness = 3.2;
    glow.range = 18.0;

    VfxPreset {
        id: "inferno_fire",
        title: "Inferno Fire",
        subtitle: "Layered flames + warm PointLight",
        tag: "Combat",
        accent: RgbColor::new(1.0, 0.45, 0.08),
        layers: vec![flames, glow],
    }
}

fn preset_divine_aura() -> VfxPreset {
    let mut rings = VfxSpec::default_for(VfxClass::ParticleEmitter);
    rings.name = "DivineAura".into();
    rings.rate = 30.0;
    rings.lifetime = RangeF32::new(1.0, 1.8);
    rings.speed = RangeF32::new(1.5, 3.2);
    rings.spread_angle = [360.0, 360.0];
    rings.locked_to_part = true;
    rings.light_emission = 1.0;
    rings.color = vec![
        ColorKeypoint { time: 0.0, color: RgbColor::new(1.0, 0.92, 0.45) },
        ColorKeypoint { time: 0.6, color: RgbColor::new(0.55, 0.88, 1.0) },
        ColorKeypoint { time: 1.0, color: RgbColor::new(1.0, 1.0, 1.0) },
    ];
    rings.size = vec![
        NumberKeypoint { time: 0.0, value: 0.4, envelope: 0.1 },
        NumberKeypoint { time: 0.5, value: 1.5, envelope: 0.25 },
        NumberKeypoint { time: 1.0, value: 0.0, envelope: 0.0 },
    ];

    let mut sparkles = VfxSpec::default_for(VfxClass::Sparkles);
    sparkles.name = "AuraSparkles".into();
    sparkles.color = vec![ColorKeypoint { time: 0.0, color: RgbColor::new(1.0, 0.9, 0.4) }];

    VfxPreset {
        id: "divine_aura",
        title: "Divine Aura",
        subtitle: "Locked-to-part golden/cyan aura + Sparkles",
        tag: "Character",
        accent: RgbColor::new(1.0, 0.85, 0.25),
        layers: vec![rings, sparkles],
    }
}

fn preset_katana_slash() -> VfxPreset {
    let mut slash = VfxSpec::default_for(VfxClass::ParticleEmitter);
    slash.name = "KatanaSlash".into();
    slash.enabled = false;
    slash.rate = 0.0;
    slash.lifetime = RangeF32::new(0.18, 0.28);
    slash.speed = RangeF32::new(0.5, 1.5);
    slash.rot_speed = RangeF32::new(360.0, 520.0);
    slash.light_emission = 1.0;
    slash.squash = vec![
        NumberKeypoint { time: 0.0, value: -0.6, envelope: 0.0 },
        NumberKeypoint { time: 1.0, value: 0.4, envelope: 0.0 },
    ];
    slash.color = vec![
        ColorKeypoint { time: 0.0, color: RgbColor::new(0.45, 0.95, 1.0) },
        ColorKeypoint { time: 1.0, color: RgbColor::new(0.1, 0.35, 1.0) },
    ];
    slash.size = vec![
        NumberKeypoint { time: 0.0, value: 3.5, envelope: 0.0 },
        NumberKeypoint { time: 1.0, value: 5.5, envelope: 0.0 },
    ];

    VfxPreset {
        id: "katana_slash",
        title: "Katana Slash",
        subtitle: "Burst-ready anime crescent slash (tap Emit)",
        tag: "Burst",
        accent: RgbColor::new(0.25, 0.85, 1.0),
        layers: vec![slash],
    }
}

fn preset_shockwave_explosion() -> VfxPreset {
    let mut flash = VfxSpec::default_for(VfxClass::ParticleEmitter);
    flash.name = "ExplosionCore".into();
    flash.enabled = false;
    flash.rate = 0.0;
    flash.lifetime = RangeF32::new(0.35, 0.7);
    flash.speed = RangeF32::new(18.0, 32.0);
    flash.drag = 4.5;
    flash.spread_angle = [360.0, 360.0];
    flash.light_emission = 1.0;
    flash.color = vec![
        ColorKeypoint { time: 0.0, color: RgbColor::new(1.0, 0.96, 0.7) },
        ColorKeypoint { time: 0.35, color: RgbColor::new(1.0, 0.35, 0.05) },
        ColorKeypoint { time: 1.0, color: RgbColor::new(0.18, 0.18, 0.18) },
    ];
    flash.size = vec![
        NumberKeypoint { time: 0.0, value: 1.5, envelope: 0.4 },
        NumberKeypoint { time: 0.4, value: 4.0, envelope: 0.6 },
        NumberKeypoint { time: 1.0, value: 0.5, envelope: 0.0 },
    ];

    let mut smoke = VfxSpec::default_for(VfxClass::Smoke);
    smoke.name = "BlastSmoke".into();
    smoke.color = vec![ColorKeypoint { time: 0.0, color: RgbColor::new(0.22, 0.22, 0.24) }];
    smoke.opacity = 0.65;
    smoke.rise_velocity = 4.0;
    smoke.scalar_size = 8.0;

    let mut light = VfxSpec::default_for(VfxClass::PointLight);
    light.name = "BlastFlash".into();
    light.color = vec![ColorKeypoint { time: 0.0, color: RgbColor::new(1.0, 0.65, 0.2) }];
    light.brightness = 5.0;
    light.range = 28.0;

    VfxPreset {
        id: "shockwave_explosion",
        title: "Shockwave Explosion",
        subtitle: "Burst core + dark Smoke + flash PointLight",
        tag: "Burst",
        accent: RgbColor::new(1.0, 0.32, 0.12),
        layers: vec![flash, smoke, light],
    }
}

fn preset_electric_hit_spark() -> VfxPreset {
    let mut sparks = VfxSpec::default_for(VfxClass::ParticleEmitter);
    sparks.name = "ElectricSparks".into();
    sparks.enabled = false;
    sparks.rate = 0.0;
    sparks.lifetime = RangeF32::new(0.2, 0.45);
    sparks.speed = RangeF32::new(14.0, 26.0);
    sparks.drag = 3.0;
    sparks.acceleration = [0.0, -28.0, 0.0];
    sparks.spread_angle = [180.0, 180.0];
    sparks.light_emission = 1.0;
    sparks.color = vec![
        ColorKeypoint { time: 0.0, color: RgbColor::new(0.75, 0.98, 1.0) },
        ColorKeypoint { time: 1.0, color: RgbColor::new(0.15, 0.55, 1.0) },
    ];
    sparks.size = vec![
        NumberKeypoint { time: 0.0, value: 0.45, envelope: 0.1 },
        NumberKeypoint { time: 1.0, value: 0.0, envelope: 0.0 },
    ];

    VfxPreset {
        id: "electric_hit_spark",
        title: "Electric Hit Spark",
        subtitle: "High-velocity gravity sparks for impacts",
        tag: "Burst",
        accent: RgbColor::new(0.35, 0.78, 1.0),
        layers: vec![sparks],
    }
}

fn preset_plasma_beam() -> VfxPreset {
    let mut beam = VfxSpec::default_for(VfxClass::Beam);
    beam.name = "PlasmaBeam".into();
    beam.width0 = 1.2;
    beam.width1 = 2.4;
    beam.curve_size0 = 2.5;
    beam.curve_size1 = -2.5;
    beam.segments = 24;
    beam.texture_speed = 3.0;
    beam.light_emission = 1.0;
    beam.color = vec![
        ColorKeypoint { time: 0.0, color: RgbColor::new(0.85, 0.25, 1.0) },
        ColorKeypoint { time: 0.5, color: RgbColor::new(0.35, 0.85, 1.0) },
        ColorKeypoint { time: 1.0, color: RgbColor::new(1.0, 1.0, 1.0) },
    ];

    VfxPreset {
        id: "plasma_beam",
        title: "Plasma Energy Beam",
        subtitle: "Curved scrolling Beam (auto-creates Attachment0/1)",
        tag: "Ribbon",
        accent: RgbColor::new(0.75, 0.3, 1.0),
        layers: vec![beam],
    }
}

fn preset_blade_trail() -> VfxPreset {
    let mut trail = VfxSpec::default_for(VfxClass::Trail);
    trail.name = "BladeTrail".into();
    trail.lifetime = RangeF32::new(0.25, 0.35);
    trail.min_length = 0.05;
    trail.light_emission = 1.0;
    trail.color = vec![
        ColorKeypoint { time: 0.0, color: RgbColor::new(1.0, 0.2, 0.45) },
        ColorKeypoint { time: 1.0, color: RgbColor::new(1.0, 0.75, 0.2) },
    ];
    trail.size = vec![
        NumberKeypoint { time: 0.0, value: 1.0, envelope: 0.0 },
        NumberKeypoint { time: 1.0, value: 0.0, envelope: 0.0 },
    ];

    VfxPreset {
        id: "blade_trail",
        title: "Sword Swing Trail",
        subtitle: "Tapered crimson-gold weapon Trail",
        tag: "Ribbon",
        accent: RgbColor::new(1.0, 0.25, 0.45),
        layers: vec![trail],
    }
}

fn preset_campfire_smoke() -> VfxPreset {
    let mut smoke = VfxSpec::default_for(VfxClass::Smoke);
    smoke.name = "CampfireSmoke".into();
    smoke.color = vec![ColorKeypoint { time: 0.0, color: RgbColor::new(0.62, 0.64, 0.68) }];
    smoke.opacity = 0.42;
    smoke.rise_velocity = 3.5;
    smoke.scalar_size = 4.5;

    let mut fire = VfxSpec::default_for(VfxClass::Fire);
    fire.name = "Campfire".into();
    fire.heat = 10.0;
    fire.scalar_size = 4.0;
    fire.color = vec![ColorKeypoint { time: 0.0, color: RgbColor::new(1.0, 0.55, 0.1) }];
    fire.secondary_color = RgbColor::new(1.0, 0.9, 0.35);

    VfxPreset {
        id: "campfire_smoke",
        title: "Campfire + Smoke",
        subtitle: "Classic Roblox Fire & Smoke duo",
        tag: "World",
        accent: RgbColor::new(0.65, 0.68, 0.72),
        layers: vec![fire, smoke],
    }
}

fn preset_magic_sparkles() -> VfxPreset {
    let mut sp = VfxSpec::default_for(VfxClass::Sparkles);
    sp.name = "MagicSparkles".into();
    sp.color = vec![ColorKeypoint { time: 0.0, color: RgbColor::new(0.45, 0.95, 0.85) }];

    VfxPreset {
        id: "magic_sparkles",
        title: "Magic Sparkles",
        subtitle: "Mint-cyan pickup shimmer",
        tag: "World",
        accent: RgbColor::new(0.35, 0.95, 0.82),
        layers: vec![sp],
    }
}

fn preset_neon_spotlight() -> VfxPreset {
    let mut spot = VfxSpec::default_for(VfxClass::SpotLight);
    spot.name = "StageSpotLight".into();
    spot.color = vec![ColorKeypoint { time: 0.0, color: RgbColor::new(0.35, 0.65, 1.0) }];
    spot.brightness = 4.0;
    spot.range = 32.0;
    spot.angle = 65.0;
    spot.face = NormalId::Bottom;
    spot.shadows = true;

    VfxPreset {
        id: "neon_spotlight",
        title: "Stage SpotLight",
        subtitle: "Shadow-casting downward spotlight cone",
        tag: "Light",
        accent: RgbColor::new(0.35, 0.65, 1.0),
        layers: vec![spot],
    }
}
