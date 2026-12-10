<script lang="ts">
  import {
    calculateArrangement,
    drawerRects,
    shelfGaps,
    shelfRects,
  } from "$lib/domain/layout";
  import type { CabinetBox } from "$lib/domain/model";

  let {
    boxes,
    selectedBoxId,
    selectedId,
    interiorMode,
    hiddenFrontIds,
    onSelect,
  }: {
    boxes: CabinetBox[];
    selectedBoxId: string;
    selectedId: string;
    interiorMode: boolean;
    hiddenFrontIds: Set<string>;
    onSelect: (boxId: string, segmentId: string) => void;
  } = $props();

  const padding = 180;
  const interiorPadding = 70;
  let arrangement = $derived(calculateArrangement(boxes));
  let selectedPlacement = $derived(
    arrangement.placements.find(
      (placement) => placement.box.id === selectedBoxId,
    ),
  );
  let focused = $derived(
    selectedPlacement?.layout.leaves.find((leaf) => leaf.id === selectedId) ??
      selectedPlacement?.layout.splits.find((split) => split.id === selectedId),
  );
  let viewBox = $derived.by(() => {
    if (interiorMode && selectedPlacement && focused) {
      const x = selectedPlacement.x + focused.x;
      const y = selectedPlacement.y + focused.y;
      return `${x - interiorPadding} ${y - interiorPadding} ${focused.width + interiorPadding * 2} ${focused.height + interiorPadding * 2}`;
    }
    return `${-padding} ${-padding} ${arrangement.layoutWidth + padding * 2} ${arrangement.totalHeight + padding * 2}`;
  });
</script>

<svg
  class="preview"
  {viewBox}
  role="img"
  aria-label="Podgląd zabudowy złożonej z modułów BOX"
>
  {#each arrangement.placements as placement (placement.box.id)}
    {@const box = placement.box}
    {@const selectedBox = box.id === selectedBoxId}
    <g transform={`translate(${placement.x} ${placement.y})`}>
      <rect
        x="0"
        y="0"
        width={box.width}
        height={box.height}
        rx="3"
        class="cabinet-outline"
        class:selected-box={selectedBox}
      />
      <text x={box.width / 2} y="-42" text-anchor="middle" class="box-label">
        {box.name} · {box.width} × {box.height} × {box.depth} mm
      </text>
      {#each placement.layout.leaves as leaf (leaf.id)}
        <g
          role="button"
          tabindex="0"
          aria-label={`Segment ${leaf.id}`}
          aria-pressed={selectedId === leaf.id}
          onclick={() => onSelect(box.id, leaf.id)}
          onkeydown={(event) => {
            if (event.key === "Enter" || event.key === " ") {
              onSelect(box.id, leaf.id);
            }
          }}
        >
          <rect
            x={leaf.x}
            y={leaf.y}
            width={leaf.width}
            height={leaf.height}
            class:selected={selectedId === leaf.id}
            class="leaf"
          />
          {#each shelfRects(leaf, box.panelThickness) as shelf (`${leaf.id}-${shelf.y}`)}
            <rect
              x={shelf.x}
              y={shelf.y}
              width={shelf.width}
              height={shelf.height}
              class="shelf"
            />
          {/each}
          {#if interiorMode && selectedBox && leaf.content === "shelves"}
            {#each shelfGaps(leaf, box.panelThickness) as gap (`${leaf.id}-gap-${gap.y}`)}
              <text
                x={leaf.x + leaf.width / 2}
                y={gap.y + gap.height / 2}
                text-anchor="middle"
                class="gap-label"
              >
                {Math.round(gap.height)} mm
              </text>
            {/each}
          {/if}
          {#each drawerRects(leaf, box.panelThickness) as drawer (`${leaf.id}-${drawer.y}`)}
            <g>
              <rect
                x={drawer.x}
                y={drawer.y}
                width={drawer.width}
                height={drawer.height}
                rx="3"
                class="drawer"
              />
              <line
                x1={drawer.x + drawer.width * 0.35}
                x2={drawer.x + drawer.width * 0.65}
                y1={drawer.y + drawer.height * 0.5}
                y2={drawer.y + drawer.height * 0.5}
                class="handle"
              />
            </g>
          {/each}
          {#if leaf.content === "drawers" && leaf.count > 0}
            <text x={leaf.x + 12} y={leaf.y + 24} class="system-label">
              {leaf.drawerSystem === "skrzyniowa"
                ? "Szuflady skrzyniowe"
                : `System ${leaf.drawerSystem.toUpperCase()}`}
            </text>
          {/if}
          {#if leaf.front && !hiddenFrontIds.has(leaf.id) && !(interiorMode && selectedBox)}
            <rect
              x={leaf.x + box.frontGap}
              y={leaf.y + box.frontGap}
              width={leaf.width - 2 * box.frontGap}
              height={leaf.height - 2 * box.frontGap}
              class="front-face"
            />
          {/if}
          {#if leaf.front && interiorMode && selectedBox}
            <rect
              x={leaf.x + box.frontGap}
              y={leaf.y + box.frontGap}
              width={leaf.width - 2 * box.frontGap}
              height={leaf.height - 2 * box.frontGap}
              class="front-outline"
            />
          {/if}
          {#if leaf.front && hiddenFrontIds.has(leaf.id)}
            <text x={leaf.x + 12} y={leaf.y + 32} class="hidden-front-label">
              ◌ Front ukryty
            </text>
          {/if}
        </g>
      {/each}
      {#each placement.layout.dividers as divider (divider.id)}
        <g
          role="button"
          tabindex="0"
          aria-label={`Podział ${divider.id}`}
          aria-pressed={selectedId === divider.id}
          onclick={() => onSelect(box.id, divider.id)}
          onkeydown={(event) => {
            if (event.key === "Enter" || event.key === " ") {
              onSelect(box.id, divider.id);
            }
          }}
        >
          <rect
            x={divider.x}
            y={divider.y}
            width={divider.width}
            height={divider.height}
            class="divider"
          />
          {#if selectedId === divider.id}
            <rect
              x={divider.x - 10}
              y={divider.y - 10}
              width={divider.width + 20}
              height={divider.height + 20}
              class="divider-focus"
            />
          {/if}
        </g>
      {/each}
    </g>
  {/each}
  <text
    x={arrangement.layoutWidth / 2}
    y={arrangement.totalHeight + 105}
    text-anchor="middle"
    class="dimension"
  >
    {arrangement.totalWidth} mm
  </text>
  {#if interiorMode && focused && selectedPlacement}
    <text
      x={selectedPlacement.x + focused.x + focused.width / 2}
      y={selectedPlacement.y + focused.y - 18}
      text-anchor="middle"
      class="dimension"
    >
      Wnętrze: {Math.round(focused.width)} × {Math.round(focused.height)} mm
    </text>
  {/if}
</svg>

<style>
  .preview {
    width: 100%;
    height: 100%;
    min-height: 620px;
    max-height: 84vh;
  }
  .cabinet-outline {
    fill: #fffefa;
    stroke: #34443d;
    stroke-width: 8;
  }
  .cabinet-outline.selected-box {
    stroke: #34815b;
  }
  .leaf {
    fill: #fffefa;
    stroke: #b7c3bb;
    stroke-width: 2;
    cursor: pointer;
  }
  .leaf.selected {
    fill: #e7f2eb;
    stroke: #34815b;
    stroke-width: 7;
  }
  .front-face {
    fill: #77aa8b;
    fill-opacity: 0.2;
    stroke: #648570;
    stroke-width: 2;
    pointer-events: none;
  }
  .front-outline {
    fill: none;
    stroke: #7d9084;
    stroke-width: 3;
    stroke-dasharray: 14 10;
    pointer-events: none;
  }
  .hidden-front-label {
    fill: #8a6041;
    font:
      24px system-ui,
      sans-serif;
    pointer-events: none;
  }
  .divider {
    fill: #35453e;
  }
  .divider-focus {
    fill: none;
    stroke: #34815b;
    stroke-width: 5;
    pointer-events: none;
  }
  .shelf {
    fill: #35453e;
    stroke: none;
  }
  .drawer {
    fill: #e7eee8;
    stroke: #607167;
    stroke-width: 3;
  }
  .handle {
    stroke: #607167;
    stroke-width: 5;
    stroke-linecap: round;
  }
  .box-label,
  .dimension,
  .gap-label,
  .system-label {
    fill: #46564e;
    font:
      30px system-ui,
      sans-serif;
  }
  .gap-label {
    fill: #6a7a70;
    font-size: 26px;
  }
  .system-label {
    fill: #52655b;
    font-size: 24px;
  }
</style>
