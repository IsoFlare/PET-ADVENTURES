# Compatibility and limits
- Built against Sunrise `814d486`, Minecraft 26.3, mod API 0.2, client side only. Uses no mixins and no native patches.
- Uses only: settings, key mappings, the config screen, `submit_custom_geometry`, `render_gui_post`, `client_tick_post`, screen widgets, biome reads, the config directory.
- Not used because not verified: custom entities, sounds.
- Works alongside optimisation mods; companions are ordinary alpha-blended quads and name tags.
- The save file is plain text in the game's config folder. Delete `config/pet_adventures/` to reset progress.
- Not tested in a running game by the author of this build: follow feel, menu look on your screen size, and whether the config folder is writable on your device. If saving is impossible, the mod keeps working but forgets progress on exit (a warning is logged).
