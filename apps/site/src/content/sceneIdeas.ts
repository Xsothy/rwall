// 110 scene ideas for new themes, shown on /themes in "Make a theme". From the owner's list
// "100 scene ideas for rwall (top-down, no sky)", kept as written, plus 101–110 (Cyberpunk and neon) added later. `rec` = the list's * (a good
// first pick); `done` = already a theme on this site. The Day prompt is the list's own; Dawn, Dusk,
// Night and the mask prompt are built in lib/scenePrompts.ts from the same wording rwall Settings uses.

import type { PromptConfig } from '../lib/scenePrompts'

export type SceneIdea = {
  n: number
  title: string
  /** a good first pick (* in the owner's list) */
  rec: boolean
  /** already a theme on this site */
  done: boolean
  /** the scene alone, for rwall Settings → Pictures → "Change the scene in the prompts" */
  scene: string
  /** the full Day prompt for an AI image generator */
  day: string
  /** optional prompt variable overrides (style, perspective, sky, include, exclude) */
  prompt?: Partial<PromptConfig>
}

export type SceneGroup = { name: string; scenes: SceneIdea[] }

export const sceneGroups: SceneGroup[] = [
  {
    "name": "Forest and nature",
    "scenes": [
      {
        "n": 1,
        "title": "Enchanted emerald forest",
        "rec": true,
        "done": false,
        "scene": "a deep emerald forest clearing with mossy giant trees, a winding stone path, glowing teal crystals among ferns, a small clear pond and a ruined stone archway overgrown with ivy",
        "day": "a deep emerald forest clearing with mossy giant trees, a winding stone path, glowing teal crystals among ferns, a small clear pond and a ruined stone archway overgrown with ivy, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 2,
        "title": "Ancient giant tree sanctuary",
        "rec": false,
        "done": false,
        "scene": "a sacred clearing around one colossal ancient tree with huge twisting roots, a ring of standing stones, small shrines with offerings, lanterns on wooden posts and a mossy path leading in",
        "day": "a sacred clearing around one colossal ancient tree with huge twisting roots, a ring of standing stones, small shrines with offerings, lanterns on wooden posts and a mossy path leading in, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 3,
        "title": "Cherry blossom woodland",
        "rec": true,
        "done": false,
        "scene": "a woodland of pink cherry blossom trees with petals covering the grass and paths, a small wooden tea house, a koi pond with a red arched bridge and stone lanterns",
        "day": "a woodland of pink cherry blossom trees with petals covering the grass and paths, a small wooden tea house, a koi pond with a red arched bridge and stone lanterns, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 4,
        "title": "Bamboo forest retreat",
        "rec": false,
        "done": false,
        "scene": "a quiet retreat inside a dense bamboo grove, a small wooden pavilion on stilts, a stream with stepping stones, raked gravel paths and moss-covered stone lanterns",
        "day": "a quiet retreat inside a dense bamboo grove, a small wooden pavilion on stilts, a stream with stepping stones, raked gravel paths and moss-covered stone lanterns, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 5,
        "title": "Autumn maple forest",
        "rec": false,
        "done": false,
        "scene": "a forest of red, orange and gold maple trees with fallen leaves covering the ground, a log cabin with a smoking chimney, a wooden footbridge over a stream and stacks of firewood",
        "day": "a forest of red, orange and gold maple trees with fallen leaves covering the ground, a log cabin with a smoking chimney, a wooden footbridge over a stream and stacks of firewood, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 6,
        "title": "Hidden waterfall valley",
        "rec": false,
        "done": false,
        "scene": "a lush hidden valley where a waterfall drops into a turquoise pool, mossy boulders, a rope bridge across the stream, a small hut on the bank and wildflowers along the water",
        "day": "a lush hidden valley where a waterfall drops into a turquoise pool, mossy boulders, a rope bridge across the stream, a small hut on the bank and wildflowers along the water, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 7,
        "title": "Moss-covered woodland village",
        "rec": false,
        "done": false,
        "scene": "a tiny village of round wooden houses with moss-covered roofs among old trees, winding dirt paths, small vegetable patches, a stone well and lanterns hanging from branches",
        "day": "a tiny village of round wooden houses with moss-covered roofs among old trees, winding dirt paths, small vegetable patches, a stone well and lanterns hanging from branches, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 8,
        "title": "Lush tropical rainforest",
        "rec": false,
        "done": false,
        "scene": "a dense tropical rainforest clearing with giant leaves, palms and hanging vines, a bright blue river, a small thatched jungle hut on stilts, colourful flowers and a wooden dock",
        "day": "a dense tropical rainforest clearing with giant leaves, palms and hanging vines, a bright blue river, a small thatched jungle hut on stilts, colourful flowers and a wooden dock, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 9,
        "title": "Mountain forest sanctuary",
        "rec": false,
        "done": false,
        "scene": "a pine-forest sanctuary on a mountainside with grey rock outcrops, a small stone shrine, a stone staircase climbing between levels, a cold clear stream and alpine flowers",
        "day": "a pine-forest sanctuary on a mountainside with grey rock outcrops, a small stone shrine, a stone staircase climbing between levels, a cold clear stream and alpine flowers, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 10,
        "title": "Flower-filled meadow forest",
        "rec": false,
        "done": false,
        "scene": "a sunny meadow full of colourful wildflowers surrounded by round leafy trees, a small cottage with a garden fence, beehives, a winding path and a little pond",
        "day": "a sunny meadow full of colourful wildflowers surrounded by round leafy trees, a small cottage with a garden fence, beehives, a winding path and a little pond, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      }
    ]
  },
  {
    "name": "Fantasy countryside",
    "scenes": [
      {
        "n": 11,
        "title": "Cozy medieval countryside village",
        "rec": true,
        "done": true,
        "scene": "a cosy medieval village of timber-framed cottages with red tiled roofs around a cobblestone square, a stone well, market stalls, a small chapel, fields and fences at the edges",
        "day": "a cosy medieval village of timber-framed cottages with red tiled roofs around a cobblestone square, a stone well, market stalls, a small chapel, fields and fences at the edges, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 12,
        "title": "Japanese countryside homestead",
        "rec": false,
        "done": true,
        "scene": "a traditional Japanese farmhouse with a dark tiled roof and engawa porch, rice paddies in neat terraces, a small vegetable garden, a koi pond and a wooden storehouse",
        "day": "a traditional Japanese farmhouse with a dark tiled roof and engawa porch, rice paddies in neat terraces, a small vegetable garden, a koi pond and a wooden storehouse, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 13,
        "title": "European alpine cottage",
        "rec": false,
        "done": false,
        "scene": "an alpine chalet with a wide wooden balcony and flower boxes on a green hillside, a stacked woodpile, a fenced pasture, a small barn and a mountain stream running past",
        "day": "an alpine chalet with a wide wooden balcony and flower boxes on a green hillside, a stacked woodpile, a fenced pasture, a small barn and a mountain stream running past, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 14,
        "title": "Rustic lakeside farmhouse",
        "rec": false,
        "done": false,
        "scene": "a rustic wooden farmhouse on the shore of a calm lake, a small dock with a rowing boat, a red barn, a vegetable garden, haystacks and a fenced chicken yard",
        "day": "a rustic wooden farmhouse on the shore of a calm lake, a small dock with a rowing boat, a red barn, a vegetable garden, haystacks and a fenced chicken yard, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 15,
        "title": "Forest herbalist cottage",
        "rec": false,
        "done": false,
        "scene": "a crooked herbalist's cottage in the woods with herbs drying under the eaves, raised herb beds, glass jars on shelves outside, a small greenhouse and a bubbling stream",
        "day": "a crooked herbalist's cottage in the woods with herbs drying under the eaves, raised herb beds, glass jars on shelves outside, a small greenhouse and a bubbling stream, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 16,
        "title": "Peaceful riverside village",
        "rec": false,
        "done": false,
        "scene": "a peaceful village along a wide gentle river, stone houses with gardens, a stone arch bridge, a watermill, boats tied to wooden jetties and willow trees on the banks",
        "day": "a peaceful village along a wide gentle river, stone houses with gardens, a stone arch bridge, a watermill, boats tied to wooden jetties and willow trees on the banks, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 17,
        "title": "Hillside wooden cabin",
        "rec": false,
        "done": false,
        "scene": "a wooden cabin on a terraced hillside with a large porch, stone retaining walls, a small orchard, a winding stair path and a creek tumbling down beside it",
        "day": "a wooden cabin on a terraced hillside with a large porch, stone retaining walls, a small orchard, a winding stair path and a creek tumbling down beside it, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 18,
        "title": "Fantasy ranger's woodland home",
        "rec": false,
        "done": false,
        "scene": "a ranger's home built into the roots of a large tree, a fenced training yard with targets, a lookout platform, stacked supplies, a campfire ring and a forest trail",
        "day": "a ranger's home built into the roots of a large tree, a fenced training yard with targets, a lookout platform, stacked supplies, a campfire ring and a forest trail, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 19,
        "title": "Charming mushroom village",
        "rec": false,
        "done": false,
        "scene": "a charming village of houses shaped like giant red and brown mushrooms, round doors and windows, winding moss paths, tiny gardens, a central pond and lanterns on stalks",
        "day": "a charming village of houses shaped like giant red and brown mushrooms, round doors and windows, winding moss paths, tiny gardens, a central pond and lanterns on stalks, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 20,
        "title": "Ancient stone cottage garden",
        "rec": false,
        "done": false,
        "scene": "an ancient grey stone cottage with a slate roof inside walled gardens, climbing roses, a stone birdbath, herb beds, an old well and a gravel path lined with lavender",
        "day": "an ancient grey stone cottage with a slate roof inside walled gardens, climbing roses, a stone birdbath, herb beds, an old well and a gravel path lined with lavender, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      }
    ]
  },
  {
    "name": "Water environments",
    "scenes": [
      {
        "n": 21,
        "title": "Turquoise lake sanctuary",
        "rec": true,
        "done": true,
        "scene": "a sanctuary on a turquoise lake with white stone terraces, a small temple on a rocky island joined by a wooden walkway, water lilies, reeds and rocks along the shore",
        "day": "a sanctuary on a turquoise lake with white stone terraces, a small temple on a rocky island joined by a wooden walkway, water lilies, reeds and rocks along the shore, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 22,
        "title": "Twin waterfall ponds",
        "rec": false,
        "done": false,
        "scene": "two clear ponds on different levels joined by twin waterfalls, a cottage beside the upper pond, a wooden bridge between them, stepping stones and flowers around the edges",
        "day": "two clear ponds on different levels joined by twin waterfalls, a cottage beside the upper pond, a wooden bridge between them, stepping stones and flowers around the edges, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 23,
        "title": "Crystal-clear spring valley",
        "rec": false,
        "done": false,
        "scene": "a valley with crystal-clear springs bubbling up between pale stones, small pools in a chain, a wooden bathhouse, stone paths and soft green moss everywhere",
        "day": "a valley with crystal-clear springs bubbling up between pale stones, small pools in a chain, a wooden bathhouse, stone paths and soft green moss everywhere, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 24,
        "title": "Riverside flower garden",
        "rec": false,
        "done": false,
        "scene": "a flower garden along a winding river with colourful beds in rows, a white gazebo, a small wooden bridge, benches, rose arches and willow trees by the water",
        "day": "a flower garden along a winding river with colourful beds in rows, a white gazebo, a small wooden bridge, benches, rose arches and willow trees by the water, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 25,
        "title": "Floating island lake",
        "rec": false,
        "done": false,
        "scene": "a calm lake with small grassy islands floating just above the water, each with a tree or a tiny hut, rope bridges linking them and a wooden pier on the shore",
        "day": "a calm lake with small grassy islands floating just above the water, each with a tree or a tiny hut, rope bridges linking them and a wooden pier on the shore, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 26,
        "title": "Mountain stream settlement",
        "rec": false,
        "done": false,
        "scene": "a small settlement of stone and wood houses beside a rushing mountain stream, wooden bridges, a water-powered sawmill, stacked logs and rocky banks with pines",
        "day": "a small settlement of stone and wood houses beside a rushing mountain stream, wooden bridges, a water-powered sawmill, stacked logs and rocky banks with pines, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 27,
        "title": "Hidden forest lagoon",
        "rec": false,
        "done": false,
        "scene": "a hidden turquoise lagoon surrounded by thick jungle and rocks, a small waterfall at one end, a sandy beach with a canoe, a hammock between palms and floating lily pads",
        "day": "a hidden turquoise lagoon surrounded by thick jungle and rocks, a small waterfall at one end, a sandy beach with a canoe, a hammock between palms and floating lily pads, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 28,
        "title": "Watermill countryside village",
        "rec": false,
        "done": false,
        "scene": "a countryside village built around a large wooden watermill, a mill pond, a stone bridge, cottages with gardens, sacks of grain and fields of crops around it",
        "day": "a countryside village built around a large wooden watermill, a mill pond, a stone bridge, cottages with gardens, sacks of grain and fields of crops around it, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 29,
        "title": "Lily pond garden retreat",
        "rec": false,
        "done": false,
        "scene": "a garden retreat around a wide lily pond full of pink and white water lilies, a wooden deck with a pavilion, stepping stones across the water and flowering shrubs",
        "day": "a garden retreat around a wide lily pond full of pink and white water lilies, a wooden deck with a pavilion, stepping stones across the water and flowering shrubs, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 30,
        "title": "Waterfall cliffside homestead",
        "rec": false,
        "done": false,
        "scene": "a homestead on a cliff ledge beside a tall waterfall, a wooden house with a balcony over the falls, a vegetable terrace, a rope lift and a pool at the bottom",
        "day": "a homestead on a cliff ledge beside a tall waterfall, a wooden house with a balcony over the falls, a vegetable terrace, a rope lift and a pool at the bottom, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      }
    ]
  },
  {
    "name": "Seasonal environments",
    "scenes": [
      {
        "n": 31,
        "title": "Spring blossom village",
        "rec": true,
        "done": false,
        "scene": "a village in spring with blossoming fruit trees in pink and white, fresh green grass, tulips and daffodils in the gardens, cottages with open shutters and a little stream",
        "day": "a village in spring with blossoming fruit trees in pink and white, fresh green grass, tulips and daffodils in the gardens, cottages with open shutters and a little stream, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 32,
        "title": "Summer forest paradise",
        "rec": false,
        "done": false,
        "scene": "a summer forest in full green with tall grass and wildflowers, a sunny swimming pond, a treehouse, a rope swing, a picnic area and a small wooden cabin",
        "day": "a summer forest in full green with tall grass and wildflowers, a sunny swimming pond, a treehouse, a rope swing, a picnic area and a small wooden cabin, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 33,
        "title": "Golden autumn countryside",
        "rec": false,
        "done": false,
        "scene": "golden autumn countryside with harvested fields, haystacks, orchards with red apples, pumpkins by a farmhouse, trees in yellow and orange and leaves along the paths",
        "day": "golden autumn countryside with harvested fields, haystacks, orchards with red apples, pumpkins by a farmhouse, trees in yellow and orange and leaves along the paths, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 34,
        "title": "Snow-covered woodland cabin",
        "rec": false,
        "done": false,
        "scene": "a log cabin deep in a snowy woodland, thick snow on the roof and ground, a frozen stream, a stacked woodpile, footprints along the path and warm light in the windows",
        "day": "a log cabin deep in a snowy woodland, thick snow on the roof and ground, a frozen stream, a stacked woodpile, footprints along the path and warm light in the windows, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 35,
        "title": "Winter frozen lake retreat",
        "rec": false,
        "done": false,
        "scene": "a retreat beside a frozen lake with pale blue ice, a wooden dock locked in the ice, snowy pines, a cosy lodge with a smoking chimney and a sledge by the door",
        "day": "a retreat beside a frozen lake with pale blue ice, a wooden dock locked in the ice, snowy pines, a cosy lodge with a smoking chimney and a sledge by the door, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 36,
        "title": "Pink flower valley",
        "rec": false,
        "done": false,
        "scene": "a valley covered in pink and magenta flowers, a stream winding through it, a small white cottage, a wooden windmill, stone walls between fields and a flowering tree",
        "day": "a valley covered in pink and magenta flowers, a stream winding through it, a small white cottage, a wooden windmill, stone walls between fields and a flowering tree, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 37,
        "title": "Red maple mountain village",
        "rec": false,
        "done": false,
        "scene": "a mountain village of wooden houses on terraces among bright red maple trees, stone stairways between levels, a small shrine, a stream and fallen red leaves",
        "day": "a mountain village of wooden houses on terraces among bright red maple trees, stone stairways between levels, a small shrine, a stream and fallen red leaves, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 38,
        "title": "Lavender summer meadow",
        "rec": false,
        "done": false,
        "scene": "rows of purple lavender in a summer meadow, a stone farmhouse with blue shutters, beehives, a gravel road, a small olive grove and bundles of lavender drying on a cart",
        "day": "rows of purple lavender in a summer meadow, a stone farmhouse with blue shutters, beehives, a gravel road, a small olive grove and bundles of lavender drying on a cart, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 39,
        "title": "Golden wheat countryside",
        "rec": false,
        "done": false,
        "scene": "golden wheat fields in neat patches, a red barn and a farmhouse, a windmill, a dirt road with a cart, haystacks, fences and a line of trees along a stream",
        "day": "golden wheat fields in neat patches, a red barn and a farmhouse, a windmill, a dirt road with a cart, haystacks, fences and a line of trees along a stream, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 40,
        "title": "Frost-covered pine forest",
        "rec": false,
        "done": false,
        "scene": "a pine forest covered in white frost, frozen ferns and crystal-like ice on branches, a small hunter's hut, a frozen pond, stone paths and a little campfire ring",
        "day": "a pine forest covered in white frost, frozen ferns and crystal-like ice on branches, a small hunter's hut, a frozen pond, stone paths and a little campfire ring, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      }
    ]
  },
  {
    "name": "Magical fantasy worlds",
    "scenes": [
      {
        "n": 41,
        "title": "Ancient elven forest village",
        "rec": true,
        "done": false,
        "scene": "an elven village among giant silver-barked trees, elegant curved wooden houses on platforms joined by walkways, white stone paths, glowing flowers and a crystal-clear stream",
        "day": "an elven village among giant silver-barked trees, elegant curved wooden houses on platforms joined by walkways, white stone paths, glowing flowers and a crystal-clear stream, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 42,
        "title": "Celestial mountain sanctuary",
        "rec": false,
        "done": false,
        "scene": "a sanctuary on a high mountain plateau with white marble terraces, a temple with golden roofs, star patterns set into the stone floors, pine trees and a sea of clouds far below",
        "day": "a sanctuary on a high mountain plateau with white marble terraces, a temple with golden roofs, star patterns set into the stone floors, pine trees and a sea of clouds far below, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 43,
        "title": "Crystal forest settlement",
        "rec": false,
        "done": false,
        "scene": "a settlement in a forest of huge pale blue and violet crystals growing from the ground, small stone houses, paths between the crystals and pools that reflect their colours",
        "day": "a settlement in a forest of huge pale blue and violet crystals growing from the ground, small stone houses, paths between the crystals and pools that reflect their colours, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 44,
        "title": "Floating garden islands",
        "rec": false,
        "done": false,
        "scene": "garden islands floating over a sea of white clouds far below, each with flowers, trees and a small pavilion, waterfalls spilling off the edges and bridges between them",
        "day": "garden islands floating over a sea of white clouds far below, each with flowers, trees and a small pavilion, waterfalls spilling off the edges and bridges between them, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 45,
        "title": "Enchanted blue forest",
        "rec": false,
        "done": false,
        "scene": "a forest with blue and teal leaves and silver trunks, softly glowing blue flowers, a winding path of pale stones, a small round cottage and a clear blue stream",
        "day": "a forest with blue and teal leaves and silver trunks, softly glowing blue flowers, a winding path of pale stones, a small round cottage and a clear blue stream, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 46,
        "title": "Golden sacred tree valley",
        "rec": false,
        "done": false,
        "scene": "a valley around a sacred tree with golden leaves, a ring of stone pillars, small shrines, a golden-leaf carpet on the grass and a stream with stepping stones",
        "day": "a valley around a sacred tree with golden leaves, a ring of stone pillars, small shrines, a golden-leaf carpet on the grass and a stream with stepping stones, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 47,
        "title": "Magical flower kingdom",
        "rec": false,
        "done": false,
        "scene": "a kingdom of giant flowers taller than the houses, small cottages under huge petals, paths of coloured stones, a castle with flower-shaped towers and bright gardens",
        "day": "a kingdom of giant flowers taller than the houses, small cottages under huge petals, paths of coloured stones, a castle with flower-shaped towers and bright gardens, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 48,
        "title": "Moonlit fantasy garden",
        "rec": false,
        "done": false,
        "scene": "a fantasy garden made for the night, silver-white flowers, stone paths with lanterns, a reflecting pool, a white gazebo and climbing vines with pale blossoms",
        "day": "a fantasy garden made for the night, silver-white flowers, stone paths with lanterns, a reflecting pool, a white gazebo and climbing vines with pale blossoms, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 49,
        "title": "Ancient druid sanctuary",
        "rec": false,
        "done": false,
        "scene": "a druid sanctuary in an oak forest with a circle of standing stones, a stone altar, mossy roots, a small wooden hut, herb gardens and carved wooden totems",
        "day": "a druid sanctuary in an oak forest with a circle of standing stones, a stone altar, mossy roots, a small wooden hut, herb gardens and carved wooden totems, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 50,
        "title": "Ethereal waterfall paradise",
        "rec": false,
        "done": false,
        "scene": "a paradise of many small waterfalls flowing between mossy terraces, turquoise pools, white flowers, a delicate pavilion over the water and soft mist on the pools",
        "day": "a paradise of many small waterfalls flowing between mossy terraces, turquoise pools, white flowers, a delicate pavilion over the water and soft mist on the pools, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      }
    ]
  },
  {
    "name": "Mountain and wilderness",
    "scenes": [
      {
        "n": 51,
        "title": "Alpine mountain cabin",
        "rec": true,
        "done": false,
        "scene": "a wooden cabin on an alpine slope with rocky outcrops, a small stone fence, wildflowers in the grass, a stream with a little footbridge and pine trees around it",
        "day": "a wooden cabin on an alpine slope with rocky outcrops, a small stone fence, wildflowers in the grass, a stream with a little footbridge and pine trees around it, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 52,
        "title": "Hidden mountain monastery",
        "rec": false,
        "done": false,
        "scene": "a monastery hidden between mountain cliffs, stone buildings with dark tiled roofs on terraces, prayer flags, steep stone stairs, a bell tower and small gardens",
        "day": "a monastery hidden between mountain cliffs, stone buildings with dark tiled roofs on terraces, prayer flags, steep stone stairs, a bell tower and small gardens, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 53,
        "title": "Mountain lake village",
        "rec": false,
        "done": false,
        "scene": "a village on the shore of a deep blue mountain lake, wooden houses on stilts, a long pier with boats, rocky banks, pine trees and a stone path along the water",
        "day": "a village on the shore of a deep blue mountain lake, wooden houses on stilts, a long pier with boats, rocky banks, pine trees and a stone path along the water, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 54,
        "title": "Cliffside forest retreat",
        "rec": false,
        "done": false,
        "scene": "a forest retreat built on the edge of a cliff, a wooden house with a terrace, rope railings, a narrow stair path, pines growing from the rocks and a stream falling over the edge",
        "day": "a forest retreat built on the edge of a cliff, a wooden house with a terrace, rope railings, a narrow stair path, pines growing from the rocks and a stream falling over the edge, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 55,
        "title": "Pine forest wilderness",
        "rec": false,
        "done": false,
        "scene": "a wild pine forest with a small clearing, a canvas tent, a campfire ring with logs, a fallen tree, a rocky stream and ferns and mushrooms on the forest floor",
        "day": "a wild pine forest with a small clearing, a canvas tent, a campfire ring with logs, a fallen tree, a rocky stream and ferns and mushrooms on the forest floor, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 56,
        "title": "Mountain river homestead",
        "rec": false,
        "done": false,
        "scene": "a homestead beside a wide mountain river, a log house, a fenced pasture with a barn, a wooden bridge, a fishing dock and rocky banks with pine trees",
        "day": "a homestead beside a wide mountain river, a log house, a fenced pasture with a barn, a wooden bridge, a fishing dock and rocky banks with pine trees, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 57,
        "title": "Misty valley settlement",
        "rec": false,
        "done": false,
        "scene": "a settlement in a green valley with soft mist lying low between the houses, stone cottages, terraced fields, a winding river, a stone bridge and tall trees",
        "day": "a settlement in a green valley with soft mist lying low between the houses, stone cottages, terraced fields, a winding river, a stone bridge and tall trees, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 58,
        "title": "Highland flower meadow",
        "rec": false,
        "done": false,
        "scene": "a highland meadow covered in heather and wildflowers, grey rocks and boulders, a small stone shepherd's hut, a dry stone wall and a clear stream winding through",
        "day": "a highland meadow covered in heather and wildflowers, grey rocks and boulders, a small stone shepherd's hut, a dry stone wall and a clear stream winding through, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 59,
        "title": "Rocky waterfall sanctuary",
        "rec": false,
        "done": false,
        "scene": "a sanctuary among big grey rocks around a roaring waterfall and its pool, a small stone shrine on a ledge, carved stairs, moss and ferns on the wet rocks",
        "day": "a sanctuary among big grey rocks around a roaring waterfall and its pool, a small stone shrine on a ledge, carved stairs, moss and ferns on the wet rocks, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 60,
        "title": "Remote woodland lodge",
        "rec": false,
        "done": false,
        "scene": "a remote wooden lodge in a dense forest, a wide porch with chairs, a stacked woodpile, a small boathouse on a pond, a dirt track and pines all around",
        "day": "a remote wooden lodge in a dense forest, a wide porch with chairs, a stacked woodpile, a small boathouse on a pond, a dirt track and pines all around, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      }
    ]
  },
  {
    "name": "Gardens and peaceful living",
    "scenes": [
      {
        "n": 61,
        "title": "Japanese Zen garden",
        "rec": true,
        "done": false,
        "scene": "a Japanese zen garden with raked white gravel in patterns, mossy rocks, a koi pond with a wooden bridge, clipped pine trees, stone lanterns and a small tea house",
        "day": "a Japanese zen garden with raked white gravel in patterns, mossy rocks, a koi pond with a wooden bridge, clipped pine trees, stone lanterns and a small tea house, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 62,
        "title": "English cottage garden",
        "rec": false,
        "done": false,
        "scene": "an English cottage garden overflowing with roses, foxgloves and hollyhocks, a stone cottage with a thatched roof, a gravel path, a bench and a white picket fence",
        "day": "an English cottage garden overflowing with roses, foxgloves and hollyhocks, a stone cottage with a thatched roof, a gravel path, a bench and a white picket fence, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 63,
        "title": "Botanical garden sanctuary",
        "rec": false,
        "done": false,
        "scene": "a botanical garden with a large glass greenhouse, themed flower beds, exotic plants, a fountain in the middle, winding paths and wooden benches",
        "day": "a botanical garden with a large glass greenhouse, themed flower beds, exotic plants, a fountain in the middle, winding paths and wooden benches, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 64,
        "title": "Flower-covered countryside estate",
        "rec": false,
        "done": false,
        "scene": "a countryside estate with a stone manor covered in climbing flowers, formal gardens with hedges, a fountain, an orchard, stables and a long tree-lined drive",
        "day": "a countryside estate with a stone manor covered in climbing flowers, formal gardens with hedges, a fountain, an orchard, stables and a long tree-lined drive, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 65,
        "title": "Peaceful orchard homestead",
        "rec": false,
        "done": false,
        "scene": "a homestead surrounded by rows of fruit trees heavy with apples, pears and plums, a wooden farmhouse, baskets of fruit, beehives, a cider press and a small pond",
        "day": "a homestead surrounded by rows of fruit trees heavy with apples, pears and plums, a wooden farmhouse, baskets of fruit, beehives, a cider press and a small pond, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 66,
        "title": "Lavender garden cottage",
        "rec": false,
        "done": false,
        "scene": "a small stone cottage surrounded by lavender beds and rosemary, blue painted shutters, a wooden pergola with vines, a garden table and a gravel path",
        "day": "a small stone cottage surrounded by lavender beds and rosemary, blue painted shutters, a wooden pergola with vines, a garden table and a gravel path, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 67,
        "title": "Sunflower meadow farm",
        "rec": false,
        "done": false,
        "scene": "a farm with tall sunflower fields, a red farmhouse with a porch, a windmill, a vegetable garden, a fenced chicken yard and a dirt road through the fields",
        "day": "a farm with tall sunflower fields, a red farmhouse with a porch, a windmill, a vegetable garden, a fenced chicken yard and a dirt road through the fields, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 68,
        "title": "Traditional tea garden",
        "rec": false,
        "done": false,
        "scene": "a traditional tea plantation on rolling hill terraces, neat rows of green tea bushes, a wooden tea house, baskets of leaves, a stone path and a small pond",
        "day": "a traditional tea plantation on rolling hill terraces, neat rows of green tea bushes, a wooden tea house, baskets of leaves, a stone path and a small pond, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 69,
        "title": "Secret garden courtyard",
        "rec": false,
        "done": false,
        "scene": "a secret courtyard garden enclosed by old ivy-covered stone walls, a hidden wooden door, a small fountain, overgrown flower beds, a stone bench and a climbing rose arch",
        "day": "a secret courtyard garden enclosed by old ivy-covered stone walls, a hidden wooden door, a small fountain, overgrown flower beds, a stone bench and a climbing rose arch, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 70,
        "title": "Forest vegetable farm",
        "rec": false,
        "done": false,
        "scene": "a small vegetable farm in a forest clearing, raised beds full of vegetables, a greenhouse, a scarecrow, a compost heap, a tool shed and a rain barrel",
        "day": "a small vegetable farm in a forest clearing, raised beds full of vegetables, a greenhouse, a scarecrow, a compost heap, a tool shed and a rain barrel, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      }
    ]
  },
  {
    "name": "Unique fantasy architecture",
    "scenes": [
      {
        "n": 71,
        "title": "Treehouse village",
        "rec": true,
        "done": false,
        "scene": "a village of treehouses in giant trees connected by rope bridges and wooden walkways, ladders and spiral stairs, small gardens on platforms and a stream below",
        "day": "a village of treehouses in giant trees connected by rope bridges and wooden walkways, ladders and spiral stairs, small gardens on platforms and a stream below, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 72,
        "title": "Wooden bridge forest settlement",
        "rec": false,
        "done": false,
        "scene": "a forest settlement built over a river with many wooden bridges, houses on stilts, walkways, a central platform with a well and boats tied below",
        "day": "a forest settlement built over a river with many wooden bridges, houses on stilts, walkways, a central platform with a well and boats tied below, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 73,
        "title": "Medieval stone village",
        "rec": false,
        "done": false,
        "scene": "a medieval village of grey stone houses with slate roofs, a stone church, a market square with a fountain, narrow cobbled lanes and a low town wall",
        "day": "a medieval village of grey stone houses with slate roofs, a stone church, a market square with a fountain, narrow cobbled lanes and a low town wall, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 74,
        "title": "Rustic fantasy farming village",
        "rec": false,
        "done": false,
        "scene": "a rustic farming village with round thatched huts, crop fields in colourful patches, a windmill, animal pens, a village well and a dirt road between the farms",
        "day": "a rustic farming village with round thatched huts, crop fields in colourful patches, a windmill, animal pens, a village well and a dirt road between the farms, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 75,
        "title": "Japanese pagoda garden",
        "rec": false,
        "done": false,
        "scene": "a garden around a five-storey red pagoda, a koi pond, stone lanterns, a red arched bridge, cherry trees, clipped shrubs and raked gravel paths",
        "day": "a garden around a five-storey red pagoda, a koi pond, stone lanterns, a red arched bridge, cherry trees, clipped shrubs and raked gravel paths, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 76,
        "title": "European fairytale village",
        "rec": false,
        "done": false,
        "scene": "a fairytale village of colourful half-timbered houses with steep roofs, a small castle tower, a flower-filled square with a fountain, cobbled streets and a stone bridge",
        "day": "a fairytale village of colourful half-timbered houses with steep roofs, a small castle tower, a flower-filled square with a fountain, cobbled streets and a stone bridge, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 77,
        "title": "Ancient temple in the forest",
        "rec": false,
        "done": false,
        "scene": "an ancient stone temple half swallowed by the forest, broken columns, carved stairs, roots growing over the walls, a mossy courtyard and a pool in front",
        "day": "an ancient stone temple half swallowed by the forest, broken columns, carved stairs, roots growing over the walls, a mossy courtyard and a pool in front, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 78,
        "title": "Lakeside windmill village",
        "rec": false,
        "done": false,
        "scene": "a village beside a calm lake with several wooden windmills, little houses with flower boxes, a harbour with boats, tulip fields and canals",
        "day": "a village beside a calm lake with several wooden windmills, little houses with flower boxes, a harbour with boats, tulip fields and canals, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 79,
        "title": "Forest castle garden",
        "rec": false,
        "done": false,
        "scene": "a small stone castle in the middle of a forest with towers and a moat, formal gardens with hedges and fountains inside the walls, a drawbridge and a forest road",
        "day": "a small stone castle in the middle of a forest with towers and a moat, formal gardens with hedges and fountains inside the walls, a drawbridge and a forest road, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 80,
        "title": "Mountain shrine settlement",
        "rec": false,
        "done": false,
        "scene": "a settlement on mountain terraces around a shrine with red torii gates, stone stairs climbing between levels, wooden houses, pine trees and a stream",
        "day": "a settlement on mountain terraces around a shrine with red torii gates, stone stairs climbing between levels, wooden houses, pine trees and a stream, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      }
    ]
  },
  {
    "name": "Atmospheric landscapes",
    "scenes": [
      {
        "n": 81,
        "title": "Misty emerald valley",
        "rec": false,
        "done": false,
        "scene": "an emerald green valley with soft mist lying in the low parts, a winding river, a small stone cottage, a wooden bridge, fields and clumps of trees",
        "day": "an emerald green valley with soft mist lying in the low parts, a winding river, a small stone cottage, a wooden bridge, fields and clumps of trees, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 82,
        "title": "Golden sunlight forest clearing",
        "rec": false,
        "done": false,
        "scene": "a forest clearing with tall trees letting sunbeams onto golden grass, a small cottage, a wooden fence, a woodpile, wildflowers and a mossy path",
        "day": "a forest clearing with tall trees letting sunbeams onto golden grass, a small cottage, a wooden fence, a woodpile, wildflowers and a mossy path, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 83,
        "title": "Pastel countryside paradise",
        "rec": false,
        "done": false,
        "scene": "a pastel countryside of soft pink, mint and lavender fields, a white farmhouse, pastel-coloured trees, a winding path, a small pond and a little windmill",
        "day": "a pastel countryside of soft pink, mint and lavender fields, a white farmhouse, pastel-coloured trees, a winding path, a small pond and a little windmill, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 84,
        "title": "Deep green enchanted woodland",
        "rec": false,
        "done": false,
        "scene": "a deep green woodland with very old dark trees, thick moss and ferns, a narrow path, a ruined stone tower, a quiet dark pond and mushrooms on the logs",
        "day": "a deep green woodland with very old dark trees, thick moss and ferns, a narrow path, a ruined stone tower, a quiet dark pond and mushrooms on the logs, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 85,
        "title": "Blue mountain lake retreat",
        "rec": false,
        "done": false,
        "scene": "a retreat on the shore of a deep blue mountain lake, a wooden lodge with a deck, a dock with a canoe, grey rocks along the water and dark green pines",
        "day": "a retreat on the shore of a deep blue mountain lake, a wooden lodge with a deck, a dock with a canoe, grey rocks along the water and dark green pines, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 86,
        "title": "Vibrant tropical island garden",
        "rec": false,
        "done": false,
        "scene": "a tropical island garden with palm trees, bright flowers, a thatched bungalow, a white sand beach, turquoise shallow water, a wooden pier and a hammock",
        "day": "a tropical island garden with palm trees, bright flowers, a thatched bungalow, a white sand beach, turquoise shallow water, a wooden pier and a hammock, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 87,
        "title": "Wildflower-covered valley",
        "rec": false,
        "done": false,
        "scene": "a valley covered in wildflowers of every colour, a clear stream winding through, a small farmhouse, stone walls, grazing fields and a few lone trees",
        "day": "a valley covered in wildflowers of every colour, a clear stream winding through, a small farmhouse, stone walls, grazing fields and a few lone trees, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 88,
        "title": "Peaceful riverside forest",
        "rec": false,
        "done": false,
        "scene": "a quiet forest along a gently flowing river, a small wooden house on the bank, a fishing dock, willows over the water, stepping stones and reeds",
        "day": "a quiet forest along a gently flowing river, a small wooden house on the bank, a fishing dock, willows over the water, stepping stones and reeds, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 89,
        "title": "Sunlit autumn woodland",
        "rec": false,
        "done": false,
        "scene": "an autumn woodland in warm sunlight with golden and red trees, leaves covering the ground, a log cabin, a stone path, a stream and stacks of firewood",
        "day": "an autumn woodland in warm sunlight with golden and red trees, leaves covering the ground, a log cabin, a stone path, a stream and stacks of firewood, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 90,
        "title": "Dreamy spring mountain landscape",
        "rec": false,
        "done": false,
        "scene": "a spring mountainside with blossoming trees, fresh green terraces, small stone houses, a stream with little waterfalls, wildflowers and winding paths",
        "day": "a spring mountainside with blossoming trees, fresh green terraces, small stone houses, a stream with little waterfalls, wildflowers and winding paths, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      }
    ]
  },
  {
    "name": "Distinctive fantasy settings",
    "scenes": [
      {
        "n": 91,
        "title": "Giant mushroom forest village",
        "rec": false,
        "done": false,
        "scene": "a village in a forest of giant glowing mushrooms as tall as trees, small houses at their bases, spiral stairs up the stalks, mossy paths and small ponds",
        "day": "a village in a forest of giant glowing mushrooms as tall as trees, small houses at their bases, spiral stairs up the stalks, mossy paths and small ponds, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 92,
        "title": "Ancient ruins reclaimed by nature",
        "rec": false,
        "done": false,
        "scene": "ancient stone ruins reclaimed by nature, broken walls and arches covered in vines, trees growing through the floors, a sunken courtyard pool and flowers between the stones",
        "day": "ancient stone ruins reclaimed by nature, broken walls and arches covered in vines, trees growing through the floors, a sunken courtyard pool and flowers between the stones, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 93,
        "title": "Crystal waterfall garden",
        "rec": false,
        "done": false,
        "scene": "a garden where waterfalls pour over glittering crystal rocks, clear pools, white and blue flowers, a small pavilion, stone paths and crystals along the streams",
        "day": "a garden where waterfalls pour over glittering crystal rocks, clear pools, white and blue flowers, a small pavilion, stone paths and crystals along the streams, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 94,
        "title": "Floating forest sanctuary",
        "rec": false,
        "done": false,
        "scene": "small forest islands floating above a sea of white clouds far below, linked by wooden bridges, a little shrine on each island and waterfalls falling from the edges",
        "day": "small forest islands floating above a sea of white clouds far below, linked by wooden bridges, a little shrine on each island and waterfalls falling from the edges, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 95,
        "title": "Hidden valley of giant flowers",
        "rec": false,
        "done": false,
        "scene": "a hidden valley where flowers grow taller than trees, huge colourful petals, tiny cottages at their stems, a winding stream and paths of flat stones",
        "day": "a hidden valley where flowers grow taller than trees, huge colourful petals, tiny cottages at their stems, a winding stream and paths of flat stones, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 96,
        "title": "Bioluminescent forest landscape",
        "rec": false,
        "done": false,
        "scene": "a forest of glowing plants with blue, teal and violet bioluminescent leaves and mushrooms, glowing water in a stream, a small cottage and a stone path",
        "day": "a forest of glowing plants with blue, teal and violet bioluminescent leaves and mushrooms, glowing water in a stream, a small cottage and a stone path, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 97,
        "title": "Ancient world tree settlement",
        "rec": true,
        "done": false,
        "scene": "a settlement around the roots of an enormous world tree, houses carved into the giant roots, wooden platforms, a river flowing between the roots and glowing lanterns",
        "day": "a settlement around the roots of an enormous world tree, houses carved into the giant roots, wooden platforms, a river flowing between the roots and glowing lanterns, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 98,
        "title": "Fantasy island homestead",
        "rec": false,
        "done": false,
        "scene": "a small island homestead in a turquoise sea, a cottage with a garden, a lighthouse, a wooden dock with a sailing boat, palm trees, rocks and a sandy cove",
        "day": "a small island homestead in a turquoise sea, a cottage with a garden, a lighthouse, a wooden dock with a sailing boat, palm trees, rocks and a sandy cove, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 99,
        "title": "Celestial floating garden",
        "rec": false,
        "done": false,
        "scene": "a garden on white marble platforms floating above a sea of soft clouds far below, star-shaped flower beds, fountains, crystal trees and golden bridges between them",
        "day": "a garden on white marble platforms floating above a sea of soft clouds far below, star-shaped flower beds, fountains, crystal trees and golden bridges between them, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 100,
        "title": "Perfect secluded fantasy sanctuary",
        "rec": false,
        "done": false,
        "scene": "a secluded sanctuary in a green valley ringed by cliffs, a cosy cottage, a waterfall into a clear pond, gardens, an orchard, a small shrine and winding stone paths",
        "day": "a secluded sanctuary in a green valley ringed by cliffs, a cosy cottage, a waterfall into a clear pond, gardens, an orchard, a small shrine and winding stone paths, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      }
    ]
  },
  {
    "name": "Cyberpunk and neon",
    "scenes": [
      {
        "n": 101,
        "title": "Neon alley",
        "rec": true,
        "done": false,
        "scene": "a narrow back alley between tall concrete buildings, pink and cyan neon sign boards, cracked asphalt, air vents, tangled cables overhead, a small ramen stall with paper lanterns and a drainage canal along one side",
        "day": "a narrow back alley between tall concrete buildings, pink and cyan neon sign boards, cracked asphalt, air vents, tangled cables overhead, a small ramen stall with paper lanterns and a drainage canal along one side, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 102,
        "title": "Canal market district",
        "rec": true,
        "done": true,
        "scene": "a city canal lined with stacked shop fronts, big billboard screens, small moored boats, a metal footbridge, crates and vending machines along the edge",
        "day": "a city canal lined with stacked shop fronts, big billboard screens, small moored boats, a metal footbridge, crates and vending machines along the edge, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 103,
        "title": "Rooftop garden hideout",
        "rec": false,
        "done": false,
        "scene": "a city rooftop with a small hydroponic garden, a water tank, solar panels, string lights, a satellite dish and a small square pool, with neon sign boards on the buildings around it",
        "day": "a city rooftop with a small hydroponic garden, a water tank, solar panels, string lights, a satellite dish and a small square pool, with neon sign boards on the buildings around it, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 104,
        "title": "Night market crossroads",
        "rec": false,
        "done": false,
        "scene": "a street crossing full of food stalls under colourful awnings, kanji sign boards, tiled pavement, a round fountain in the middle and stacks of crates",
        "day": "a street crossing full of food stalls under colourful awnings, kanji sign boards, tiled pavement, a round fountain in the middle and stacks of crates, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 105,
        "title": "Overgrown megacity ruin",
        "rec": false,
        "done": false,
        "scene": "broken skyscraper rooftops reclaimed by vines and trees, a still lake in a collapsed plaza, old neon sign frames and rusted drones half buried in moss",
        "day": "broken skyscraper rooftops reclaimed by vines and trees, a still lake in a collapsed plaza, old neon sign frames and rusted drones half buried in moss, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 106,
        "title": "Harbour container yard",
        "rec": false,
        "done": false,
        "scene": "a dockside yard of stacked shipping containers in bright colours, cranes, painted lane markings and dark harbour water along the dock edge",
        "day": "a dockside yard of stacked shipping containers in bright colours, cranes, painted lane markings and dark harbour water along the dock edge, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 107,
        "title": "Shrine in the city",
        "rec": false,
        "done": false,
        "scene": "a small shrine squeezed between neon towers, a red torii gate, a stone lantern, a koi pond and a cherry tree beside a vending machine",
        "day": "a small shrine squeezed between neon towers, a red torii gate, a stone lantern, a koi pond and a cherry tree beside a vending machine, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 108,
        "title": "Server farm courtyard",
        "rec": false,
        "done": false,
        "scene": "an open courtyard of server racks, cooling water channels, thick cable trays, metal walkways and air vents",
        "day": "an open courtyard of server racks, cooling water channels, thick cable trays, metal walkways and air vents, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 109,
        "title": "Hacker's apartment block",
        "rec": false,
        "done": false,
        "scene": "the top of a crowded apartment block with balconies full of plants, laundry lines, air conditioners, satellite dishes and a small rooftop water tank",
        "day": "the top of a crowded apartment block with balconies full of plants, laundry lines, air conditioners, satellite dishes and a small rooftop water tank, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      },
      {
        "n": 110,
        "title": "Neon pier boardwalk",
        "rec": false,
        "done": false,
        "scene": "a wooden pier over dark sea water with arcade booths, neon sign boards, the base of a small ferris wheel and benches along the rail",
        "day": "a wooden pier over dark sea water with arcade booths, neon sign boards, the base of a small ferris wheel and benches along the rail, seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible, at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water. wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark."
      }
    ]
  }
]
