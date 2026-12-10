<script lang="ts">
  import {
    drawerSideAllowance,
    type DrawerSystem,
    type LeafSegment,
    type Segment,
    type SplitDirection,
  } from "$lib/domain/model";

  let {
    segment,
    dimensions,
    boxDepth,
    panelThickness,
    frontVisible,
    onSplit,
    onRemoveSplit,
    onDimension,
    onContent,
    onCount,
    onDrawerSystem,
    onFront,
    onFrontVisible,
  }: {
    segment: Segment | undefined;
    dimensions: { width: number; height: number };
    boxDepth: number;
    panelThickness: number;
    frontVisible: boolean;
    onSplit: (
      direction: SplitDirection,
      measuredSegment: "first" | "second",
      dimensionMm: number,
    ) => void;
    onRemoveSplit: () => void;
    onDimension: (
      measuredSegment: "first" | "second",
      dimensionMm: number,
    ) => void;
    onContent: (content: LeafSegment["content"]) => void;
    onCount: (count: number) => void;
    onDrawerSystem: (system: DrawerSystem) => void;
    onFront: (front: boolean) => void;
    onFrontVisible: (visible: boolean) => void;
  } = $props();

  const drawerSystems: Array<{ value: DrawerSystem; label: string }> = [
    { value: "skrzyniowa", label: "Klasyczna skrzyniowa" },
    { value: "blum", label: "Blum" },
    { value: "gtv", label: "GTV" },
    { value: "rejs", label: "Rejs" },
  ];

  let direction = $state<SplitDirection>("vertical");
  let measuredSegment = $state<"first" | "second">("first");
  let dimensionMm = $state(400);

  let maxDimension = $derived(
    Math.max(
      100,
      (direction === "vertical" ? dimensions.width : dimensions.height) -
        panelThickness -
        100,
    ),
  );
  let drawerRows = $derived(
    segment?.type === "leaf" &&
      segment.content === "drawers" &&
      segment.count > 0
      ? Math.floor(dimensions.height / segment.count) - panelThickness
      : 0,
  );
  let drawerWidth = $derived(
    segment?.type === "leaf" && segment.content === "drawers"
      ? dimensions.width -
          2 * drawerSideAllowance(segment.drawerSystem, panelThickness)
      : 0,
  );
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
      {#if segment.content === "drawers"}
        <label>
          System szuflad
          <select
            value={segment.drawerSystem}
            onchange={(event) =>
              onDrawerSystem(event.currentTarget.value as DrawerSystem)}
          >
            {#each drawerSystems as system (system.value)}
              <option value={system.value}>{system.label}</option>
            {/each}
          </select>
        </label>
        {#if segment.count > 0}
          <p class="hint">
            Front szuflady: {Math.round(drawerWidth)} × {Math.round(drawerRows)} mm
            · głębokość BOX-a: {boxDepth} mm
          </p>
        {/if}
      {/if}
      <label class="check">
        <input
          type="checkbox"
          checked={segment.front}
          onchange={(event) => onFront(event.currentTarget.checked)}
        />
        Front w projekcie
      </label>
      {#if segment.front}
        <label class="check">
          <input
            type="checkbox"
            checked={frontVisible}
            onchange={(event) => onFrontVisible(event.currentTarget.checked)}
          />
          Pokaż front w podglądzie
        </label>
      {/if}
      <label>
        Kierunek podziału
        <select bind:value={direction}>
          <option value="vertical">Pionowy — szerokość</option>
          <option value="horizontal">Poziomy — wysokość</option>
        </select>
      </label>
      <label>
        Wymiar dotyczy
        <select bind:value={measuredSegment}>
          <option value="first">Pierwszego segmentu (lewy/górny)</option>
          <option value="second">Drugiego segmentu (prawy/dolny)</option>
        </select>
      </label>
      <label>
        Wymiar segmentu (mm)
        <input
          type="number"
          min="100"
          max={maxDimension}
          step="1"
          bind:value={dimensionMm}
        />
      </label>
      <button
        onclick={() => onSplit(direction, measuredSegment, Number(dimensionMm))}
        >Zatwierdź podział</button
      >
    {:else}
      <p>Ten segment ma dalsze podziały.</p>
      <label>
        Wymiarowany segment
        <select
          value={segment.measuredSegment}
          onchange={(event) =>
            onDimension(
              event.currentTarget.value as "first" | "second",
              segment.dimensionMm,
            )}
        >
          <option value="first">Pierwszy (lewy/górny)</option>
          <option value="second">Drugi (prawy/dolny)</option>
        </select>
      </label>
      <label>
        Wymiar (mm)
        <input
          type="number"
          min="100"
          max={Math.max(
            100,
            (segment.direction === "vertical"
              ? dimensions.width
              : dimensions.height) -
              panelThickness -
              100,
          )}
          step="1"
          value={segment.dimensionMm}
          oninput={(event) =>
            onDimension(
              segment.measuredSegment,
              Number(event.currentTarget.value),
            )}
        />
      </label>
      <p>Drugi segment zachowuje pozostały wymiar po odjęciu przegrody.</p>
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
  .hint {
    font-size: 0.78rem;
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
  button.danger {
    color: #9c3d30;
    background: #fff0ed;
  }
</style>
