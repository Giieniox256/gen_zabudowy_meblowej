import type { Cabinet, LeafSegment, Segment } from "./model";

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
}

export interface Divider extends Rect {
  id: string;
}

export interface SplitLayout extends Rect {
  id: string;
}

export interface CabinetLayout {
  leaves: LeafLayout[];
  dividers: Divider[];
  splits: SplitLayout[];
}

export function calculateLayout(cabinet: Cabinet): CabinetLayout {
  const leaves: LeafLayout[] = [];
  const dividers: Divider[] = [];
  const splits: SplitLayout[] = [];
  const thickness = cabinet.panelThickness;
  const visit = (segment: Segment, rect: Rect): void => {
    if (segment.type === "leaf") {
      leaves.push({
        ...rect,
        id: segment.id,
        content: segment.content,
        count: segment.count,
        front: segment.front,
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
  visit(cabinet.root, {
    x: thickness,
    y: thickness,
    width: cabinet.width - 2 * thickness,
    height: cabinet.height - 2 * thickness,
  });
  return { leaves, dividers, splits };
}

export function shelfLines(leaf: LeafLayout): number[] {
  if (leaf.content !== "shelves" || leaf.count === 0) return [];
  return Array.from(
    { length: leaf.count },
    (_, index) => leaf.y + ((index + 1) * leaf.height) / (leaf.count + 1),
  );
}

export function drawerRects(leaf: LeafLayout, panelThickness = 18): Rect[] {
  if (leaf.content !== "drawers" || leaf.count === 0) return [];
  const rowHeight = Math.floor(leaf.height / leaf.count);
  return Array.from({ length: leaf.count }, (_, index) => ({
    x: leaf.x + panelThickness,
    y: leaf.y + index * rowHeight + panelThickness / 2,
    width: Math.max(1, leaf.width - 2 * panelThickness),
    height: Math.max(1, rowHeight - panelThickness),
  }));
}
