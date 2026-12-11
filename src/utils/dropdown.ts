type Placement = {
  /** Open above the trigger instead of below it. */
  above: boolean;
  /** Anchor to the trigger's right edge instead of its left. */
  alignRight: boolean;
  maxHeight: number;
};

type Box = { left: number; right: number; top: number; bottom: number };
type Viewport = { width: number; height: number };

const ITEM_HEIGHT = 34;
const MAX_LIST_HEIGHT = 320;
const EDGE = 8;

/**
 * Where a dropdown list goes: below the trigger when it fits, above when that
 * leaves more room, never taller than the space it has. Triggers in the right
 * half of the window anchor to their right edge so the list stays on screen.
 */
const placeList = (trigger: Box, viewport: Viewport, itemCount: number): Placement => {
  const below = viewport.height - trigger.bottom - EDGE;
  const above = trigger.top - EDGE;
  const wanted = Math.min(MAX_LIST_HEIGHT, itemCount * ITEM_HEIGHT + 8);
  const openAbove = below < wanted && above > below;
  const room = openAbove ? above : below;

  return {
    above: openAbove,
    alignRight: trigger.left > viewport.width / 2,
    maxHeight: Math.max(ITEM_HEIGHT + 8, Math.min(MAX_LIST_HEIGHT, room - 4)),
  };
};

/**
 * The next option whose label starts with what was typed, searching on from
 * `from` and wrapping around. Typing the same letter again cycles through the
 * options that start with it. -1 when nothing matches.
 */
const findByPrefix = (labels: string[], typed: string, from: number): number => {
  if (typed === '' || labels.length === 0) {
    return -1;
  }

  const wanted = typed.toLocaleLowerCase();
  const repeated = [...wanted].every(letter => letter === wanted[0]);
  const prefix = repeated ? (wanted[0] ?? '') : wanted;
  const start = repeated ? from + 1 : from;

  for (let step = 0; step < labels.length; step += 1) {
    const index = (start + step + labels.length) % labels.length;
    if ((labels[index] ?? '').toLocaleLowerCase().startsWith(prefix)) {
      return index;
    }
  }
  return -1;
};

export type { Box, Placement, Viewport };
export { findByPrefix, ITEM_HEIGHT, placeList };
