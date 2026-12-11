<script lang="ts">
  import {
    DRAWER_RUNNER_LENGTHS_MM,
    drawerBackWidthReductionMm,
    drawerBottomWidthReductionMm,
    drawerProfiles,
    drawerRunnerClearanceMm,
    findDrawerProfile,
    longestFittingRunnerMm,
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
    frontGap,
    frontVisible,
    onSplit,
    onRemoveSplit,
    onDimension,
    onContent,
    onCount,
    onDrawerConfiguration,
    onFront,
    onFrontVisible,
  }: {
    segment: Segment | undefined;
    dimensions: { width: number; height: number };
    boxDepth: number;
    panelThickness: number;
    frontGap: number;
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
    onDrawerConfiguration: (
      system: DrawerSystem,
      sideHeight: string,
      runnerLengthMm: number,
    ) => void;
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
  let isDrawerSegment = $derived(
    segment?.type === "leaf" && segment.content === "drawers",
  );
  let rowHeight = $derived(
    isDrawerSegment && segment?.type === "leaf" && segment.count > 0
      ? Math.floor(dimensions.height / segment.count)
      : 0,
  );
  let internalDepth = $derived(boxDepth - 2 * panelThickness);
  let currentProfile = $derived(
    isDrawerSegment && segment?.type === "leaf"
      ? findDrawerProfile(segment.drawerSystem, segment.drawerSideHeight)
      : undefined,
  );
  let profileFits = $derived(
    Boolean(
      currentProfile &&
      isDrawerSegment &&
      rowHeight >= currentProfile.minimumOpeningMm,
    ),
  );
  let runnerFits = $derived(
    isDrawerSegment &&
      segment?.type === "leaf" &&
      segment.drawerRunnerLengthMm +
        drawerRunnerClearanceMm(segment.drawerSystem) <=
        internalDepth,
  );
  let frontWidth = $derived(dimensions.width - 2 * frontGap);
  let frontHeight = $derived(rowHeight - 2 * frontGap);
  let bottomWidth = $derived(
    isDrawerSegment && segment?.type === "leaf"
      ? dimensions.width -
          drawerBottomWidthReductionMm(segment.drawerSystem) -
          (segment.drawerSystem === "skrzyniowa" ? 2 * panelThickness : 0)
      : 0,
  );
  let backWidth = $derived(
    isDrawerSegment && segment?.type === "leaf"
      ? dimensions.width -
          drawerBackWidthReductionMm(segment.drawerSystem) -
          (segment.drawerSystem === "skrzyniowa" ? 2 * panelThickness : 0)
      : 0,
  );

  function changeSystem(value: string): void {
    const system = value as DrawerSystem;
    const profile = drawerProfiles(system)[0];
    onDrawerConfiguration(
      system,
      profile?.code ?? "H100",
      longestFittingRunnerMm(system, {
        depth: boxDepth,
        panelThickness,
      }),
    );
  }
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
            onchange={(event) => changeSystem(event.currentTarget.value)}
          >
            {#each drawerSystems as system (system.value)}
              <option value={system.value}>{system.label}</option>
            {/each}
          </select>
        </label>
        <label>
          Wysokość boku systemowego
          <select
            value={segment.drawerSideHeight}
            onchange={(event) =>
              segment?.type === "leaf" &&
              onDrawerConfiguration(
                segment.drawerSystem,
                event.currentTarget.value,
                segment.drawerRunnerLengthMm,
              )}
          >
            {#each drawerProfiles(segment.drawerSystem) as profile (profile.code)}
              <option
                value={profile.code}
                disabled={segment.count > 0 &&
                  Math.floor(dimensions.height / Math.max(1, segment.count)) <
                    profile.minimumOpeningMm}
              >
                {profile.code} · bok {profile.sideHeightMm} mm · min. wnęka{" "}
                {profile.minimumOpeningMm} mm
              </option>
            {/each}
          </select>
        </label>
        <label>
          Prowadnica NL (mm)
          <select
            value={String(segment.drawerRunnerLengthMm)}
            onchange={(event) =>
              segment?.type === "leaf" &&
              onDrawerConfiguration(
                segment.drawerSystem,
                segment.drawerSideHeight,
                Number(event.currentTarget.value),
              )}
          >
            {#each DRAWER_RUNNER_LENGTHS_MM[segment.drawerSystem] as length (length)}
              <option
                value={String(length)}
                disabled={length +
                  drawerRunnerClearanceMm(segment.drawerSystem) >
                  internalDepth}
              >
                NL {length}
              </option>
            {/each}
          </select>
        </label>
        {#if segment.count > 0}
          {#if !profileFits || !runnerFits}
            <p class="warning" role="alert">
              Wybrana wysokość boku lub prowadnica nie mieści się w segmencie.
            </p>
          {/if}
          <p class="hint">
            Front: {Math.round(frontWidth)} × {Math.round(frontHeight)} mm<br />
            Dno: {Math.round(bottomWidth)} ×
            {isDrawerSegment && segment?.type === "leaf"
              ? segment.drawerRunnerLengthMm - 24
              : 0}
            mm<br />
            Tył: {Math.round(backWidth)} × {currentProfile?.backHeightMm ?? 0} mm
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
    line-height: 1.5;
  }
  .warning {
    color: #8d3026;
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
