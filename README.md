# Team

Play together without typing, for [Horizon](https://playhorizon.dev) (Minecraft: Java Edition 26.3 in Rust, mod API 0.2). A native mod, in English and Arabic.

- **Ping**: press **V** (rebindable) while looking at anything up to 128 blocks away. Everyone sees a marker over it, through walls, with its distance: a locator-bar dot in your colour, a sword over a hostile mob (the marker follows it), the block's icon over an ore or a container. A ping on a place also stands on a thin beam of light in your colour, the beacon beam's look, seen from afar over the terrain. Ping your own marker again to take it away; each player has one marker, which lasts 30 seconds.
- **Team cards**: each friend in the game's tooltip panel at the top right, under the game's own effect icons and toasts, in every language (or top left: Options > Mods > Team), so the minimap keeps the other corner: their head with their level, armour, hearts and food as the HUD draws them, and how far they are, or their dimension's block when they are elsewhere. A card flashes red when its player gets hurt; when they are down ([Share](https://github.com/ameliiom/share)'s revive) their hearts turn withered, and where they lie a withered heart with a green bar shows how far your revive got.
- **Alert**: when a friend loses 4 or more health within 2 seconds, or drops below 3 hearts, a short hurt sound plays and a bigger red arrow at the screen edge points to them for 3 seconds.
- **Where they are**: when a friend or a marker is out of view, an arrow at the screen edge points to it, clear of the hotbar and the top corners. A friend in view but farther than the game's own name tag (64 blocks) gets a dot in their colour where they stand, seen through anything.
- **On the map**: with [Map](https://github.com/ameliiom/map) installed, friends and pings also show on its minimap and world map. Map reads them through Team's small public API (`with_mates`, `with_markers`, `colour`).

Everyone on the server is on the team. Install it on every client and on the server (in single player or LAN, the host's game is the server).

**Options > Mods > Team > Config**: pings, cards, arrows, the ping sound and the alert on or off, the cards' side, the marker size.

## Install

Needs [Kit](https://github.com/ameliiom/kit) 0.1.2 or later, the shared code of these mods, installed the same way (`kit.hmod`, `mod.kit:true`).

1. Copy `team.hmod` into `%APPDATA%\horizon\horizon-native-mods\`.
2. Add the line `mod.team:true` to `%APPDATA%\horizon\horizon-mods.txt`.
3. Build: in the launcher's Mods page press **Build**, or run `horizon-launcher native-build --instance horizon --trust-native-code`. A native mod runs with your rights: install it only from a source you trust.
4. Play.

Built for Horizon Nightly `f037744` (2026-11-21).

## Build

```powershell
cargo horizon-mod build
```

The source package is `target\horizon-mod\team.hmod`; the launcher compiles it (step 3 above).

## Licence

MIT, see [LICENSE](LICENSE).

## Changes
- **0.3.5**: cards in the top right under the game's icons in every language (the minimap keeps the other corner); edge marks are the game's locator dot, a red heart for a friend in trouble, a withered heart and a bar for a friend who is down; a dot where a far friend stands; a thin beam of light on a ping; hearts and panels from Kit (the same as Jade's); no direction arrow on the card (the edge mark and the minimap show it); one word for the other player: friend.
