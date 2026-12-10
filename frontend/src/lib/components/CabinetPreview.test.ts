import { fireEvent, render, screen } from "@testing-library/svelte";
import { describe, expect, it, vi } from "vitest";
import CabinetPreview from "./CabinetPreview.svelte";
import { newCabinet, newLeaf, type CabinetBox } from "$lib/domain/model";

describe("CabinetPreview", () => {
  it("selects a leaf segment and its BOX", async () => {
    const cabinet = newCabinet();
    const box = cabinet.boxes[0];
    const onSelect = vi.fn();
    render(CabinetPreview, {
      props: {
        boxes: cabinet.boxes,
        selectedBoxId: box.id,
        selectedId: box.root.id,
        interiorMode: false,
        hiddenFrontIds: new Set<string>(),
        onSelect,
      },
    });
    await fireEvent.click(
      screen.getByRole("button", { name: `Segment ${box.root.id}` }),
    );
    expect(onSelect).toHaveBeenCalledWith(box.id, box.root.id);
  });

  it("lets the user select a divider to remove its split", async () => {
    const cabinet = newCabinet();
    const box = cabinet.boxes[0];
    box.root = {
      type: "split",
      id: "split-id",
      direction: "vertical",
      measuredSegment: "first",
      dimensionMm: 473,
      first: newLeaf(),
      second: newLeaf(),
    };
    const onSelect = vi.fn();
    render(CabinetPreview, {
      props: {
        boxes: cabinet.boxes,
        selectedBoxId: box.id,
        selectedId: box.root.first.id,
        interiorMode: false,
        hiddenFrontIds: new Set<string>(),
        onSelect,
      },
    });
    await fireEvent.click(
      screen.getByRole("button", { name: "Podział split-id" }),
    );
    expect(onSelect).toHaveBeenCalledWith(box.id, "split-id");
  });

  it("draws the optional front inset by the configured gap", () => {
    const cabinet = newCabinet();
    const box = cabinet.boxes[0];
    box.frontGap = 4;
    if (box.root.type === "leaf") box.root.front = true;
    const { container } = render(CabinetPreview, {
      props: {
        boxes: cabinet.boxes,
        selectedBoxId: box.id,
        selectedId: box.root.id,
        interiorMode: false,
        hiddenFrontIds: new Set<string>(),
        onSelect: vi.fn(),
      },
    });
    const front = container.querySelector(".front-face");
    expect(front?.getAttribute("x")).toBe("22");
    expect(front?.getAttribute("y")).toBe("22");
  });

  it("can hide a front in view state without removing it", () => {
    const cabinet = newCabinet();
    const box = cabinet.boxes[0];
    if (box.root.type === "leaf") box.root.front = true;
    const { container } = render(CabinetPreview, {
      props: {
        boxes: cabinet.boxes,
        selectedBoxId: box.id,
        selectedId: box.root.id,
        interiorMode: false,
        hiddenFrontIds: new Set([box.root.id]),
        onSelect: vi.fn(),
      },
    });
    expect(container.querySelector(".front-face")).toBeNull();
    expect(container.querySelector(".hidden-front-label")).not.toBeNull();
  });

  it("draws shelves as plates with real thickness and gap dimensions", () => {
    const cabinet = newCabinet();
    const box = cabinet.boxes[0];
    if (box.root.type === "leaf") {
      box.root.content = "shelves";
      box.root.count = 2;
    }
    const { container } = render(CabinetPreview, {
      props: {
        boxes: cabinet.boxes,
        selectedBoxId: box.id,
        selectedId: box.root.id,
        interiorMode: true,
        hiddenFrontIds: new Set<string>(),
        onSelect: vi.fn(),
      },
    });
    const shelves = container.querySelectorAll(".shelf");
    expect(shelves).toHaveLength(2);
    expect(shelves[0].getAttribute("height")).toBe(String(box.panelThickness));
    const labels = container.querySelectorAll(".gap-label");
    expect(labels).toHaveLength(3);
    // 2400 mm height − 2×18 mm outer panels − 2×18 mm shelves → 3 × 776 mm.
    expect(labels[0].textContent?.trim()).toBe("776 mm");
  });

  it("keeps the interior visible behind a front in interior mode", () => {
    const cabinet = newCabinet();
    const box = cabinet.boxes[0];
    if (box.root.type === "leaf") box.root.front = true;
    const { container } = render(CabinetPreview, {
      props: {
        boxes: cabinet.boxes,
        selectedBoxId: box.id,
        selectedId: box.root.id,
        interiorMode: true,
        hiddenFrontIds: new Set<string>(),
        onSelect: vi.fn(),
      },
    });
    expect(container.querySelector(".front-face")).toBeNull();
    expect(container.querySelector(".front-outline")).not.toBeNull();
  });

  it("labels the selected segment's usable interior and element count", () => {
    const cabinet = newCabinet();
    const box = cabinet.boxes[0];
    if (box.root.type === "leaf") {
      box.root.content = "shelves";
      box.root.count = 3;
    }
    const { container } = render(CabinetPreview, {
      props: {
        boxes: cabinet.boxes,
        selectedBoxId: box.id,
        selectedId: box.root.id,
        interiorMode: true,
        hiddenFrontIds: new Set<string>(),
        onSelect: vi.fn(),
      },
    });
    const dimensions = container.querySelectorAll(".dimension");
    const interior = Array.from(dimensions).find((element) =>
      element.textContent?.includes("Wnętrze:"),
    );
    expect(interior?.textContent).toContain("1964 × 2364 mm");
  });

  it("shows every BOX on a common floor line with its own dimensions", () => {
    const cabinet = newCabinet();
    const first = cabinet.boxes[0];
    const second: CabinetBox = {
      id: "box-2",
      name: "BOX 2",
      width: 600,
      height: 1200,
      depth: 450,
      panelThickness: 18,
      frontGap: 2,
      root: newLeaf(),
    };
    const { container } = render(CabinetPreview, {
      props: {
        boxes: [first, second],
        selectedBoxId: first.id,
        selectedId: first.root.id,
        interiorMode: false,
        hiddenFrontIds: new Set<string>(),
        onSelect: vi.fn(),
      },
    });
    const labels = container.querySelectorAll(".box-label");
    expect(labels).toHaveLength(2);
    expect(labels[1].textContent).toContain("BOX 2");
    const boxes = container.querySelectorAll(".cabinet-outline");
    expect(boxes[1].getAttribute("transform")).toBeNull();
  });
});
