export type ContentKind = "empty" | "shelves" | "drawers";
export type SplitDirection = "vertical" | "horizontal";
export type DrawerSystem = "skrzyniowa" | "blum" | "gtv" | "rejs";
export type EdgeBanding = { code: string; thicknessMm: number };
export type EdgeConfiguration = [
  EdgeBanding | null,
  EdgeBanding | null,
  EdgeBanding | null,
  EdgeBanding | null,
];

export interface LeafSegment {
  type: "leaf";
  id: string;
  content: ContentKind;
  count: number;
  /** Presence of the production front. Its visibility is view state, not project data. */
  front: boolean;
  drawerSystem: DrawerSystem;
}

export interface SplitSegment {
  type: "split";
  id: string;
  direction: SplitDirection;
  measuredSegment: "first" | "second";
  dimensionMm: number;
  first: Segment;
  second: Segment;
}

export type Segment = LeafSegment | SplitSegment;

export interface CabinetBox {
  id: string;
  name: string;
  width: number;
  height: number;
  depth: number;
  panelThickness: number;
  frontGap: number;
  root: Segment;
}

export interface Cabinet {
  schemaVersion: number;
  material: string;
  edgeOverrides: Record<string, EdgeConfiguration>;
  boxes: CabinetBox[];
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

export const DEFAULT_CONTENT_COUNT = 3;

export function newLeaf(): LeafSegment {
  return {
    type: "leaf",
    id: crypto.randomUUID(),
    content: "empty",
    count: 0,
    front: false,
    drawerSystem: "skrzyniowa",
  };
}

export function newBox(
  name: string,
  dimensions: Pick<
    CabinetBox,
    "width" | "height" | "depth" | "panelThickness" | "frontGap"
  >,
): CabinetBox {
  return { id: crypto.randomUUID(), name, ...dimensions, root: newLeaf() };
}

export function newCabinet(): Cabinet {
  return {
    schemaVersion: 3,
    material: "Płyta meblowa",
    edgeOverrides: {},
    boxes: [
      newBox("BOX 1", {
        width: 2000,
        height: 2400,
        depth: 600,
        panelThickness: 18,
        frontGap: 2,
      }),
    ],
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

export function updateBox(
  cabinet: Cabinet,
  boxId: string,
  update: (box: CabinetBox) => CabinetBox,
): Cabinet {
  return {
    ...cabinet,
    boxes: cabinet.boxes.map((box) => (box.id === boxId ? update(box) : box)),
  };
}

export function validateCabinet(cabinet: Cabinet): string | undefined {
  if (cabinet.schemaVersion !== 3) {
    return "Nieobsługiwana wersja konfiguracji projektu.";
  }
  if (cabinet.boxes.length < 1 || cabinet.boxes.length > 20) {
    return "Zabudowa musi mieć od 1 do 20 modułów BOX.";
  }
  if (!cabinet.material.trim() || cabinet.material.length > 100) {
    return "Nazwa materiału musi mieć od 1 do 100 znaków.";
  }
  if (
    Object.values(cabinet.edgeOverrides).some((edges) =>
      edges.some(
        (edge) =>
          edge !== null &&
          (!edge.code.trim() ||
            edge.code.length > 32 ||
            !Number.isInteger(edge.thicknessMm) ||
            edge.thicknessMm < 1 ||
            edge.thicknessMm > 5),
      ),
    )
  ) {
    return "Parametry okleiny są nieprawidłowe.";
  }

  const ids = new Set<string>();
  for (const box of cabinet.boxes) {
    if (ids.has(box.id)) return "Identyfikatory modułów muszą być unikalne.";
    ids.add(box.id);
    if (!box.name.trim() || box.name.length > 100) {
      return "Nazwa modułu musi mieć od 1 do 100 znaków.";
    }
    if (!Number.isInteger(box.width) || box.width < 300 || box.width > 6000) {
      return "Szerokość każdego BOX-a musi wynosić od 300 do 6000 mm.";
    }
    if (
      !Number.isInteger(box.height) ||
      box.height < 300 ||
      box.height > 4000
    ) {
      return "Wysokość każdego BOX-a musi wynosić od 300 do 4000 mm.";
    }
    if (!Number.isInteger(box.depth) || box.depth < 200 || box.depth > 1200) {
      return "Głębokość każdego BOX-a musi wynosić od 200 do 1200 mm.";
    }
    if (
      !Number.isInteger(box.panelThickness) ||
      box.panelThickness < 12 ||
      box.panelThickness > 40
    ) {
      return "Grubość płyty musi wynosić od 12 do 40 mm.";
    }
    if (
      !Number.isInteger(box.frontGap) ||
      box.frontGap < 0 ||
      box.frontGap > 20
    ) {
      return "Odstęp frontu musi wynosić od 0 do 20 mm.";
    }

    const segmentError = validateSegmentTree(box.root, box, ids);
    if (segmentError) return segmentError;
  }
  return undefined;
}

function validateSegmentTree(
  root: Segment,
  box: CabinetBox,
  ids: Set<string>,
): string | undefined {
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
      if (
        segment.content === "drawers" &&
        segment.count > 0 &&
        (width <
          drawerSideAllowance(segment.drawerSystem, box.panelThickness) * 2 +
            100 ||
          height / segment.count < box.panelThickness + 100 ||
          box.depth < 2 * box.panelThickness + 100)
      ) {
        return "Szuflady nie mieszczą się w użytecznych wymiarach segmentu.";
      }
      if (
        segment.content === "shelves" &&
        segment.count > 0 &&
        height < segment.count * box.panelThickness + (segment.count + 1) * 100
      ) {
        return "Półki nie mieszczą się z minimalnymi odstępami w segmencie.";
      }
      return undefined;
    }
    if (!Number.isInteger(segment.dimensionMm) || segment.dimensionMm < 100) {
      return "Wymiar segmentu musi wynosić co najmniej 100 mm.";
    }
    const available = segment.direction === "vertical" ? width : height;
    const usable = available - box.panelThickness;
    const other = usable - segment.dimensionMm;
    if (other < 100) return "Podział pozostawiłby zbyt mały segment.";
    const first =
      segment.measuredSegment === "first" ? segment.dimensionMm : other;
    const second =
      segment.measuredSegment === "second" ? segment.dimensionMm : other;
    return segment.direction === "vertical"
      ? (check(segment.first, first, height, depth + 1) ??
          check(segment.second, second, height, depth + 1))
      : (check(segment.first, width, first, depth + 1) ??
          check(segment.second, width, second, depth + 1));
  };
  return check(
    root,
    box.width - 2 * box.panelThickness,
    box.height - 2 * box.panelThickness,
    0,
  );
}

export function drawerSideAllowance(
  system: DrawerSystem,
  panelThickness: number,
): number {
  switch (system) {
    case "blum":
      return 37;
    case "gtv":
    case "rejs":
      return 36;
    case "skrzyniowa":
      return panelThickness;
  }
}
