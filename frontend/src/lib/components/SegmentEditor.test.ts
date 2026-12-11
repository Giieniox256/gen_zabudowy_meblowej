import { fireEvent, render, screen } from "@testing-library/svelte";
import { describe, expect, it, vi } from "vitest";
import SegmentEditor from "./SegmentEditor.svelte";
import { defaultDrawerConfiguration, newBox } from "$lib/domain/model";

const box = newBox("BOX 1", {
  width: 1000,
  height: 1800,
  depth: 500,
  panelThickness: 18,
  frontGap: 2,
});
const def = defaultDrawerConfiguration(box);

const baseProps = {
  dimensions: { width: 900, height: 1800 },
  boxDepth: 500,
  panelThickness: 18,
  frontGap: 2,
  frontVisible: true,
  onSplit: vi.fn(),
  onRemoveSplit: vi.fn(),
  onDimension: vi.fn(),
  onContent: vi.fn(),
  onCount: vi.fn(),
  onDrawerConfiguration: vi.fn(),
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
          drawerSystem: def.system,
          drawerSideHeight: def.sideHeight,
          drawerRunnerLengthMm: def.runnerLengthMm,
        },
      },
    });

    await fireEvent.change(screen.getByLabelText(/Kierunek podzia/), {
      target: { value: "horizontal" },
    });
    await fireEvent.change(screen.getByLabelText(/Wymiar dotyczy/), {
      target: { value: "second" },
    });
    await fireEvent.input(screen.getByLabelText(/Wymiar segmentu/), {
      target: { value: "600" },
    });
    await fireEvent.click(screen.getByRole("button", { name: /Zatwierd/ }));

    expect(onSplit).toHaveBeenCalledWith("horizontal", "second", 600);
  });

  it("lets the user choose a drawer system and updates configuration", async () => {
    const onDrawerConfiguration = vi.fn();
    render(SegmentEditor, {
      props: {
        ...baseProps,
        onDrawerConfiguration,
        segment: {
          type: "leaf",
          id: "drawer-leaf",
          content: "drawers",
          count: 4,
          front: false,
          drawerSystem: def.system,
          drawerSideHeight: def.sideHeight,
          drawerRunnerLengthMm: def.runnerLengthMm,
        },
      },
    });

    await fireEvent.change(screen.getByLabelText("System szuflad"), {
      target: { value: "blum" },
    });

    expect(onDrawerConfiguration).toHaveBeenCalled();
    const call = onDrawerConfiguration.mock.calls[0];
    expect(call[0]).toBe("blum");
    expect(typeof call[1]).toBe("string");
    expect(typeof call[2]).toBe("number");
  });

  it("lets the user choose side height and runner length", async () => {
    const onDrawerConfiguration = vi.fn();
    const { container } = render(SegmentEditor, {
      props: {
        ...baseProps,
        onDrawerConfiguration,
        segment: {
          type: "leaf",
          id: "drawer-leaf",
          content: "drawers",
          count: 3,
          front: false,
          drawerSystem: "blum",
          drawerSideHeight: "N",
          drawerRunnerLengthMm: 400,
        },
      },
    });

    const selects = Array.from(container.querySelectorAll("select"));
    const sideSelect = selects.find((s) =>
      Array.from(s.options).some((o) => o.value === "M"),
    ) as HTMLSelectElement;
    await fireEvent.change(sideSelect, { target: { value: "M" } });
    expect(onDrawerConfiguration).toHaveBeenLastCalledWith("blum", "M", 400);

    const runnerSelect = selects.find((s) =>
      Array.from(s.options).some((o) => o.textContent?.includes("NL 350")),
    ) as HTMLSelectElement;
    await fireEvent.change(runnerSelect, { target: { value: "350" } });
    expect(onDrawerConfiguration).toHaveBeenLastCalledWith("blum", "N", 350);
  });
});
