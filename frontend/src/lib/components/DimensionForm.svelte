<script lang="ts">
  import type { Cabinet } from "$lib/domain/model";

  let {
    cabinet,
    onChange,
  }: {
    cabinet: Cabinet;
    onChange: (
      key: "width" | "height" | "depth" | "panelThickness",
      value: number,
    ) => void;
  } = $props();
</script>

<fieldset class="dimensions">
  <legend>Wymiary zabudowy (mm)</legend>
  <label>
    Szerokość
    <input
      type="number"
      min="300"
      max="6000"
      step="1"
      value={cabinet.width}
      oninput={(event) => onChange("width", Number(event.currentTarget.value))}
    />
  </label>
  <label>
    Wysokość
    <input
      type="number"
      min="300"
      max="4000"
      step="1"
      value={cabinet.height}
      oninput={(event) => onChange("height", Number(event.currentTarget.value))}
    />
  </label>
  <label>
    Głębokość
    <input
      type="number"
      min="200"
      max="1200"
      step="1"
      value={cabinet.depth}
      oninput={(event) => onChange("depth", Number(event.currentTarget.value))}
    />
  </label>
  <label>
    Grubość płyty
    <input
      type="number"
      min="12"
      max="40"
      step="1"
      value={cabinet.panelThickness}
      oninput={(event) =>
        onChange("panelThickness", Number(event.currentTarget.value))}
    />
  </label>
</fieldset>

<style>
  .dimensions {
    border: 0;
    padding: 0;
    margin: 0;
    display: grid;
    gap: 12px;
  }
  legend {
    font-weight: 750;
    margin-bottom: 12px;
  }
  label {
    display: grid;
    gap: 5px;
    color: #53605b;
    font-size: 0.83rem;
  }
  input {
    width: 100%;
  }
</style>
