import type { Cabinet, CabinetBox, LeafSegment, Segment } from "./model";

export interface Rect {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface LeafLayout extends Rect {
  id: string;
  content: LeafSegment["content"];
  count: number;
  front: boolean;
  drawerSystem: LeafSegment["drawerSystem"];
  drawerSideHeight: string;
  drawerRunnerLengthMm: number;
}

export interface Divider extends Rect {
  id: string;
}

export interface SplitLayout extends Rect {
  id: string;
}

export interface BoxLayout {
  leaves: LeafLayout[];
  dividers: Divider[];
  splits: SplitLayout[];
}

export interface BoxPlacement {
  box: CabinetBox;
  x: number;
  y: number;
  layout: BoxLayout;
}

export interface Arrangement {
  placements: BoxPlacement[];
  leftFillerMm: number;
  rightFillerMm: number;
  topFillerMm: number;
  plinthHeightMm: number;
  bodyWidth: number;
  totalWidth: number;
  bodyHeight: number;
  totalHeight: number;
  layoutWidth: number;
}

export function calculateLayout(box: CabinetBox): BoxLayout {
  const leaves: LeafLayout[] = [];
  const dividers: Divider[] = [];
  const splits: SplitLayout[] = [];
  const thickness = box.panelThickness;
  const visit = (segment: Segment, rect: Rect): void => {
    if (segment.type === "leaf") {
      leaves.push({
        ...rect,
        id: segment.id,
        content: segment.content,
        count: segment.count,
        front: segment.front,
        drawerSystem: segment.drawerSystem,
        drawerSideHeight: segment.drawerSideHeight,
        drawerRunnerLengthMm: segment.drawerRunnerLengthMm,
      });
      return;
    }
    splits.push({ ...rect, id: segment.id });
    if (segment.direction === "vertical") {
      const usable = rect.width - thickness;
      const dimension = segment.dimensionMm;
      const firstWidth =
        segment.measuredSegment === "first" ? dimension : usable - dimension;
      const dividerX = rect.x + firstWidth;
      dividers.push({
        id: segment.id,
        x: dividerX,
        y: rect.y,
        width: thickness,
        height: rect.height,
      });
      visit(segment.first, { ...rect, width: firstWidth });
      visit(segment.second, {
        x: dividerX + thickness,
        y: rect.y,
        width: usable - firstWidth,
        height: rect.height,
      });
    } else {
      const usable = rect.height - thickness;
      const dimension = segment.dimensionMm;
      const firstHeight =
        segment.measuredSegment === "first" ? dimension : usable - dimension;
      const dividerY = rect.y + firstHeight;
      dividers.push({
        id: segment.id,
        x: rect.x,
        y: dividerY,
        width: rect.width,
        height: thickness,
      });
      visit(segment.first, { ...rect, height: firstHeight });
      visit(segment.second, {
        x: rect.x,
        y: dividerY + thickness,
        width: rect.width,
        height: usable - firstHeight,
      });
    }
  };
  visit(box.root, {
    x: thickness,
    y: thickness,
    width: box.width - 2 * thickness,
    height: box.height - 2 * thickness,
  });
  return { leaves, dividers, splits };
}

export function calculateArrangement(cabinet: Cabinet): Arrangement {
  const leftFillerMm = cabinet.leftFillerMm ?? 0;
  const rightFillerMm = cabinet.rightFillerMm ?? 0;
  const topFillerMm = cabinet.topFillerMm ?? 0;
  const plinthHeightMm = cabinet.plinthHeightMm;

  // Determine x positions: floor boxes in order, stacked boxes aligned to base.x
  const xOf = new Map<string, number>();
  let floorCursor = leftFillerMm;
  for (const box of cabinet.boxes) {
    if (!box.stackedOnBoxId) {
      xOf.set(box.id, floorCursor);
      floorCursor += box.width;
    }
  }
  // resolve stacked (may be nested)
  const pending = cabinet.boxes.filter((b) => b.stackedOnBoxId);
  let progress = true;
  while (pending.length > 0 && progress) {
    progress = false;
    for (let i = pending.length - 1; i >= 0; i--) {
      const b = pending[i];
      const baseX = xOf.get(b.stackedOnBoxId as string);
      if (baseX !== undefined) {
        xOf.set(b.id, baseX);
        pending.splice(i, 1);
        progress = true;
      }
    }
  }
  // fallback for any unresolved
  for (const b of pending) xOf.set(b.id, leftFillerMm);

  const bodyWidth = Math.max(
    floorCursor - leftFillerMm,
    ...cabinet.boxes.map(
      (b) => (xOf.get(b.id) ?? leftFillerMm) - leftFillerMm + b.width,
    ),
  );

  // Compute stack heights per floor-root column to get bodyHeight.
  const bottomOf = new Map<string, number>(); // distance from floor upward to bottom of box
  const heightOf = new Map<string, number>();
  for (const b of cabinet.boxes) heightOf.set(b.id, b.height);
  // floor
  for (const b of cabinet.boxes) {
    if (!b.stackedOnBoxId) bottomOf.set(b.id, 0);
  }
  const pending2 = cabinet.boxes.filter((b) => b.stackedOnBoxId);
  progress = true;
  while (pending2.length > 0 && progress) {
    progress = false;
    for (let i = pending2.length - 1; i >= 0; i--) {
      const b = pending2[i];
      const baseBottom = bottomOf.get(b.stackedOnBoxId as string);
      const baseHeight = heightOf.get(b.stackedOnBoxId as string);
      if (baseBottom !== undefined && baseHeight !== undefined) {
        bottomOf.set(b.id, baseBottom + baseHeight);
        pending2.splice(i, 1);
        progress = true;
      }
    }
  }
  for (const b of pending2) bottomOf.set(b.id, 0);

  const bodyHeight = cabinet.boxes.reduce((max, b) => {
    const bottom = bottomOf.get(b.id) ?? 0;
    return Math.max(max, bottom + b.height);
  }, 0);

  const totalHeight = plinthHeightMm + bodyHeight + topFillerMm;
  const floorY = topFillerMm + bodyHeight; // y coordinate of floor line (top of plinth)

  const placements = cabinet.boxes.map((box) => {
    const x = xOf.get(box.id) ?? leftFillerMm;
    const bottom = bottomOf.get(box.id) ?? 0;
    const y = floorY - bottom - box.height;
    return {
      box,
      x,
      y,
      layout: calculateLayout(box),
    };
  });

  const totalWidth = leftFillerMm + bodyWidth + rightFillerMm;
  return {
    placements,
    leftFillerMm,
    rightFillerMm,
    topFillerMm,
    plinthHeightMm,
    bodyWidth,
    totalWidth,
    bodyHeight,
    totalHeight,
    layoutWidth: totalWidth,
  };
}

export function shelfRects(leaf: LeafLayout, panelThickness: number): Rect[] {
  if (leaf.content !== "shelves" || leaf.count === 0) return [];
  const gapHeight =
    (leaf.height - leaf.count * panelThickness) / (leaf.count + 1);
  return Array.from({ length: leaf.count }, (_, index) => ({
    x: leaf.x,
    y: leaf.y + gapHeight + index * (gapHeight + panelThickness),
    width: leaf.width,
    height: panelThickness,
  }));
}

export function shelfGaps(leaf: LeafLayout, panelThickness: number): Rect[] {
  if (leaf.content !== "shelves" || leaf.count === 0) {
    return [{ ...leaf }];
  }
  const shelves = shelfRects(leaf, panelThickness);
  const gaps: Rect[] = [];
  let top = leaf.y;
  for (const shelf of shelves) {
    gaps.push({
      x: leaf.x,
      y: top,
      width: leaf.width,
      height: shelf.y - top,
    });
    top = shelf.y + shelf.height;
  }
  gaps.push({
    x: leaf.x,
    y: top,
    width: leaf.width,
    height: leaf.y + leaf.height - top,
  });
  return gaps;
}

export function drawerRects(leaf: LeafLayout, frontGap = 2): Rect[] {
  if (leaf.content !== "drawers" || leaf.count === 0) return [];
  const rowHeight = Math.floor(leaf.height / leaf.count);
  return Array.from({ length: leaf.count }, (_, index) => ({
    x: leaf.x + frontGap,
    y: leaf.y + index * rowHeight + frontGap,
    width: Math.max(1, leaf.width - 2 * frontGap),
    height: Math.max(1, rowHeight - 2 * frontGap),
  }));
}
