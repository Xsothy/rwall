// Prompts for "Make a theme" on /themes. Dawn, Dusk and Night use the same wording as rwall
// Settings (crates/desktop/src/doc.rs: TIMES and prompt_for), and MASK is the mask prompt from
// apps/settings/src/lib/Pictures.svelte. Change them there and here together.
// STYLE adds "no characters, no particles" to match the Day prompts in content/sceneIdeas.ts.

const TIMES = {
  dawn: 'at sunrise: low warm sunlight from the side with a soft pink, peach and gold tint, long gentle shadows, a little morning mist over the ground and water',
  dusk: 'at sunset: deep golden-orange light fading into a purple dusk, long warm shadows, the first windows and lanterns starting to glow',
  night: 'at night: cool soft blue moonlight with gentle moon shadows, every window and lantern glowing warm yellow, soft reflections on the water',
} as const

const STYLE = 'wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no characters, no particles, no text, no watermark'

/** Dawn, Dusk or Night: the same scene as the attached Day picture, with only the light changed. */
export function timePrompt(scene: string, time: keyof typeof TIMES): string {
  return `The exact same scene as the reference image — ${scene} — ${TIMES[time]}. Keep the same top-down camera angle, composition and every object in exactly the same place, still with no sky or horizon; change only the light and colours. ${STYLE}.`
}

export const MASK_PROMPT = `Make a segmentation mask of the attached picture for an animated wallpaper. Output exactly the same size, framing and composition as the attached picture, so the mask lines up with it pixel for pixel. Use only five flat colours, no other colours at all:
- Pure red #FF0000: every area of open water that should ripple: ponds, lakes, rivers, the sea, puddles. Leave lily pads, rocks, reeds, boats and bridges in the water black.
- Pure cyan #00FFFF: waterfalls and falling water, from the lip where it pours over down to the splash at the bottom.
- Pure green #00FF00: the leafy crowns of trees that should sway in the wind, each whole crown right up to its outer edge. Leaves only: not trunks, not branches.
- Pure blue #0000FF: bushes, shrubs and hedges that should sway gently.
- Pure black #000000: everything else: sky, clouds, ground, grass, lawns, weeds, flowers, crops and garden beds, paths, stairs, buildings, roofs, fences, rocks, tree trunks, people, animals, mountains.
Flat solid shapes with clean edges. No shading, no gradients, no outlines, no texture, no text, no glow, no anti-aliasing halos. Do not redraw or change the scene; only colour its areas.`
