import {
  drawerSideAllowance,
  type CabinetBox,
  type DrawerSystem,
  type LeafSegment,
  type Segment,
} from "./model";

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
  drawerSystem: DrawerSystem;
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
  totalWidth: number;
  totalHeight: number;
  layoutWidth: number;
}

const BOX_GAP_MM = 40;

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

export function calculateArrangement(boxes: CabinetBox[]): Arrangement {
  const totalHeight = boxes.reduce(
    (maximum, box) => Math.max(maximum, box.height),
    0,
  );
  let cursor = 0;
  const placements = boxes.map((box) => {
    const placement: BoxPlacement = {
      box,
      x: cursor,
      y: totalHeight - box.height,
      layout: calculateLayout(box),
    };
    cursor += box.width + BOX_GAP_MM;
    return placement;
  });
  const layoutWidth = boxes.length ? cursor - BOX_GAP_MM : 0;
  const totalWidth = boxes.reduce((sum, box) => sum + box.width, 0);
  return { placements, totalWidth, totalHeight, layoutWidth };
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

export function drawerRects(leaf: LeafLayout, panelThickness = 18): Rect[] {
  if (leaf.content !== "drawers" || leaf.count === 0) return [];
  const rowHeight = Math.floor(leaf.height / leaf.count);
  const allowance = drawerSideAllowance(leaf.drawerSystem, panelThickness);
  return Array.from({ length: leaf.count }, (_, index) => ({
    x: leaf.x + allowance,
    y: leaf.y + index * rowHeight + panelThickness / 2,
    width: Math.max(1, leaf.width - 2 * allowance),
    height: Math.max(1, rowHeight - panelThickness),
  }));
}
