import { fireEvent, render, screen } from "@testing-library/svelte";
import { describe, expect, it, vi } from "vitest";
import CabinetPreview from "./CabinetPreview.svelte";
import { newCabinet, newLeaf } from "$lib/domain/model";

describe("CabinetPreview", () => {
  it("selects a leaf segment on click", async () => {
    const cabinet = newCabinet();
    const onSelect = vi.fn();
    render(CabinetPreview, {
      props: { cabinet, selectedId: cabinet.root.id, onSelect },
    });
    await fireEvent.click(
      screen.getByRole("button", { name: `Segment ${cabinet.root.id}` }),
    );
    expect(onSelect).toHaveBeenCalledWith(cabinet.root.id);
  });

  it("lets the user select a divider to remove its split", async () => {
    const cabinet = newCabinet();
    cabinet.root = {
      type: "split",
      id: "split-id",
      direction: "vertical",
      ratio: 0.5,
      first: newLeaf(),
      second: newLeaf(),
    };
    const onSelect = vi.fn();
    render(CabinetPreview, {
      props: { cabinet, selectedId: cabinet.root.first.id, onSelect },
    });
    await fireEvent.click(
      screen.getByRole("button", { name: "Podział split-id" }),
    );
    expect(onSelect).toHaveBeenCalledWith("split-id");
  });

  it("draws the optional front inset by the configured gap", () => {
    const cabinet = newCabinet();
    cabinet.frontGap = 4;
    if (cabinet.root.type === "leaf") cabinet.root.front = true;
    const { container } = render(CabinetPreview, {
      props: { cabinet, selectedId: cabinet.root.id, onSelect: vi.fn() },
    });
    const front = container.querySelector(".front-face");
    expect(front?.getAttribute("x")).toBe("22");
    expect(front?.getAttribute("y")).toBe("22");
  });
});
