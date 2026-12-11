export type ContentKind = "empty" | "shelves" | "drawers";
export type SplitDirection = "vertical" | "horizontal";
export type DrawerSystem = "skrzyniowa" | "blum" | "gtv" | "rejs";
export type CarcassJoin = "between_sides" | "on_top_of_sides";
export type EdgeBanding = { code: string; thicknessMm: number };
export type EdgeConfiguration = [
  EdgeBanding | null,
  EdgeBanding | null,
  EdgeBanding | null,
  EdgeBanding | null,
];

export interface DrawerSideProfile {
  code: string;
  sideHeightMm: number;
  minimumOpeningMm: number;
  backHeightMm: number;
}

export interface LeafSegment {
  type: "leaf";
  id: string;
  content: ContentKind;
  count: number;
  /** Presence of the production front. Its visibility is view state, not project data. */
  front: boolean;
  drawerSystem: DrawerSystem;
  drawerSideHeight: string;
  drawerRunnerLengthMm: number;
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
  stackedOnBoxId: string | null;
  carcassJoin: CarcassJoin;
  root: Segment;
}

export interface Cabinet {
  schemaVersion: number;
  material: string;
  edgeOverrides: Record<string, EdgeConfiguration>;
  plinthHeightMm: number;
  leftFillerMm: number | null;
  rightFillerMm: number | null;
  topFillerMm: number | null;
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
export const DEFAULT_PLINTH_HEIGHT_MM = 100;

export const DRAWER_SIDE_PROFILES: Record<DrawerSystem, DrawerSideProfile[]> = {
  skrzyniowa: [
    {
      code: "H100",
      sideHeightMm: 100,
      minimumOpeningMm: 100,
      backHeightMm: 100,
    },
    {
      code: "H120",
      sideHeightMm: 120,
      minimumOpeningMm: 120,
      backHeightMm: 120,
    },
    {
      code: "H150",
      sideHeightMm: 150,
      minimumOpeningMm: 150,
      backHeightMm: 150,
    },
    {
      code: "H180",
      sideHeightMm: 180,
      minimumOpeningMm: 180,
      backHeightMm: 180,
    },
    {
      code: "H220",
      sideHeightMm: 220,
      minimumOpeningMm: 220,
      backHeightMm: 220,
    },
  ],
  blum: [
    {
      code: "N",
      sideHeightMm: 69,
      minimumOpeningMm: 83,
      backHeightMm: 39,
    },
    {
      code: "M",
      sideHeightMm: 84,
      minimumOpeningMm: 99,
      backHeightMm: 54,
    },
    {
      code: "K",
      sideHeightMm: 116,
      minimumOpeningMm: 131,
      backHeightMm: 84,
    },
    {
      code: "D",
      sideHeightMm: 204,
      minimumOpeningMm: 224,
      backHeightMm: 199,
    },
  ],
  gtv: [
    {
      code: "H84",
      sideHeightMm: 84,
      minimumOpeningMm: 95,
      backHeightMm: 54,
    },
    {
      code: "H116",
      sideHeightMm: 116,
      minimumOpeningMm: 127,
      backHeightMm: 84,
    },
    {
      code: "H167",
      sideHeightMm: 167,
      minimumOpeningMm: 178,
      backHeightMm: 135,
    },
    {
      code: "H199",
      sideHeightMm: 199,
      minimumOpeningMm: 210,
      backHeightMm: 167,
    },
  ],
  rejs: [
    {
      code: "H86",
      sideHeightMm: 86,
      minimumOpeningMm: 98,
      backHeightMm: 56,
    },
    {
      code: "H118",
      sideHeightMm: 118,
      minimumOpeningMm: 130,
      backHeightMm: 88,
    },
    {
      code: "H167",
      sideHeightMm: 167,
      minimumOpeningMm: 180,
      backHeightMm: 137,
    },
    {
      code: "H199",
      sideHeightMm: 199,
      minimumOpeningMm: 212,
      backHeightMm: 169,
    },
  ],
};

export const DRAWER_RUNNER_LENGTHS_MM: Record<DrawerSystem, number[]> = {
  skrzyniowa: [250, 300, 350, 400, 450, 500, 550, 600],
  blum: [270, 300, 350, 400, 450, 500, 550, 600, 650],
  gtv: [250, 300, 350, 400, 450, 500, 550],
  rejs: [270, 300, 350, 400, 450, 500, 550],
};

export function drawerProfiles(system: DrawerSystem): DrawerSideProfile[] {
  return DRAWER_SIDE_PROFILES[system];
}

export function findDrawerProfile(
  system: DrawerSystem,
  code: string,
): DrawerSideProfile | undefined {
  return drawerProfiles(system).find((profile) => profile.code === code);
}

export function drawerRunnerClearanceMm(system: DrawerSystem): number {
  return system === "skrzyniowa" ? 26 : 24;
}

export function drawerBottomWidthReductionMm(system: DrawerSystem): number {
  return system === "skrzyniowa" ? 26 : 75;
}

export function drawerBackWidthReductionMm(system: DrawerSystem): number {
  if (system === "skrzyniowa") return 26;
  return system === "blum" ? 87 : 95;
}

export function longestFittingRunnerMm(
  system: DrawerSystem,
  box: Pick<CabinetBox, "depth" | "panelThickness">,
): number {
  const internalDepth = box.depth - 2 * box.panelThickness;
  const fitting = DRAWER_RUNNER_LENGTHS_MM[system].filter(
    (length) => length + drawerRunnerClearanceMm(system) <= internalDepth,
  );
  return fitting.length
    ? fitting[fitting.length - 1]
    : DRAWER_RUNNER_LENGTHS_MM[system][0];
}

export function defaultDrawerConfiguration(box: CabinetBox): {
  system: DrawerSystem;
  sideHeight: string;
  runnerLengthMm: number;
} {
  const system: DrawerSystem = "skrzyniowa";
  return {
    system,
    sideHeight: drawerProfiles(system)[0]?.code ?? "H100",
    runnerLengthMm: longestFittingRunnerMm(system, box),
  };
}

export function newLeaf(box?: CabinetBox): LeafSegment {
  const configuration = box ? defaultDrawerConfiguration(box) : undefined;
  return {
    type: "leaf",
    id: crypto.randomUUID(),
    content: "empty",
    count: 0,
    front: false,
    drawerSystem: configuration?.system ?? "skrzyniowa",
    drawerSideHeight: configuration?.sideHeight ?? "H100",
    drawerRunnerLengthMm: configuration?.runnerLengthMm ?? 500,
  };
}

export function newBox(
  name: string,
  dimensions: Pick<
    CabinetBox,
    "width" | "height" | "depth" | "panelThickness" | "frontGap"
  >,
  options?: Partial<Pick<CabinetBox, "stackedOnBoxId" | "carcassJoin">>,
): CabinetBox {
  const box: CabinetBox = {
    id: crypto.randomUUID(),
    name,
    ...dimensions,
    stackedOnBoxId: options?.stackedOnBoxId ?? null,
    carcassJoin: options?.carcassJoin ?? "between_sides",
    root: {
      type: "leaf",
      id: crypto.randomUUID(),
      content: "empty",
      count: 0,
      front: false,
      drawerSystem: "skrzyniowa",
      drawerSideHeight: "H100",
      drawerRunnerLengthMm: 500,
    },
  };
  box.root = newLeaf(box);
  return box;
}

export function newCabinet(): Cabinet {
  return {
    schemaVersion: 5,
    material: "Płyta meblowa",
    edgeOverrides: {},
    plinthHeightMm: DEFAULT_PLINTH_HEIGHT_MM,
    leftFillerMm: null,
    rightFillerMm: null,
    topFillerMm: null,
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
  if (cabinet.schemaVersion !== 5) {
    return "Nieobsługiwana wersja konfiguracji projektu.";
  }
  if (cabinet.boxes.length < 1 || cabinet.boxes.length > 20) {
    return "Zabudowa musi mieć od 1 do 20 modułów BOX.";
  }
  if (!cabinet.material.trim() || cabinet.material.length > 100) {
    return "Nazwa materiału musi mieć od 1 do 100 znaków.";
  }
  if (
    !Number.isInteger(cabinet.plinthHeightMm) ||
    cabinet.plinthHeightMm < 40 ||
    cabinet.plinthHeightMm > 300
  ) {
    return "Wysokość cokołu musi wynosić od 40 do 300 mm.";
  }
  for (const [label, value] of [
    ["lewej", cabinet.leftFillerMm],
    ["prawy", cabinet.rightFillerMm],
    ["górnej", cabinet.topFillerMm],
  ] as const) {
    if (
      value !== null &&
      (!Number.isInteger(value) || value < 18 || value > 400)
    ) {
      return `Szerokość blendy ${label} musi wynosić od 18 do 400 mm.`;
    }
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
  const byId = new Map<string, CabinetBox>();
  for (const box of cabinet.boxes) byId.set(box.id, box);

  // floor layout for stacking checks
  const xOf = new Map<string, number>();
  const bottomOf = new Map<string, number>();
  let floorCursor = 0;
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
    if (
      box.carcassJoin !== "between_sides" &&
      box.carcassJoin !== "on_top_of_sides"
    ) {
      return "Nieprawidłowy sposób łączenia korpusu.";
    }

    if (box.stackedOnBoxId) {
      const base = byId.get(box.stackedOnBoxId);
      if (!base) return "BOX nadstawki musi wskazywać istniejący BOX poniżej.";
      if (box.depth !== base.depth) {
        return "BOX nadstawki musi mieć taką samą głębokość jak BOX pod spodem.";
      }
      // resolve position (base must be known)
      // defer; handled below in second pass
    } else {
      xOf.set(box.id, floorCursor);
      bottomOf.set(box.id, 0);
      floorCursor += box.width;
    }

    const segmentError = validateSegmentTree(box.root, box, ids);
    if (segmentError) return segmentError;
  }

  // resolve stacked positions
  const pending = cabinet.boxes.filter((b) => b.stackedOnBoxId);
  let progress = true;
  while (pending.length > 0 && progress) {
    progress = false;
    for (let i = pending.length - 1; i >= 0; i--) {
      const b = pending[i];
      const base = byId.get(b.stackedOnBoxId as string);
      if (!base) return "BOX nadstawki musi wskazywać istniejący BOX poniżej.";
      const baseX = xOf.get(base.id);
      const baseBottom = bottomOf.get(base.id);
      if (baseX !== undefined && baseBottom !== undefined) {
        if (baseX + b.width > floorCursor) {
          return "BOX nadstawki nie może wystawać poza szerokość zabudowy.";
        }
        xOf.set(b.id, baseX);
        bottomOf.set(b.id, baseBottom + base.height);
        pending.splice(i, 1);
        progress = true;
      }
    }
  }
  if (pending.length > 0) {
    return "BOX nadstawki musi wskazywać istniejący BOX poniżej.";
  }

  // overlap / support
  const placements = cabinet.boxes.map((b) => ({
    id: b.id,
    x: xOf.get(b.id) ?? 0,
    y: bottomOf.get(b.id) ?? 0,
    w: b.width,
    h: b.height,
    stacked: b.stackedOnBoxId !== null,
  }));
  for (let i = 0; i < placements.length; i++) {
    for (let j = i + 1; j < placements.length; j++) {
      const a = placements[i];
      const c = placements[j];
      const ox = a.x < c.x + c.w && c.x < a.x + a.w;
      const oy = a.y < c.y + c.h && c.y < a.y + a.h;
      if (ox && oy) return "Moduły BOX nie mogą na siebie nachodzić.";
    }
  }
  for (const p of placements) {
    if (!p.stacked) continue;
    // must be fully supported by boxes whose top == p.y
    const supports = placements
      .filter((o) => o.id !== p.id && o.y + o.h === p.y)
      .map((o) => [o.x, o.x + o.w] as [number, number])
      .sort((a, b) => a[0] - b[0]);
    const merged: Array<[number, number]> = [];
    for (const [s, e] of supports) {
      const last = merged[merged.length - 1];
      if (last && s <= last[1]) last[1] = Math.max(last[1], e);
      else merged.push([s, e]);
    }
    const covered = merged.some(([s, e]) => s <= p.x && e >= p.x + p.w);
    if (!covered) {
      return "BOX nadstawki musi być w całości podparty BOX-ami poniżej.";
    }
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
        !validateDrawerSegment(segment, box, width, height)
      ) {
        return "Wybrana wysokość boku lub prowadnica szuflady nie mieści się w segmencie.";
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

function validateDrawerSegment(
  segment: LeafSegment,
  box: CabinetBox,
  width: number,
  height: number,
): boolean {
  const profile = findDrawerProfile(
    segment.drawerSystem,
    segment.drawerSideHeight,
  );
  const runnerFitsCatalog = DRAWER_RUNNER_LENGTHS_MM[
    segment.drawerSystem
  ].includes(segment.drawerRunnerLengthMm);
  if (!profile || !runnerFitsCatalog) return false;

  const rowHeight = Math.floor(height / segment.count);
  if (rowHeight < profile.minimumOpeningMm) return false;

  const internalDepth = box.depth - 2 * box.panelThickness;
  if (
    segment.drawerRunnerLengthMm +
      drawerRunnerClearanceMm(segment.drawerSystem) >
    internalDepth
  ) {
    return false;
  }

  if (segment.drawerSystem === "skrzyniowa") {
    const innerWidth =
      width -
      drawerBottomWidthReductionMm(segment.drawerSystem) -
      2 * box.panelThickness;
    const innerDepth = segment.drawerRunnerLengthMm - 2 * box.panelThickness;
    return innerWidth >= 100 && innerDepth >= 100;
  }

  return (
    width - drawerBottomWidthReductionMm(segment.drawerSystem) >= 100 &&
    width - drawerBackWidthReductionMm(segment.drawerSystem) >= 100
  );
}
