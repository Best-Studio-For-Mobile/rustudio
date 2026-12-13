#!/usr/bin/env python3
"""One-shot patcher to wire src/vfx_studio into src/mobile_ui.rs cleanly."""
from pathlib import Path

path = Path("src/mobile_ui.rs")
src = path.read_text(encoding="utf-8")

replacements = [
    (
        "    pub virtual_keyboard: crate::virtual_keyboard::VirtualKeyboardState,\n",
        "    pub virtual_keyboard: crate::virtual_keyboard::VirtualKeyboardState,\n"
        "    /// State for the Mobile VFX Studio panel (ParticleEmitter, Beam, Trail, Fire, Smoke, Sparkles, Lights).\n"
        "    pub vfx_studio: crate::vfx_studio::VfxStudioState,\n",
    ),
    (
        "            virtual_keyboard,\n            altitude_touch: None,\n",
        "            virtual_keyboard,\n"
        "            vfx_studio: crate::vfx_studio::VfxStudioState::default(),\n"
        "            altitude_touch: None,\n",
    ),
    (
        "        if self.mobile_ui.insert_open {\n"
        "            self.mobile_ui.insert_open = false;\n"
        "            return true;\n"
        "        }\n"
        "        if self.mobile_ui.open_drawer.is_some() {\n",
        "        if self.mobile_ui.insert_open {\n"
        "            self.mobile_ui.insert_open = false;\n"
        "            return true;\n"
        "        }\n"
        "        if self.mobile_ui.vfx_studio.open {\n"
        "            self.mobile_ui.vfx_studio.open = false;\n"
        "            return true;\n"
        "        }\n"
        "        if self.mobile_ui.open_drawer.is_some() {\n",
    ),
    (
        "            if self.mobile_ui.insert_open || self.mobile_ui.anims.insert > 0.005 {\n"
        "                self.mobile_insert_sheet(ctx, screen, insets);\n"
        "            }\n"
        "            // Floating bottom-right eye icon",
        "            if self.mobile_ui.insert_open || self.mobile_ui.anims.insert > 0.005 {\n"
        "                self.mobile_insert_sheet(ctx, screen, insets);\n"
        "            }\n"
        "            if !self.mobile_chrome_hidden() && !client_playing {\n"
        "                let mut vfx_state = std::mem::take(&mut self.mobile_ui.vfx_studio);\n"
        "                let vfx_actions = crate::vfx_studio::mobile_panel::show_mobile_vfx_studio(\n"
        "                    ctx,\n"
        "                    &mut vfx_state,\n"
        "                    screen,\n"
        "                    insets,\n"
        "                );\n"
        "                if !vfx_actions.is_empty() {\n"
        "                    self.handle_vfx_studio_actions(ctx, &mut vfx_state, vfx_actions);\n"
        "                }\n"
        "                self.mobile_ui.vfx_studio = vfx_state;\n"
        "            }\n"
        "            // Floating bottom-right eye icon",
    ),
    (
        "                                            if menu_tile(ui, col_w, th, \"user-plus\", \"Rig Builder\") {\n"
        "                                                self.mobile_ui.open_drawer = Some(MobileDrawer::Rigs);\n"
        "                                                self.chars.open = false;\n"
        "                                                close = true;\n"
        "                                            }\n"
        "                                        });\n",
        "                                            if menu_tile(ui, col_w, th, \"user-plus\", \"Rig Builder\") {\n"
        "                                                self.mobile_ui.open_drawer = Some(MobileDrawer::Rigs);\n"
        "                                                self.chars.open = false;\n"
        "                                                close = true;\n"
        "                                            }\n"
        "                                        });\n"
        "                                        ui.horizontal(|ui| {\n"
        "                                            ui.spacing_mut().item_spacing.x = gap;\n"
        "                                            if menu_tile(ui, inner_w, th, \"sparkles\", \"VFX Studio\") {\n"
        "                                                self.mobile_ui.vfx_studio.open = true;\n"
        "                                                self.mobile_ui.open_drawer = None;\n"
        "                                                close = true;\n"
        "                                            }\n"
        "                                        });\n",
    ),
    (
        "                            (\"PointLight\", \"PointLight\"),\n"
        "                            (\"ScreenGui\", \"ScreenGui\"),\n",
        "                            (\"PointLight\", \"PointLight\"),\n"
        "                            (\"ParticleEmitter\", \"ParticleEmitter\"),\n"
        "                            (\"Beam\", \"Beam\"),\n"
        "                            (\"Trail\", \"Trail\"),\n"
        "                            (\"Fire\", \"Fire\"),\n"
        "                            (\"ScreenGui\", \"ScreenGui\"),\n",
    ),
    (
        "                                \"PointLight\" => self.game.doc.selection.first().copied().or_else(|| self.game.doc.workspace()),\n",
        "                                \"PointLight\" | \"ParticleEmitter\" | \"Beam\" | \"Trail\" | \"Fire\" => self.game.doc.selection.first().copied().or_else(|| self.game.doc.workspace()),\n",
    ),
]

for i, (old, new) in enumerate(replacements, 1):
    count = src.count(old)
    assert count == 1, f"Replacement #{i} matched {count} times"
    src = src.replace(old, new, 1)

path.write_text(src, encoding="utf-8")
print("Patched src/mobile_ui.rs cleanly.")
