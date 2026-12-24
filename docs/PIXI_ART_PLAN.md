# Pixi and the 3D sources: what to do with them

**The owner's answers (2026-12-24):** yes to turning sails, a sailing ship and looks by level for the castle, see ticket 11 in `TICKETS.md`. River banks become a larger ticket of their own, 12. No night. Everything below is as it was written before that.

A proposal. Nothing in the game was changed. Written on 2026-12-23, before the river (7d) and the early buildings (7g) were built. Those now exist on their own branches, with plain water tiles, so the river's banks are still to do. *Measured* means I rendered it from our models and looked at the result. *Estimate* means I worked it out.

## Recommendation

**Keep Pixi, and keep making pictures ahead of time. Use the models for a few parts that move, and for the river. Don't draw 3D in the browser.**

1. **First make the map lighter.** Lower it to 30 pictures per second, and draw the water less finely. The ocean will fill much of the screen with moving water, which is probably the heaviest thing on the map.
2. **Then a river with real banks**, together with ticket 7d. The packs have river pieces with a hole where the water is, so our moving water can show through.
3. **Then turn the windmill's sails.** They are a separate part of the model. It costs 3 kB, and I found no visible difference from the real 3D version.
4. **Then let buildings look different at higher levels.** This is the only idea that improves both maps without drawing anything twice.

Leave out for now: lighting from 3D data, day and night, and real-time 3D.

## Look at these first

They are mock-ups put together from pictures, not the game.

- [River, bridge and town hall](pixi/scene-day.webp)
- [The same with a turning mill](pixi/windmill-turning.gif)
- [The same at night](pixi/scene-night.webp)
- [Sails, real 3D on the left and the cheap way on the right](pixi/fan-real-vs-turned.webp)
- [The 15 river pieces](pixi/rivers.webp)
- [The watermill from eight sides](pixi/watermill-turned.webp)
- [Unused models](pixi/models.webp)
- [The ship in six directions](pixi/ships.webp)

## What we have

- **605 models**, many of them the same thing in four colours. **None has a ready-made animation**, so we would turn or move the parts ourselves.
- **Separate parts that can move:** windmill sails, water wheel, saw of the lumber mill, cart wheels, catapults, gates.
- **One solid piece:** ships, flags, horses, units. A ship can glide and rock, but its sails can't flap. The flags on buildings are part of the building.
- **Unused and useful:** town hall, tavern, watchtower, workshop (could be the mason's yard), docks, shipyard, two bridges, all river and coast pieces, boats, a merchant's cart, building sites in three stages, scaffolding, and colours for summer, fall and winter.
- **Now:** the map uses 45 pictures, 297 kB together. They take about 32 MB of graphics memory, because 60% of each picture is empty on average. (Measured size, estimated memory.)

## The options

*Download* is on top of today's 297 kB of map pictures. *Battery* is an estimate for a phone, compared to now.

| Option | Download | Work | Risk | Battery | Performance map needs | Advice |
|---|---|---|---|---|---|---|
| 30 pictures per second, coarser water | 0 | small | low: water may look softer | **better** | nothing | **1st** |
| River pieces with banks | about 80 kB for 15 pieces | medium | medium: water must follow the banks | about the same | the same pictures, with still water below | **2nd** |
| Windmill sails as a layer | 3 kB | small | low | about the same | nothing: keeps today's picture | **3rd** |
| Looks by building level | about 10 kB per look | small each | low | the same | nothing extra: same pictures | **4th** |
| Boats and ferries that glide | about 6 kB per direction | medium | low | about the same | a still boat | with the ferries |
| Water wheel, 8 frames | 13 kB | small | low | about the same | nothing | only after turning the building |
| Beaches and coast pieces | 100 to 200 kB | medium | medium: up to 30 pieces, and not every shape exists | the same | the same pictures | later |
| All pictures on one sheet | about 0 | small to medium | low | slightly better | nothing, if Pixi makes the sheet at the start | when we have many more pictures |
| Evening and night with lit doors | about 0 | medium | medium: see below | slightly worse | a darker colour, or nothing | ask first |
| Seasons for other maps | about 300 kB per season, only on that map | small to medium | low | the same | the same pictures | nice for map 2 |
| Shadows as their own layer | about 4 kB per building | medium | medium: order of layers | slightly worse | an extra picture per building | no |
| Lighting from 3D data ("normal maps") | about 380 kB, and twice the memory | large | high | worse | can't be done simply | no |
| Real-time 3D | about 150 kB of code and 790 kB of models | very large | high | probably much worse | still needs all pictures | no |

## Why, in a few words

**Lighter first.** The map is drawn up to 60 times a second, also when only clouds and water move. Pixi's own guide suggests 30 to save battery. Dragging and zooming should stay at 60, so that they feel smooth. The water is worked out for every screen pixel, at up to double sharpness, and soft moving water doesn't need that. In a hidden tab the browser already stops the drawing, but not in a window that is visible on a second screen.

**River.** A river piece goes in at one side and out at another. That gives 15 combinations, and three models cover them all. We can't just turn a finished picture, because we look at the ground from an angle, so each direction is rendered. Two things I learned from the trial:
- Water must be drawn row by row with the land. Otherwise the side of the tile behind shows through the hole.
- Today's moving water covers whole tiles, so it would run over the banks. It needs an extra small picture per piece that says where the water is.

**Windmill.** I tried 12 frames (34 kB) and a single picture of the sails that Pixi turns (3 kB). The single picture is smaller and smoother. It should turn slowly, and stand still in performance mode. The faint shadow of the sails is left out.

**Water wheel and saw.** From our side, the roof hides most of the wheel. The building would have to be turned about 60 to 120 degrees first. The saw is probably too small to notice.

**Looks by level.** For example a small keep, then the castle, then a castle with walls. Two extra looks for all 13 buildings would be about 250 kB, so start with the core and one or two others. A change of look must keep the same place and about the same height, so that nothing jumps.

**Night.** It looks good in the mock-up, but the models have almost no windows, so we would place each light by hand. The bigger problem is that dark tiles already mean "not yours yet". If you want it, make it a choice in the settings, never something that changes while you play.

**Lighting from 3D data.** Pixi has no built-in support. The one add-on I found for our version is tiny (10 changes, 9 stars, no releases) and also pulls in the library of another animation tool (Spine). Our models have flat colours, so the gain would be small.

**Real-time 3D.** Its main gain is a camera that turns, which you don't want. Pixi and three.js can share one canvas, but then we load and maintain both. Performance mode would still need every picture.

**Tricks we don't need yet.**
- *ParticleContainer* is for many thousands of specks. We have perhaps a hundred puffs of smoke, and Pixi still calls it experimental.
- *Keeping the ground as one big picture:* zoomed in on a sharp screen it would be larger than many phones allow, or blurry.
- *Smaller copies for zooming out (mipmaps):* we already have them. On one sheet, pictures need some space between them, or colours leak.

## Suggested order

Each step is one small ticket, and can be judged by looking.

1. **Measure on your phone.** Play 10 minutes in each mode, and note battery, warmth and the number beside the zoom buttons.
2. **30 per second, and coarser water.** Measure again. If the difference is small, we know that the pictures aren't the problem.
3. **River pieces**, inside ticket 7d, first with still water in both maps. Then the moving water between the banks.
4. **Windmill sails.** This also teaches `web/art` to make a picture of one part, which boats and other things can use.
5. **Pictures for the harbour, bridge, town hall, tavern, watchtower and mason's yard**, when those are built. The bridge needs three directions, and must be fitted: in the mock-up it hangs over the tile in front.
6. **Three looks for the core.** If you like it, do other buildings.
7. **A ferry or ship that glides** once there is a harbour. The ship could leave when you set sail, without moving the camera.
8. **One sheet for all pictures**, only if loading or phone memory becomes a problem.

## Questions for you

1. **How wide is the river?** The pieces with banks fit a river of one tile wide. `DESIGN.md` also puts shallow water along the banks. Grass banks between river and shallows would look odd. I suggest banks where the river meets land, and an open side towards shallow water. That needs more than the 15 pieces.
2. **Are slowly turning sails fine**, or is that already "too much movement"? They could have their own off switch, or follow the one for effects.
3. **Do you want evening or night at all?**

## What I couldn't check

- **Speed and battery on a real phone or graphics card.** All battery advice is an estimate. I found no trustworthy measurement for a game like ours.
- **Pixi itself.** The trials were made with the picture tools, so moving water between the banks is untested.
- **Bridge, harbour and coast** against the real rules, because the river isn't built yet.
- **Real-time 3D** was only measured in size, not in speed. The 790 kB covers 33 models, compressed but not optimised, so it could be smaller.

Sources: Pixi's guides on [performance](https://pixijs.com/8.x/guides/concepts/performance-tips), [the render loop](https://pixijs.com/8.x/guides/concepts/render-loop), [caching](https://pixijs.com/8.x/guides/components/scene-objects/container/cache-as-texture), [particles](https://pixijs.com/8.x/guides/components/scene-objects/particle-container) and [mixing with three.js](https://pixijs.com/8.x/guides/third-party/mixing-three-and-pixi); the lighting add-on [pixijs-light2d](https://github.com/haiyoucuv/pixijs-light2d).
