<script lang="ts">
  import type { CabinetBox, CarcassJoin } from "$lib/domain/model";

  let {
    box,
    onChange,
    onCarcassJoin,
  }: {
    box: CabinetBox;
    onChange: (
      key: "width" | "height" | "depth" | "panelThickness" | "frontGap",
      value: number,
    ) => void;
    onCarcassJoin: (value: CarcassJoin) => void;
  } = $props();
</script>

<fieldset class="dimensions">
  <legend>Wymiary {box.name} (mm)</legend>
  <label>
    Szerokość
    <input
      type="number"
      min="300"
      max="6000"
      step="1"
      value={box.width}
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
      value={box.height}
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
      value={box.depth}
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
      value={box.panelThickness}
      oninput={(event) =>
        onChange("panelThickness", Number(event.currentTarget.value))}
    />
  </label>
  <label>
    Odstęp frontu
    <input
      type="number"
      min="0"
      max="20"
      step="1"
      value={box.frontGap}
      oninput={(event) =>
        onChange("frontGap", Number(event.currentTarget.value))}
    />
  </label>
  <div class="join">
    <span class="join-label">Połączenie wieńców z bokami</span>
    <div
      class="join-buttons"
      role="group"
      aria-label="Połączenie wieńców z bokami"
    >
      <button
        type="button"
        class:active={box.carcassJoin === "between_sides"}
        aria-pressed={box.carcassJoin === "between_sides"}
        onclick={() => onCarcassJoin("between_sides")}
      >
        Wieniec między bokami
      </button>
      <button
        type="button"
        class:active={box.carcassJoin === "on_top_of_sides"}
        aria-pressed={box.carcassJoin === "on_top_of_sides"}
        onclick={() => onCarcassJoin("on_top_of_sides")}
      >
        Wieniec nakładany (od góry)
      </button>
    </div>
    <small class="join-hint">
      {box.carcassJoin === "between_sides"
        ? "Boki pełnej wysokości, wieńce wkręcane do boków."
        : "Wieńce pełnej szerokości, boki krótsze; kręcone od góry/dołu."}
    </small>
  </div>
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
