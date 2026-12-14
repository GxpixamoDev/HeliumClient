# Feather module coverage in Helium

Feather publishes 92 common module names. Some names describe an entire settings page. The table identifies the behavior available in Helium 26.4.1. A shared name alone establishes no compatibility with Feather's player accounts, network or server API. [Feather module reference](https://docs.feathermc.com/server-api/mods/)

| Feather modules | Helium controls and scope |
| --- | --- |
| Zoom, Nametags | Hold C to zoom and scroll to adjust. Companion Config provides toggle mode, smooth transitions and sensitivity. The local third-person tag and profile bar show Helium's mark. Player names render without an underline. |
| Attack Indicator, Subtitles | Companion can show attack recharge below the crosshair. Client mods can enlarge sound captions and color directional cues. Turn on Minecraft subtitles to see them. |
| Armor Bar, Armor Status, Hearts, Potion Effects, Saturation | Client mods shows armor rating, equipment durability, compact health and effects. Companion shows numeric saturation. |
| Coordinates, CPS, FPS, Keystrokes, Mousestrokes, Ping, Playtime, Reach Display, Server Address, Speed Meter, System Resources, TPS | Enable the corresponding HUD indicators in Client mods. Reach is measured at a hit. Server TPS is an estimate. |
| Direction, Time, Stopwatch, Light Level Overlay, Player Model | Companion provides compass bearing, world time, a stopwatch, light at the player's location and a paper doll. Client mods also shows local time. |
| Combo Display, Crosshair, Block Overlay, Hitbox, Hit Indicator, Jump Reset | PvP & HUD and Client mods offer the crosshair, block outline, hitboxes, consecutive hits, hit direction and jump timing. |
| Block Indicator, Damage Indicator, TNT Timer, Horses, Elytras | Target readouts include block identity, health and nearby TNT fuse. Other options show mount speed, elytra durability and flight speed. |
| Auto Perspective, Auto Text, Snaplook, Toggle Sprint, Drop Prevention | Companion provides mount perspective, bound messages/commands, snaplook and hotbar slot locks. Minecraft Controls and Client mods expose toggle sprint and sneak. |
| Autohide HUD, Boss Bar, Custom F3, Scoreboard, Title Tweaker, UI Scaling, ViewModel | Client mods can hide full vitals and the sidebar, simplify debug output, shrink titles/boss bars and use compact hands. GUI Scale changes interface size. |
| Brightness, Color Saturation, Custom Fog, FOV Changer, Motion Blur, Time Changer, Weather Changer | Controls are spread across PvP & HUD, Video Settings, Client mods and the Helium-Optics shader. Time and weather overrides apply to the local view. |
| Inventory, Item Counter, Item Despawn, Item Info, Item Physic, Loot Beams, Shulker Tooltips, Tooltips, Totem, UHC Overlay | Client mods and Companion provide inventory tools, counts, item-detail and container tooltips, drop physics, beams, expiry flashing and resized UHC drops. Expiry flashing uses single-player age. Item details appear in tooltips. |
| Camera, Custom Chat, Dark Mode, Glint, Screenshot, Tablist | Replay Studio supplies camera tools. Other controls cover chat timestamps/search, dark container panels, quieter glint, screenshot browsing and numeric tab ping. |
| Backups, Cull Logs, Custom Advancements Screen, Keybind Search, Pack Display, Reconnect | The launcher handles world backups. Client mods includes archived-log cleanup, remaining advancement criteria, active pack and reconnect. Controls has binding search. |
| Death Info, Team Tracker, Tier Tagger, Toast Control, Voice, Waypoints | Companion includes last-death and manual markers, server locator data, saved vanilla tiers and recipe/tutorial notification switches. Helium Party offers voice and nearby voice for connected participants. |
| Mob Overlay, Perspective, Sound Filters, Hypixel | Companion outlines the entity under the crosshair in violet, amber or white, preserving vanilla glow colors. Bind **Hold to look around** in Controls to move the camera independently of player aim, including in third person. Companion Config can soften storms, explosions, portals and cave ambience. On Hypixel, bind **Show Hypixel location** or run `/helium_location` to show the server-reported game, mode, map and lobby. |
| Animations | Helium offers individual animation options, hit tint and hitboxes. More animation presets and per-species overlay controls are staged for later work. |
| Discord | The local Discord integration is implemented. Set `HELIUM_DISCORD_APPLICATION_ID` to a Helium-owned application ID to enable the setting. A bundled default is pending. |
| Nick Hider | In launcher Client mods, choose whether to mask your own identity, other players, or both. The native client uses local aliases on nametags, in chat, on the scoreboard and in the player list, and shows a default player skin. |
| Pack Organizer | Put resource packs in folders under the resourcepacks directory. Resource Packs displays each folder path, distinguishes packs with the same filename and remembers selections across reloads. |

The groups above track the public list as of December 14, 2026. Future stages extend partial modules and check their controls in single-player and multiplayer. Official Zoomify runs in Fabric instances. Helium Companion implements native zoom for the Rust client.

### Lunar feature coverage

The controls above also cover Lunar's public HUD, zoom, freelook, replay, waypoint, inventory and chat modules. The following entries track additional controls against the [Lunar mod options](https://lunarclient.dev/apollo/developers/mods/waypoints).

| Module | Helium control |
| --- | --- |
| Day Counter | Companion Config → World day shows the day from the world's clock. |
| Momentum and View Angles | Velocity shows movement on each axis in metres per second. Yaw / pitch shows both angles in degrees. |
| Height Limit | Build height limit shows the highest placeable Y and distance from it. A depth-tested grid marks the ceiling when the player is within eight blocks. The radius is adjustable. Custom server game-mode ceilings require server data. |
| Potion Counter | Healing potions / mushroom soups counts drinkable, splash and lingering healing potions, plus mushroom stew in the inventory and offhand. |
| Nick Hider and Pack Organizer | See the controls in the Feather table above. |
| WorldEdit CUI | Enable WorldEdit selection outlines in Client mods before joining a WorldEdit server. The client displays cuboids, polygons, ellipsoids, cylinders and polyhedra from its CUI channel. |
| Mumble Link | On desktop, enable Mumble positional audio in Multiplayer settings and enable the Link plugin in Mumble. Helium supplies avatar and camera positions while connected to a server. |
| Additional integrations | Radio, Hypixel game-specific tools and configurable kill sounds still need individual implementation and verification. |
