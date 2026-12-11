<script lang="ts">
  import type { Cabinet } from "$lib/domain/model";

  let {
    cabinet,
    onPlinth,
    onFillerToggle,
    onFillerDimension,
  }: {
    cabinet: Cabinet;
    onPlinth: (heightMm: number) => void;
    onFillerToggle: (side: "left" | "right" | "top", enabled: boolean) => void;
    onFillerDimension: (
      side: "left" | "right" | "top",
      valueMm: number,
    ) => void;
  } = $props();

  let fillers = $derived([
    {
      side: "left" as const,
      label: "Blenda lewa",
      value: cabinet.leftFillerMm,
      min: 18,
      max: 400,
      defaultValue: 50,
    },
    {
      side: "right" as const,
      label: "Blenda prawa",
      value: cabinet.rightFillerMm,
      min: 18,
      max: 400,
      defaultValue: 50,
    },
    {
      side: "top" as const,
      label: "Blenda górna",
      value: cabinet.topFillerMm,
      min: 18,
      max: 400,
      defaultValue: 50,
    },
  ]);
</script>

<section class="finish" aria-labelledby="finish-title">
  <h2 id="finish-title">Cokół i blendy</h2>
  <label>
    Wysokość cokołu (mm)
    <input
      type="number"
      min="40"
      max="300"
      step="1"
      value={cabinet.plinthHeightMm}
      oninput={(event) => onPlinth(Number(event.currentTarget.value))}
    />
  </label>
  {#each fillers as filler (filler.side)}
    <div class="filler-row">
      <label class="check">
        <input
          type="checkbox"
          checked={filler.value !== null}
          onchange={(event) =>
            onFillerToggle(filler.side, event.currentTarget.checked)}
        />
        {filler.label}
      </label>
      {#if filler.value !== null}
        <label>
          Wymiar (mm)
          <input
            type="number"
            min={filler.min}
            max={filler.max}
            step="1"
            value={filler.value}
            oninput={(event) =>
              onFillerDimension(filler.side, Number(event.currentTarget.value))}
          />
        </label>
      {/if}
    </div>
  {/each}
</section>

<style>
  .finish {
    display: grid;
    gap: 12px;
  }
  h2 {
    margin: 0;
    font-size: 1rem;
  }
  label {
    display: grid;
    gap: 5px;
    color: #53605b;
    font-size: 0.82rem;
  }
  label.check {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  label.check input {
    width: auto;
  }
  .filler-row {
    display: grid;
    gap: 8px;
    padding: 8px;
    border: 1px solid #e8ece6;
    border-radius: 8px;
    background: #f7f9f6;
  }
</style>
