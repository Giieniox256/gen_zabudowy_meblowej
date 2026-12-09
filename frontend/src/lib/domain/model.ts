export type ContentKind = "empty" | "shelves" | "drawers";
export type SplitDirection = "vertical" | "horizontal";

export interface LeafSegment {
  type: "leaf";
  id: string;
  content: ContentKind;
  count: number;
  front: boolean;
}

export interface SplitSegment {
  type: "split";
  id: string;
  direction: SplitDirection;
  ratio: number;
  first: Segment;
  second: Segment;
}

export type Segment = LeafSegment | SplitSegment;

export interface Cabinet {
  width: number;
  height: number;
  depth: number;
  panelThickness: number;
  frontGap: number;
  root: Segment;
}

export interface ProjectInput {
  name: string;
  cabinet: Cabinet;
}

export interface Project extends ProjectInput {
  id: string;
  createdAt: string;
  updatedAt: string;
}

export function newLeaf(): LeafSegment {
  return {
    type: "leaf",
    id: crypto.randomUUID(),
    content: "empty",
    count: 0,
    front: false,
  };
}

export function newCabinet(): Cabinet {
  return {
    width: 2000,
    height: 2400,
    depth: 600,
    panelThickness: 18,
    frontGap: 2,
    root: newLeaf(),
  };
}

export function findSegment(segment: Segment, id: string): Segment | undefined {
  if (segment.id === id) return segment;
  if (segment.type === "split") {
    return findSegment(segment.first, id) ?? findSegment(segment.second, id);
  }
  return undefined;
}

export function updateSegment(
  segment: Segment,
  id: string,
  update: (value: Segment) => Segment,
): Segment {
  if (segment.id === id) return update(segment);
  if (segment.type === "split") {
    return {
      ...segment,
      first: updateSegment(segment.first, id, update),
      second: updateSegment(segment.second, id, update),
    };
  }
  return segment;
}

export function validateCabinet(cabinet: Cabinet): string | undefined {
  if (
    !Number.isInteger(cabinet.width) ||
    cabinet.width < 300 ||
    cabinet.width > 6000
  ) {
    return "Szerokość musi wynosić od 300 do 6000 mm.";
  }
  if (
    !Number.isInteger(cabinet.height) ||
    cabinet.height < 300 ||
    cabinet.height > 4000
  ) {
    return "Wysokość musi wynosić od 300 do 4000 mm.";
  }
  if (
    !Number.isInteger(cabinet.depth) ||
    cabinet.depth < 200 ||
    cabinet.depth > 1200
  ) {
    return "Głębokość musi wynosić od 200 do 1200 mm.";
  }
  if (
    !Number.isInteger(cabinet.panelThickness) ||
    cabinet.panelThickness < 12 ||
    cabinet.panelThickness > 40
  ) {
    return "Grubość płyty musi wynosić od 12 do 40 mm.";
  }
  if (
    !Number.isInteger(cabinet.frontGap) ||
    cabinet.frontGap < 0 ||
    cabinet.frontGap > 20
  ) {
    return "Odstęp frontu musi wynosić od 0 do 20 mm.";
  }
  const ids = new Set<string>();
  const check = (
    segment: Segment,
    width: number,
    height: number,
    depth: number,
  ): string | undefined => {
    if (depth > 16) return "Podział jest zbyt zagnieżdżony.";
    if (ids.has(segment.id))
      return "Identyfikatory segmentów muszą być unikalne.";
    ids.add(segment.id);
    if (segment.type === "leaf") {
      if (width < 100 || height < 100) return "Segment jest zbyt mały.";
      if (
        segment.count < 0 ||
        segment.count > 20 ||
        !Number.isInteger(segment.count)
      ) {
        return "Liczba półek lub szuflad musi wynosić od 0 do 20.";
      }
      return undefined;
    }
    if (
      !Number.isFinite(segment.ratio) ||
      segment.ratio < 0.05 ||
      segment.ratio > 0.95
    ) {
      return "Proporcja podziału musi wynosić od 5% do 95%.";
    }
    const usable =
      (segment.direction === "vertical" ? width : height) -
      cabinet.panelThickness;
    const first = usable * segment.ratio;
    const second = usable - first;
    if (first < 100 || second < 100)
      return "Podział pozostawiłby zbyt mały segment.";
    return segment.direction === "vertical"
      ? (check(segment.first, first, height, depth + 1) ??
          check(segment.second, second, height, depth + 1))
      : (check(segment.first, width, first, depth + 1) ??
          check(segment.second, width, second, depth + 1));
  };
  return check(
    cabinet.root,
    cabinet.width - 2 * cabinet.panelThickness,
    cabinet.height - 2 * cabinet.panelThickness,
    0,
  );
}
