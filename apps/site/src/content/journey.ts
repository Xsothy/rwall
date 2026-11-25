import type { JourneyEntry } from './types'

// Trials and fixes: old experiments from the mask-test folder, oldest first.
// What went wrong and what fixed it comes from the RWall README and the changelogs;
// where neither explains a problem, the text only describes what the media shows.
// Media lives in public/media/journey/ (sizes below are the real encoded sizes).

const M = '/media/journey'

export const journey: JourneyEntry[] = [
  {
    slug: 'video-wallpapers',
    title: 'Swaying with video clips',
    version: '0.7.0',
    tried: [
      'RWall 0.5.0 added video wallpapers: use your own mp4/mov/wmv clips (looping forever) for swaying animations, with the effects and weather still playing on top.',
      '0.5.1 fixed changing pictures/videos (it got stuck after the first change) and made videos loop with no black flash.',
    ],
    problem: [
      'The 0.5.0 notes say it plainly: video wallpapers were "(Very Very Slow)".',
    ],
    fix: [
      'In 0.7.0 the picture itself comes alive instead: a mask says where the water, waterfalls, trees and bushes are, and the engine moves just those parts of the still picture.',
    ],
    media: [],
  },
  {
    slug: 'first-masks',
    title: 'The first masks were soft blobs',
    version: '0.7.0',
    tried: [
      'The first experiments marked where water and trees are as soft patches laid over the picture: one mask for the ponds and waterfall, one for the trees.',
    ],
    problem: [
      'The tree patches did not follow the tree crowns. They covered parts of the ponds, the grass and the stone steps, and left parts of real crowns uncovered.',
      'In the test clip, the moving areas are these blob shapes, not the trees.',
    ],
    fix: [
      'A flat colour mask with sharp edges that matches the picture: red = water, cyan = waterfalls, green = trees, blue = bushes, black = still. Only pure colours count.',
      'It can be painted over the Day picture in any paint program, or made by ChatGPT from the ready prompt in Settings → Pictures.',
    ],
    media: [
      {
        kind: 'image',
        src: `${M}/first-tree-mask.webp`,
        alt: 'The scene darkened, with soft cyan blobs over it marking where trees should move. The blobs spill over a pond and the stone steps.',
        caption: 'An early tree mask (cyan) laid over the picture.',
        width: 1280,
        height: 720,
      },
      {
        kind: 'image',
        src: `${M}/first-water-mask.webp`,
        alt: 'The scene darkened, with the two ponds and the waterfall area filled in cyan.',
        caption: 'An early water mask (cyan) laid over the picture.',
        width: 1280,
        height: 720,
      },
      {
        kind: 'video',
        src: `${M}/first-mask-sway.mp4`,
        poster: `${M}/first-mask-sway.webp`,
        alt: 'The cottage scene moving with the early tree mask.',
        caption: 'A test run with the early mask: the movement follows the blob shapes.',
        width: 1280,
        height: 720,
      },
    ],
  },
  {
    slug: 'trees-and-bushes',
    title: 'Trees and bushes in one colour',
    version: '0.7.0',
    tried: [
      'A mask for the Retro scene with every plant painted the same green, from big tree crowns down to small plants.',
    ],
    problem: [
      'With one colour for all of them, a small bush could not be told apart from a big tree.',
    ],
    fix: [
      'The mask got a separate colour for bushes: green = tree crowns, blue = bushes.',
      'Big green crowns move like oaks; small ones and blue areas move like bushes, with smaller clumps and a quicker spring.',
      'The Retro scene now comes with its mask, so it moves right away.',
    ],
    media: [
      {
        kind: 'image',
        src: `${M}/mask-trees-only.webp`,
        alt: 'A colour mask of the Retro scene: two red ponds, a cyan waterfall, and every tree and small plant in the same bright green on black.',
        caption: 'Before: trees and small plants all green.',
        width: 1280,
        height: 720,
      },
      {
        kind: 'image',
        src: `${M}/mask-trees-bushes.webp`,
        alt: 'The same mask with tree crowns in green and the bushes in blue.',
        caption: 'After: tree crowns green, bushes blue.',
        width: 1280,
        height: 720,
      },
    ],
  },
  {
    slug: 'leaf-clumps',
    title: 'Leaf clumps that moved in jerks',
    version: '0.7.0',
    tried: [
      "The tree sway follows SpriteCook's pixel-art articles. When the scene loads, every crown is cut into leaf clumps along the picture's own shading: bright spots are clump centres, and the darker lines between them are the borders. Each clump then moves as a cut-out.",
      '`rwall.exe --clumps cut.png` saves a picture with every clump in its own colour (pale = bush, grey = stays still), to check how a mask was cut.',
    ],
    problem: [
      'The article poses the clumps 10 times a second by whole art pixels. At wallpaper size that looked choppy.',
      'In the first clip below the leaves change only every third frame.',
    ],
    fix: [
      'Clumps are now posed every frame, in half-art-pixel steps.',
    ],
    media: [
      {
        kind: 'image',
        src: `${M}/clumps-cut.webp`,
        alt: 'The tree crowns of the Retro scene cut into patches of bright random colours on black; small plants are grey.',
        caption: 'How the crowns were cut into clumps (grey = stays still).',
        width: 1280,
        height: 720,
      },
      {
        kind: 'image',
        src: `${M}/clumps-cut-bushes.webp`,
        alt: 'A later cut of the same scene: big crowns in bright colours and many small pale-coloured bushes.',
        caption: 'A later cut, with bushes in pale colours.',
        width: 959,
        height: 540,
      },
      {
        kind: 'video',
        src: `${M}/clumps-choppy.mp4`,
        poster: `${M}/clumps-choppy.webp`,
        alt: 'Close-up of trees in the Retro scene swaying in steps.',
        caption: 'Posed 10 times a second: the leaves jump.',
        width: 960,
        height: 540,
      },
      {
        kind: 'video',
        src: `${M}/clumps-smooth.mp4`,
        poster: `${M}/clumps-smooth.webp`,
        alt: 'The same trees in a later recording, moving smoothly.',
        caption: 'A later recording, posed every frame.',
        width: 960,
        height: 540,
      },
    ],
  },
  {
    slug: 'dark-cracks',
    title: 'Dark cracks in the canopy',
    tried: [
      'Moving each leaf clump as a cut-out.',
    ],
    problem: [
      'Where a clump moved away, a thin dark line opened in the bright canopy (left side of the clip).',
    ],
    fix: [
      'Where a clump moves off, the gap now shows what lay just behind it: the leaves next to it, or the background at the outline. So the canopy never opens a dark crack (right side).',
    ],
    media: [
      {
        kind: 'video',
        src: `${M}/cracks-before-after.mp4`,
        poster: `${M}/cracks-before-after.webp`,
        alt: 'Side by side close-ups of a bright tree crown. On the left, thin dark lines appear between the leaf clumps; on the right the crown stays whole.',
        caption: 'Left: before, with dark cracks. Right: after.',
        width: 1280,
        height: 518,
      },
    ],
  },
  {
    slug: 'small-trees',
    title: 'Small trees thrown about',
    version: '0.7.0',
    tried: [
      'Every tree swaying by the same rule, whatever its size.',
    ],
    problem: [
      'The small trees moved as much as the big ones, so they looked thrown about (left side of the clip).',
    ],
    fix: [
      "Big trees (about 40 art px across and more) sway the article's full amount. Smaller trees and bushes are stiffer for their size and sway less than in proportion (a tree half as wide about a third as far), so a bush nods gently in a gust.",
      'Green patches too small to be a bush (grass tufts, crops, flowers) stay still on their own.',
    ],
    media: [
      {
        kind: 'video',
        src: `${M}/sway-size-before-after.mp4`,
        poster: `${M}/sway-size-before-after.webp`,
        alt: 'Side by side clips of two small trees by the stone steps. The trees on the left move more than the ones on the right.',
        caption: 'Left: before. Right: smaller trees stiffer.',
        width: 1280,
        height: 456,
      },
    ],
  },
  {
    slug: 'rain-on-the-ponds',
    title: 'From rain on glass to rings on the ponds',
    version: '0.7.0',
    tried: [
      'Rain and storm used a wavy "rain on glass" distortion over the whole picture. 0.5.0 added a Rain distortion slider to tone it down or turn it off.',
    ],
    problem: [
      'The rain was a wave over the whole picture rather than something in the scene; the only control was a slider to tone it down or turn it off.',
    ],
    fix: [
      '0.7.0: no more wavy "rain on glass" distortion; the rain shows on the ponds instead.',
      'Raindrops ring out on the ponds: a splash pixel growing into flat rings up to 11 × 5 art px that break into dots as they fade, about half a second each. How many follows how hard it rains.',
    ],
    media: [
      {
        kind: 'video',
        src: `${M}/rain-rings.mp4`,
        poster: `${M}/rain-rings.webp`,
        alt: 'Close-up of a pond in the rain, with small dotted rings appearing and fading on the water.',
        caption: 'Raindrop rings on a pond.',
        width: 1280,
        height: 720,
      },
    ],
  },
]
