import { describe, expect, it } from "vitest";
import {
  calculateArrangement,
  calculateLayout,
  drawerRects,
  shelfGaps,
  shelfRects,
} from "./layout";
import {
  newBox,
  validateCabinet,
  type Cabinet,
  type CabinetBox,
} from "./model";

const baseBox: CabinetBox = {
  id: "box-1",
  name: "BOX 1",
  width: 1000,
  height: 1800,
  depth: 500,
  panelThickness: 18,
  frontGap: 2,
  stackedOnBoxId: null,
  carcassJoin: "between_sides",
  root: {
    type: "split",
    id: "split",
    direction: "vertical",
    measuredSegment: "first",
    dimensionMm: 473,
    first: {
      type: "leaf",
      id: "left",
      content: "shelves",
      count: 2,
      front: false,
      drawerSystem: "skrzyniowa",
      drawerSideHeight: "H100",
      drawerRunnerLengthMm: 450,
    },
    second: {
      type: "leaf",
      id: "right",
      content: "drawers",
      count: 3,
      front: true,
      drawerSystem: "blum",
      drawerSideHeight: "N",
      drawerRunnerLengthMm: 400,
    },
  },
};

const cabinet: Cabinet = {
  schemaVersion: 5,
  material: "Płyta meblowa",
  edgeOverrides: {},
  plinthHeightMm: 100,
  leftFillerMm: null,
  rightFillerMm: null,
  topFillerMm: null,
  boxes: [baseBox],
};

describe("calculateLayout", () => {
  it("accounts for panel thickness and divides nested regions", () => {
    const layout = calculateLayout(baseBox);
    expect(layout.leaves).toHaveLength(2);
    expect(layout.dividers).toHaveLength(1);
    expect(
      layout.leaves[0].width +
        layout.dividers[0].width +
        layout.leaves[1].width,
    ).toBeCloseTo(964);
    expect(layout.leaves[0].height).toBe(1764);
  });

  it("spaces shelves and drawer systems evenly", () => {
    const layout = calculateLayout(baseBox);
    expect(shelfRects(layout.leaves[0], baseBox.panelThickness)).toHaveLength(
      2,
    );
    expect(drawerRects(layout.leaves[1])).toHaveLength(3);
    expect(drawerRects(layout.leaves[1])[0].y).toBeLessThan(
      drawerRects(layout.leaves[1])[1].y,
    );
  });

  it("draws shelves as plates with the real panel thickness and gaps", () => {
    const layout = calculateLayout(baseBox);
    const leaf = layout.leaves[0];
    const shelves = shelfRects(leaf, baseBox.panelThickness);
    const gaps = shelfGaps(leaf, baseBox.panelThickness);

    expect(shelves).toHaveLength(2);
    expect(shelves[0].height).toBe(baseBox.panelThickness);
    expect(shelves[0].width).toBe(leaf.width);
    expect(gaps).toHaveLength(3);
    const shelvesArea = shelves.reduce((sum, rect) => sum + rect.height, 0);
    const gapsArea = gaps.reduce((sum, rect) => sum + rect.height, 0);
    expect(shelvesArea + gapsArea).toBe(leaf.height);
    // 1764 mm interior, 2 × 18 mm plates → 3 openings of 576 mm each.
    expect(gaps[0].height).toBe(576);
    expect(gaps.every((gap) => gap.height === 576)).toBe(true);
  });

  it("returns no shelf geometry for other content kinds", () => {
    const layout = calculateLayout(baseBox);
    expect(shelfRects(layout.leaves[1], baseBox.panelThickness)).toHaveLength(
      0,
    );
    expect(shelfGaps(layout.leaves[1], baseBox.panelThickness)).toHaveLength(1);
  });

  it("keeps the selected second segment's absolute dimension", () => {
    const horizontalBox: CabinetBox = {
      ...baseBox,
      root: {
        type: "split",
        id: "horizontal",
        direction: "horizontal",
        measuredSegment: "second",
        dimensionMm: 600,
        first: {
          type: "leaf",
          id: "top",
          content: "empty",
          count: 0,
          front: false,
          drawerSystem: "skrzyniowa",
          drawerSideHeight: "H100",
          drawerRunnerLengthMm: 450,
        },
        second: {
          type: "leaf",
          id: "bottom",
          content: "empty",
          count: 0,
          front: false,
          drawerSystem: "skrzyniowa",
          drawerSideHeight: "H100",
          drawerRunnerLengthMm: 450,
        },
      },
    };
    const result = calculateLayout(horizontalBox);
    expect(result.leaves[1].height).toBe(600);
    expect(result.dividers[0].height).toBe(18);
    expect(
      validateCabinet({
        ...cabinet,
        boxes: [horizontalBox],
      }),
    ).toBeUndefined();
  });
});

describe("calculateArrangement", () => {
  it("places independent BOX modules side by side on one floor line", () => {
    const first = newBox("BOX 1", {
      width: 1000,
      height: 1800,
      depth: 500,
      panelThickness: 18,
      frontGap: 2,
    });
    const second = newBox("BOX 2", {
      width: 600,
      height: 1200,
      depth: 450,
      panelThickness: 18,
      frontGap: 2,
    });
    const arrangement = calculateArrangement({
      ...cabinet,
      boxes: [first, second],
    });
    expect(arrangement.layoutWidth).toBe(1600);
    expect(arrangement.totalWidth).toBe(1600);
    expect(arrangement.bodyWidth).toBe(1600);
    expect(arrangement.bodyHeight).toBe(1800);
    expect(arrangement.totalHeight).toBe(1900); // plinth 100 + body 1800
    expect(arrangement.placements[0].x).toBe(0);
    expect(arrangement.placements[0].y).toBe(0); // topFiller 0 + bodyHeight-boxHeight
    expect(arrangement.placements[1].x).toBe(1000); // adjacent, no gap
    expect(arrangement.placements[1].y).toBe(600);
  });

  it("includes plinth and optional fillers in outer dimensions", () => {
    const first = newBox("BOX 1", {
      width: 1000,
      height: 1800,
      depth: 500,
      panelThickness: 18,
      frontGap: 2,
    });
    const arrangement = calculateArrangement({
      ...cabinet,
      boxes: [first],
      plinthHeightMm: 100,
      leftFillerMm: 30,
      rightFillerMm: 30,
      topFillerMm: 20,
    });
    expect(arrangement.totalWidth).toBe(1060);
    expect(arrangement.totalHeight).toBe(1920);
    expect(arrangement.placements[0].x).toBe(30);
    expect(arrangement.placements[0].y).toBe(20);
  });
});

describe("validateCabinet", () => {
  it("rejects out-of-range board thickness and segment counts", () => {
    const invalidBox: CabinetBox = {
      ...baseBox,
      panelThickness: 2,
    };
    expect(validateCabinet({ ...cabinet, boxes: [invalidBox] })).toContain(
      "Grubość płyty",
    );
    const invalidCount: CabinetBox = {
      ...baseBox,
      root: {
        type: "leaf",
        id: "leaf",
        content: "empty",
        count: 21,
        front: false,
        drawerSystem: "skrzyniowa",
        drawerSideHeight: "H100",
        drawerRunnerLengthMm: 450,
      },
    };
    expect(validateCabinet({ ...cabinet, boxes: [invalidCount] })).toContain(
      "Liczba półek",
    );
  });

  it("rejects drawer counts that cannot fit a usable drawer box", () => {
    const invalidDrawers: CabinetBox = {
      ...baseBox,
      width: 300,
      height: 300,
      depth: 200,
      panelThickness: 40,
      root: {
        type: "leaf",
        id: "drawers",
        content: "drawers",
        count: 20,
        front: false,
        drawerSystem: "skrzyniowa",
        drawerSideHeight: "H100",
        drawerRunnerLengthMm: 100,
      },
    };
    expect(validateCabinet({ ...cabinet, boxes: [invalidDrawers] })).toContain(
      "Wybrana wysokość boku lub prowadnica szuflady",
    );
  });

  it("rejects shelf counts that would overlap in a short segment", () => {
    const invalidShelves: CabinetBox = {
      ...baseBox,
      width: 500,
      height: 300,
      depth: 400,
      panelThickness: 40,
      root: {
        type: "leaf",
        id: "shelves",
        content: "shelves",
        count: 4,
        front: false,
        drawerSystem: "skrzyniowa",
        drawerSideHeight: "H100",
        drawerRunnerLengthMm: 250,
      },
    };
    expect(validateCabinet({ ...cabinet, boxes: [invalidShelves] })).toContain(
      "Półki",
    );
  });

  it("validates the material name and unique box identifiers", () => {
    expect(validateCabinet({ ...cabinet, material: " " })).toContain(
      "Nazwa materiału",
    );
    expect(
      validateCabinet({
        ...cabinet,
        boxes: [baseBox, { ...baseBox, id: "box-1-dup", name: "BOX 2" }],
      }),
    ).toContain("Identyfikatory");
  });
});
