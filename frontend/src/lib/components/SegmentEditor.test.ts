import { fireEvent, render, screen } from "@testing-library/svelte";
import { describe, expect, it, vi } from "vitest";
import SegmentEditor from "./SegmentEditor.svelte";

describe("SegmentEditor", () => {
  it("submits a split with an absolute dimension and selected child", async () => {
    const onSplit = vi.fn();
    render(SegmentEditor, {
      props: {
        segment: {
          type: "leaf",
          id: "leaf",
          content: "empty",
          count: 0,
          front: false,
        },
        dimensions: { width: 900, height: 1800 },
        panelThickness: 18,
        frontVisible: true,
        onSplit,
        onRemoveSplit: vi.fn(),
        onDimension: vi.fn(),
        onContent: vi.fn(),
        onCount: vi.fn(),
        onFront: vi.fn(),
        onFrontVisible: vi.fn(),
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
});
