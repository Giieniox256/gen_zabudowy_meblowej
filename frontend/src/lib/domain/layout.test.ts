import { describe, expect, it } from "vitest";
import { calculateLayout, drawerRects, shelfLines } from "./layout";
import { validateCabinet, type Cabinet } from "./model";

const cabinet: Cabinet = {
  width: 1000,
  height: 1800,
  depth: 500,
  panelThickness: 18,
  frontGap: 2,
  root: {
    type: "split",
    id: "split",
    direction: "vertical",
    ratio: 0.5,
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
});
