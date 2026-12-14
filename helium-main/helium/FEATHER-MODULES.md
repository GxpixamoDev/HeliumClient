# Feather module coverage in Helium

Feather publishes 92 common module names. Some names describe an entire settings page. The table identifies the behavior available in Helium 26.4.8. [Feather module reference](https://docs.feathermc.com/server-api/mods/)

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
| Inventory, Item Counter, Item Despawn, Item Info, Item Physic, Loot Beams, Shulker Tooltips, Tooltips, Totem, UHC Overlay | Client mods and Companion provide inventory tools, counts, item-detail and container tooltips, drop physics, beams, expiry flashing and resized UHC drops. Expiry flashing uses single-player age. Enable Show enchantments on item pickup in Client mods for a four-second readout when you collect an enchanted stack. Food and saturation in item tooltips shows consumable values from the effective food component. |
| Camera, Custom Chat, Dark Mode, Glint, Screenshot, Tablist | Replay Studio supplies camera tools. Other controls cover chat timestamps/search, dark container panels, quieter glint, screenshot browsing and numeric tab ping. |
| Backups, Cull Logs, Custom Advancements Screen, Keybind Search, Pack Display, Reconnect | The launcher handles world backups. Client mods includes archived-log cleanup, remaining advancement criteria, active pack and reconnect. Controls has binding search. |
| Death Info, Team Tracker, Tier Tagger, Toast Control, Voice, Waypoints | Companion includes last-death and manual markers, server locator data, saved vanilla tiers and recipe/tutorial notification switches. Helium Party offers voice and nearby voice for connected participants. |
| Mob Overlay, Perspective, Sound Filters, Hypixel | Companion outlines the entity under the crosshair in violet, amber or white, preserving vanilla glow colors. Bind **Hold to look around** in Controls to move the camera independently of player aim, including in third person. Companion Config can soften storms, explosions, portals and cave ambience. On Hypixel, bind **Show Hypixel location** or run `/helium_location` to show the server-reported game, mode, map and lobby. |
| Animations | Companion Config offers short, sweeping and lowered-hand animations. PvP & HUD also offers the Legacy combat pose. To customize a target species, enable Target outline and use `/helium_outline zombie red`. The available colors are violet, amber, white, red, green and blue. Use `off` to suppress that species or `default` to restore its global setting. |
| Discord | The local Discord integration is implemented. Set `HELIUM_DISCORD_APPLICATION_ID` to a Helium-owned application ID to enable the setting. A bundled default is pending. |
| Nick Hider | In launcher Client mods, choose whether to mask your own identity, other players, or both. The native client uses local aliases on nametags, in chat, on the scoreboard and in the player list, and shows a default player skin. |
| Pack Organizer | Put resource packs in folders under the resourcepacks directory. Resource Packs displays each folder path, distinguishes packs with the same filename and remembers selections across reloads. |

The groups above track the public list as of December 14, 2026. Future stages extend partial modules and check their controls in single-player and multiplayer. Official Zoomify runs in Fabric instances. Helium Companion implements native zoom for the Rust client.

### Lunar feature coverage

The controls above also cover Lunar's public HUD, zoom, freelook, replay, waypoint, inventory and chat modules. The following entries track additional controls against the [Lunar mod options](https://lunarclient.dev/apollo/developers/mods/waypoints).

| Module | Helium control |
| --- | --- |
| Action Bar and Locator Bar | In Right Shift → PvP & HUD, adjust each bar’s size and vertical position. Set the locator size to zero to hide its markers and background. |
| Auto Text Actions | Enable Chat phrase actions in Companion Config. For example, `/helium_trigger 1 start Race begins` starts the stopwatch when that phrase arrives. Use `pause` to pause the stopwatch, `bell` for a local alert or `/helium_trigger 1 off` to clear the slot. |
| Damage Tint | Right Shift → PvP & HUD → Low health tint. Choose the color, maximum opacity and health threshold in hearts. The screen edges fade in as health falls. |
| Team View and Markers | In Client mods, Online scoreboard teammates shows the players on your vanilla team who are in the server tab list. Nick Hider applies to the roster. Connect your game to Helium Party, bind Ping block to Helium Party or use `/helium_ping Bridge`. Party members on the same multiplayer server and dimension see your marker for two minutes. A new ping replaces it and `/helium_unping` clears it. |
| Day Counter | Companion Config → World day shows the day from the world's clock. |
| Momentum and View Angles | Velocity shows movement on each axis in metres per second. Yaw / pitch shows both angles in degrees. |
| Height Limit | Build height limit shows the highest placeable Y and distance from it. A depth-tested grid marks the ceiling when the player is within eight blocks. The radius is adjustable. Custom server game-mode ceilings require server data. |
| Potion Counter | Healing potions / mushroom soups counts drinkable, splash and lingering healing potions, plus mushroom stew in the inventory and offhand. |
| Nick Hider and Pack Organizer | See the controls in the Feather table above. |
| WorldEdit CUI | Enable WorldEdit selection outlines in Client mods before joining a WorldEdit server. The client displays cuboids, polygons, ellipsoids, cylinders and polyhedra from its CUI channel. |
| Mumble Link | On desktop, enable Mumble positional audio in Multiplayer settings and enable the Link plugin in Mumble. Helium supplies avatar and camera positions while connected to a server. |
| 2D Items, Item Customizer, Mob Size and Particle Changer | Under PvP & HUD, Items & combat offers camera-facing flat drops. Visuals & camera offers separate mob and player model sizes from 25–100% and particle sprite sizes from 0–200%. Server hitboxes and combat calculations use the server's dimensions. |
| Scrollable Tooltips, Shiny Pots and Cooldowns | Items & combat offers wheel scrolling for oversized item tooltips, Shift + wheel for horizontal movement, full-slot glint behind potions and a readout of active cooldowns. |
| Item Tracker | Companion Config → Item gains and losses shows stack count changes for a configurable duration. Inventory sorting and changes between hands or armor slots preserve the total. |
| Kill Sounds and PvP Info | Companion Config lets you pick an arrow, bell or orb sound and set its volume. Kills / deaths / streak tracks server-announced player deaths for the current world. These features recognize Minecraft death messages with player identities. Servers with custom announcements can use a different format. |
| Knockback Trainer | Turn on Jump timing after a hit in Client mods. PvP & HUD → Items & combat sets the target and tolerance in client ticks. The HUD shows the measured interval and whether the jump was early, late or on target. |
| Quickplay | Bind Open Hypixel Quickplay in Controls, or run `/helium_quickplay` on Hypixel. Choose Bed Wars Solo, Doubles, 3v3v3v3, 4v4v4v4, or Solo/Teams Build Battle. Each selection requests one queue. [Queue command reference](https://hypixel.net/threads/all-play-commands-as-of-jan-1st-2026.6038287/) |
| Hypixel Stats, Bed Wars and SkyBlock | Client mods offers match statistics from the current Hypixel sidebar, hidden food/armor rows in Bed Wars and hidden vanilla hearts in SkyBlock. Available stats depend on what the server currently displays. Historical account statistics require a separate integration. |
| Radio | Open Radio from the launcher, save a station's name and HTTPS audio stream, and press Play station. The browser provides playback, mute and volume controls while Minecraft runs. Stations are saved locally. Lunar's licensed Styngr catalog is a separate service. |
| Rewind and Replay Mod | Record a session in Replay Studio, then scrub the timeline and fly the camera to review it. |
| 3D Skins, Chunk Borders, Lighting, Menu Blur and Hurt Cam | Skin Customization has 3D skin layers. Minecraft's chunk-border overlay, brightness, menu background blur and damage tilt remain available through their normal controls. |

### Scope of compatibility

Helium provides its own multiplayer and launcher services. Lunar and Feather accounts, third-party voice networks, proprietary radio catalogs, and server-specific statistical APIs each need their own service access. The public module names cover different options across Minecraft versions. Server-protocol compatibility requires a separate implementation and interoperability tests.
