# PET ADVENTURES
**Small Companions. Big Adventures.**

![PET ADVENTURES](docs/images/logo.png)

A collectable companion mod for Starling Launcher (Sunrise), written in native Rust with the Sunrise mod API only. Nine original voxel companions follow you through the world. Explore, walk and discover biomes to meet them all, then raise each one from Baby to Best Friend.

Made by **IsoFlare**. MIT licence.

**Trailer:** [docs/trailer/PET-ADVENTURES-Official-Trailer.mp4](docs/trailer/PET-ADVENTURES-Official-Trailer.mp4)  |  **Download:** [releases/pet_adventures.smod](releases/pet_adventures.smod)  |  [YouTube description](docs/YOUTUBE_DESCRIPTION.md)

![All nine companions](docs/images/showcase_all_companions.png)
*The image above is a software render of the mod's own voxel models (made with `tools/render_preview.rs`), not hand-painted concept art. In-game they are drawn the same way, as flat-coloured blocks.*

## Install
1. Download `releases/pet_adventures.smod` and put it in your Starling mods folder.
2. Start the game. Open the menu from **Options > Mods > Pet Adventures**, or bind **Open PET ADVENTURES menu** in Controls (all three keys are unbound by default).
3. Your starter companion, FLUFFY, is already equipped and follows you.

Optional keys: **Pet your companion** and **Make your companion do a trick**.

## How it works
- **Companions** are drawn by the mod itself through the world-geometry hook (`submit_custom_geometry`), as small 3D creatures built from coloured blocks. No custom entities, mixins or native patches are used.
- **Following**: your equipped companion trails behind and to your right at your follow distance, eases toward you smoothly, keeps a little personal space, faces you when you stand still and its walking direction when you move. It snaps next to you after a teleport, a dimension change or a respawn, and cannot get stuck because it has no collision to get stuck on.
- **Animations**: idle, floating, walking, following, looking at you, celebrating, sleeping (after a while standing still), spinning, discovery, equip and petting. Every companion has its own animation numbers (bob, hop, flap, tail, orbit speed...).
- **XP and growth**: 1 XP per 8 blocks walked, 1 XP per 20 seconds together, 25 XP for each new biome, 2 XP for petting (rate limited), plus challenge bonuses. **Growing** at 250 XP and **Best Friend** at 1000 XP (extra sparkle and a gold star badge). Stages are cosmetic only.
- **Collecting**: no luck, no gambling, no purchases. Each companion has a clear goal.

| Companion | Rarity | How to unlock |
|---|---|---|
| FLUFFY (Cloud Spirit) | Common | Starter |
| SPARK (Electric Sprite) | Common | Walk 500 blocks |
| MOSSY (Forest Spirit) | Common | Discover 3 biomes |
| EMBER (Fire Elemental) | Rare | Visit a Nether biome |
| GLACIER (Ice Guardian) | Rare | Visit a snowy or frozen biome |
| SHADOW (Phantom) | Rare | Enter a cave biome (lush caves, dripstone caves, deep dark) |
| NOVA (Cosmic) | Epic | Discover 15 biomes |
| ASTRAL (Celestial Dragon) | Legendary | Get any companion to Best Friend |
| PHOENIX (Flame Bird) | Legendary | Collect the other eight |

A **NEW COMPANION DISCOVERED!** card slides in with a look that depends on rarity (plain, blue glow, pulsing purple, animated gold with sparkles).

## The menu
Dark charcoal panels, orange primary accent, cyan secondary, purple for epic. Tap or click; drag or scroll to move a page. Pressing a button only fires when you release without dragging, so scrolling on a phone never triggers things by accident.

| Page | Contents |
|---|---|
| Collection | Grid of all nine: preview, name, rarity, level, owned state, Select button. Locked ones show a silhouette. |
| Details (tap a card) | Large animated preview, animation chips (Idle, Spin, Celebrate, Sleep, Discover, Equip), personality, description, XP bar, Equip / Unequip, New name, Pet, Trick, Follow and Sparkles toggles. Locked companions show how to unlock them and your progress. |
| Equipped | The same detail view for the companion you have out. |
| Journal | Stats, unlock progress for every companion, nine collection challenges with XP rewards. |
| Settings | Enable companions, follow, particles, animation quality, follow distance (1.5-5), companion scale (0.5-2.0), HUD badge, performance mode, notifications, name tag. Every row is a real Sunrise setting. |
| Presets | Cozy, Showcase, Performance, Minimal, and reset to defaults. |
| About | Logo, version, credits, how it works, limits. |

**Renaming**: the footer text field renames the equipped companion (letters, digits, spaces, `-`, `_`, `'`, up to 16 characters). **New name** picks a friendly name for phones without a keyboard.

## Performance
A companion is roughly 60 to 100 coloured boxes. Only visible faces are drawn and each frame reuses its buffers. Particles are stateless (no per-particle objects), capped at 4 / 8 / 14 by quality and at 3 in performance mode. Beyond 64 blocks nothing is drawn. Menu previews are cached or small software renders. Nothing is spawned in the world, so there is nothing to leak when you change dimension.

## Saved data
`config/pet_adventures/save.txt` (plain text, versioned, with a `.bak` copy). Written at most every 30 seconds while something changed, when you leave a world and when the game closes. A damaged file falls back to the backup, then to a fresh start.

## Honest limits
- Client-side only: **other players do not see your companion**.
- No collision or pathfinding. Companions hover or walk at your height.
- No sound in this version.
- Colours are flat (unlit) with simple face shading.
- The menu was designed and checked in code and with unit tests; it has not been screenshot-tested on a device.

## Build
```
cargo sunrise-mod build
```
The pure logic (models, animation, geometry, following, progression, saving, layout) has 100+ unit tests that run without the game. `tools/make_images.py` and `tools/render_preview.rs` regenerate the preview images.
