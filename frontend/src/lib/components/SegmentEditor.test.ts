import { fireEvent, render, screen } from "@testing-library/svelte";
import { describe, expect, it, vi } from "vitest";
import SegmentEditor from "./SegmentEditor.svelte";

const baseProps = {
  dimensions: { width: 900, height: 1800 },
  boxDepth: 500,
  panelThickness: 18,
  frontVisible: true,
  onSplit: vi.fn(),
  onRemoveSplit: vi.fn(),
  onDimension: vi.fn(),
  onContent: vi.fn(),
  onCount: vi.fn(),
  onDrawerSystem: vi.fn(),
  onFront: vi.fn(),
  onFrontVisible: vi.fn(),
};

describe("SegmentEditor", () => {
  it("submits a split with an absolute dimension and selected child", async () => {
    const onSplit = vi.fn();
    render(SegmentEditor, {
      props: {
        ...baseProps,
        onSplit,
        segment: {
          type: "leaf",
          id: "leaf",
          content: "empty",
          count: 0,
          front: false,
          drawerSystem: "skrzyniowa",
        },
      },
    });

    await fireEvent.change(screen.getByLabelText("Kierunek podziału"), {
      target: { value: "horizontal" },
    });
    await fireEvent.change(screen.getByLabelText("Wymiar dotyczy"), {
      target: { value: "second" },
    });
    await fireEvent.input(screen.getByLabelText("Wymiar segmentu (mm)"), {
      target: { value: "600" },
    });
    await fireEvent.click(
      screen.getByRole("button", { name: "Zatwierdź podział" }),
    );

    expect(onSplit).toHaveBeenCalledWith("horizontal", "second", 600);
  });

  it("lets the user choose a drawer system for the selected segment", async () => {
    const onDrawerSystem = vi.fn();
    render(SegmentEditor, {
      props: {
        ...baseProps,
        onDrawerSystem,
        segment: {
          type: "leaf",
          id: "drawer-leaf",
          content: "drawers",
          count: 4,
          front: false,
          drawerSystem: "skrzyniowa",
        },
      },
    });

    await fireEvent.change(screen.getByLabelText("System szuflad"), {
      target: { value: "blum" },
    });

    expect(onDrawerSystem).toHaveBeenCalledWith("blum");
    expect(screen.getByText(/Front szuflady:/)).toBeTruthy();
  });
});
