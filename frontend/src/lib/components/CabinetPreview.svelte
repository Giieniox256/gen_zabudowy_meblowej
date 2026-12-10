<script lang="ts">
  import { calculateLayout, drawerRects, shelfLines } from "$lib/domain/layout";
  import type { Cabinet } from "$lib/domain/model";

  let {
    cabinet,
    selectedId,
    interiorMode,
    hiddenFrontIds,
    onSelect,
  }: {
    cabinet: Cabinet;
    selectedId: string;
    interiorMode: boolean;
    hiddenFrontIds: Set<string>;
    onSelect: (id: string) => void;
  } = $props();

  const padding = 140;
  let layout = $derived(calculateLayout(cabinet));
  let focused = $derived(
    layout.leaves.find((leaf) => leaf.id === selectedId) ??
      layout.splits.find((split) => split.id === selectedId),
  );
  let viewBox = $derived(
    interiorMode && focused
      ? `${focused.x - 24} ${focused.y - 24} ${focused.width + 48} ${focused.height + 48}`
      : `-${padding} -${padding} ${cabinet.width + padding * 2} ${cabinet.height + padding * 2}`,
  );
</script>

<svg
  class="preview"
  {viewBox}
  role="img"
  aria-label={`Podgląd zabudowy ${cabinet.width} na ${cabinet.height} milimetrów`}
>
  <defs>
    <pattern id="grid" width="40" height="40" patternUnits="userSpaceOnUse">
      <path
        d="M 40 0 L 0 0 0 40"
        fill="none"
        stroke="#e9eee9"
        stroke-width="1"
      />
    </pattern>
  </defs>
  <rect
    x={-padding}
    y={-padding}
    width={cabinet.width + 2 * padding}
    height={cabinet.height + 2 * padding}
    fill="url(#grid)"
  />
  <rect
    x="0"
    y="0"
    width={cabinet.width}
    height={cabinet.height}
    rx="3"
    class="cabinet-outline"
  />
  {#each layout.leaves as leaf (leaf.id)}
    <g
      role="button"
      tabindex="0"
      aria-label={`Segment ${leaf.id}`}
      aria-pressed={selectedId === leaf.id}
      onclick={() => onSelect(leaf.id)}
      onkeydown={(event) => {
        if (event.key === "Enter" || event.key === " ") onSelect(leaf.id);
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
      {#each shelfLines(leaf) as y (`${leaf.id}-${y}`)}
        <line x1={leaf.x + 5} x2={leaf.x + leaf.width - 5} {y} class="shelf" />
      {/each}
      {#each drawerRects(leaf, cabinet.panelThickness) as drawer (`${leaf.id}-${drawer.y}`)}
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
      {#if leaf.front && !hiddenFrontIds.has(leaf.id)}
        <rect
          x={leaf.x + cabinet.frontGap}
          y={leaf.y + cabinet.frontGap}
          width={leaf.width - 2 * cabinet.frontGap}
          height={leaf.height - 2 * cabinet.frontGap}
          class="front-face"
        />
      {/if}
      {#if leaf.front && hiddenFrontIds.has(leaf.id)}
        <text x={leaf.x + 12} y={leaf.y + 32} class="hidden-front-label">
          ◌ Front ukryty
        </text>
      {/if}
    </g>
  {/each}
  {#each layout.dividers as divider (divider.id)}
    <g
      role="button"
      tabindex="0"
      aria-label={`Podział ${divider.id}`}
      aria-pressed={selectedId === divider.id}
      onclick={() => onSelect(divider.id)}
      onkeydown={(event) => {
        if (event.key === "Enter" || event.key === " ") onSelect(divider.id);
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
  <text
    x={cabinet.width / 2}
    y={cabinet.height + 85}
    text-anchor="middle"
    class="dimension"
  >
    {cabinet.width} mm
  </text>
  {#if interiorMode && focused}
    <text
      x={focused.x + focused.width / 2}
      y={focused.y - 8}
      text-anchor="middle"
      class="dimension"
    >
      Wnętrze: {Math.round(focused.width)} × {Math.round(focused.height)} mm
    </text>
  {/if}
  <text
    x="-78"
    y={cabinet.height / 2}
    text-anchor="middle"
    class="dimension"
    transform={`rotate(-90 -78 ${cabinet.height / 2})`}
    >{cabinet.height} mm</text
  >
</svg>

<style>
  .preview {
    width: 100%;
    height: 100%;
    min-height: 460px;
    max-height: 75vh;
  }
  .cabinet-outline {
    fill: #fffefa;
    stroke: #34443d;
    stroke-width: 8;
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
    stroke: #35453e;
    stroke-width: 8;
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
  .dimension {
    fill: #46564e;
    font:
      30px system-ui,
      sans-serif;
  }
</style>
