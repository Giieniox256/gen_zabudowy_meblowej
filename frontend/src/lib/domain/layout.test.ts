import { describe, expect, it } from "vitest";
import { calculateLayout, drawerRects, shelfLines } from "./layout";
import { validateCabinet, type Cabinet } from "./model";

const cabinet: Cabinet = {
  schemaVersion: 2,
  width: 1000,
  height: 1800,
  depth: 500,
  panelThickness: 18,
  frontGap: 2,
  material: "Płyta meblowa",
  edgeOverrides: {},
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
    },
    second: {
      type: "leaf",
      id: "right",
      content: "drawers",
      count: 3,
      front: true,
    },
  },
};

describe("calculateLayout", () => {
  it("accounts for panel thickness and divides nested regions", () => {
    const layout = calculateLayout(cabinet);
    expect(layout.leaves).toHaveLength(2);
    expect(layout.dividers).toHaveLength(1);
    expect(
      layout.leaves[0].width +
        layout.dividers[0].width +
        layout.leaves[1].width,
    ).toBeCloseTo(964);
    expect(layout.leaves[0].height).toBe(1764);
  });

  it("spaces shelves and drawers evenly", () => {
    const layout = calculateLayout(cabinet);
    expect(shelfLines(layout.leaves[0])).toHaveLength(2);
    expect(drawerRects(layout.leaves[1])).toHaveLength(3);
    expect(drawerRects(layout.leaves[1])[0].y).toBeLessThan(
      drawerRects(layout.leaves[1])[1].y,
    );
  });

  it("keeps the selected second segment's absolute dimension", () => {
    const horizontal: Cabinet = {
      ...cabinet,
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
        },
        second: {
          type: "leaf",
          id: "bottom",
          content: "empty",
          count: 0,
          front: false,
        },
      },
    };
    const result = calculateLayout(horizontal);
    expect(result.leaves[1].height).toBe(600);
    expect(result.dividers[0].height).toBe(18);
    expect(validateCabinet(horizontal)).toBeUndefined();
  });
});

describe("validateCabinet", () => {
  it("rejects out-of-range board thickness and segment counts", () => {
    expect(validateCabinet({ ...cabinet, panelThickness: 2 })).toContain(
      "Grubość płyty",
    );
    const invalidCabinet = {
      ...cabinet,
      root: {
        type: "leaf" as const,
        id: "leaf",
        content: "empty" as const,
        count: 21,
        front: false,
      },
    };
    expect(validateCabinet(invalidCabinet)).toContain("Liczba półek");
  });

  it("rejects drawer counts that cannot fit a usable drawer box", () => {
    const invalidDrawers: Cabinet = {
      ...cabinet,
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
      },
    };
    expect(validateCabinet(invalidDrawers)).toContain("Szuflady");
  });

  it("rejects shelf counts that would overlap in a short segment", () => {
    const invalidShelves: Cabinet = {
      ...cabinet,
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
      },
    };
    expect(validateCabinet(invalidShelves)).toContain("Półki");
  });

  it("validates the material name", () => {
    expect(validateCabinet({ ...cabinet, material: " " })).toContain(
      "Nazwa materiału",
    );
  });
});
