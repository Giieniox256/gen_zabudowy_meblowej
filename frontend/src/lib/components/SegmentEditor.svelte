<script lang="ts">
  import type { LeafSegment, Segment, SplitDirection } from "$lib/domain/model";

  let {
    segment,
    dimensions,
    onSplit,
    onRemoveSplit,
    onRatio,
    onContent,
    onCount,
    onFront,
  }: {
    segment: Segment | undefined;
    dimensions: { width: number; height: number };
    onSplit: (direction: SplitDirection, ratio: number) => void;
    onRemoveSplit: () => void;
    onRatio: (ratio: number) => void;
    onContent: (content: LeafSegment["content"]) => void;
    onCount: (count: number) => void;
    onFront: (front: boolean) => void;
  } = $props();

  let ratio = $state(0.5);
</script>

<section class="editor" aria-labelledby="segment-title">
  <h2 id="segment-title">Edytuj segment</h2>
  {#if !segment}
    <p>Wybierz segment na podglądzie, aby go edytować.</p>
  {:else}
    <p class="dimensions">
      {Math.round(dimensions.width)} × {Math.round(dimensions.height)} mm
    </p>
    {#if segment.type === "leaf"}
      <label>
        Zawartość
        <select
          value={segment.content}
          onchange={(event) =>
            onContent(event.currentTarget.value as LeafSegment["content"])}
        >
          <option value="empty">Pusto</option>
          <option value="shelves">Półki</option>
          <option value="drawers">Szuflady</option>
        </select>
      </label>
      {#if segment.content !== "empty"}
        <label>
          Liczba {segment.content === "shelves" ? "półek" : "szuflad"}
          <input
            type="number"
            min="0"
            max="20"
            value={segment.count}
            oninput={(event) => onCount(Number(event.currentTarget.value))}
          />
        </label>
      {/if}
      <label class="check">
        <input
          type="checkbox"
          checked={segment.front}
          onchange={(event) => onFront(event.currentTarget.checked)}
        />
        Dodaj front
      </label>
      <label>
        Proporcja podziału: {Math.round(ratio * 100)}%
        <input
          type="range"
          min="0.05"
          max="0.95"
          step="0.01"
          bind:value={ratio}
        />
      </label>
      <button onclick={() => onSplit("vertical", Number(ratio))}
        >Podziel pionowo</button
      >
      <button
        class="secondary"
        onclick={() => onSplit("horizontal", Number(ratio))}
        >Podziel poziomo</button
      >
    {:else}
      <p>Ten segment ma dalsze podziały.</p>
      <label>
        Proporcja podziału: {Math.round(segment.ratio * 100)}%
        <input
          type="range"
          min="0.05"
          max="0.95"
          step="0.01"
          value={segment.ratio}
          oninput={(event) => onRatio(Number(event.currentTarget.value))}
        />
      </label>
      <button class="danger" onclick={onRemoveSplit}>Usuń podział</button>
    {/if}
  {/if}
</section>

<style>
  .editor {
    display: grid;
    gap: 14px;
  }
  h2 {
    margin: 0;
    font-size: 1.05rem;
  }
  p {
    color: #68756e;
    margin: 0;
  }
  .dimensions {
    font-weight: 700;
    color: #2e4639;
  }
  label {
    display: grid;
    gap: 6px;
    color: #53605b;
    font-size: 0.83rem;
  }
  label.check {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  label.check input {
    width: auto;
  }
  button {
    width: 100%;
  }
  button.secondary {
    color: #315440;
    background: #eaf1ec;
  }
  button.danger {
    color: #9c3d30;
    background: #fff0ed;
  }
</style>
