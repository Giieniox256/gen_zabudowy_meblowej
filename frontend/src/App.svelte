<script lang="ts">
  import CabinetPreview from "$lib/components/CabinetPreview.svelte";
  import DimensionForm from "$lib/components/DimensionForm.svelte";
  import SegmentEditor from "$lib/components/SegmentEditor.svelte";
  import {
    plannerApi,
    type CutList,
    type ModuleMetadata,
  } from "$lib/api/planner";
  import { projectsApi } from "$lib/api/projects";
  import { calculateLayout } from "$lib/domain/layout";
  import { createCutListCsv } from "$lib/domain/cutListCsv";
  import {
    findSegment,
    newCabinet,
    newLeaf,
    updateSegment,
    validateCabinet,
    type Cabinet,
    type EdgeConfiguration,
    type Project,
    type SplitDirection,
  } from "$lib/domain/model";

  const initialCabinet = newCabinet();
  let projectName = $state("Nowa zabudowa");
  let cabinet = $state<Cabinet>(initialCabinet);
  let savedSnapshot = $state(
    JSON.stringify({ name: "Nowa zabudowa", cabinet: initialCabinet }),
  );
  let selectedId = $state(initialCabinet.root.id);
  let projectId = $state("");
  let projectLoadRequest = 0;
  let projects = $state<Project[]>([]);
  let modules = $state<ModuleMetadata[]>([]);
  let error = $state("");
  let notice = $state("");
  let busy = $state(false);
  let moduleBusy = $state(false);
  let interiorMode = $state(false);
  let hiddenFrontIds = $state<Set<string>>(new Set());
  let sidebarCollapsed = $state(false);
  let shelfCount = $state(3);
  let drawerCount = $state(4);
  let cutList = $state<CutList>();
  let cutListError = $state("");

  let selected = $derived(findSegment(cabinet.root, selectedId));
  let layout = $derived(calculateLayout(cabinet));
  let selectedLayout = $derived(
    layout.leaves.find((leaf) => leaf.id === selectedId) ??
      layout.splits.find((split) => split.id === selectedId),
  );
  let frontLeaves = $derived(layout.leaves.filter((leaf) => leaf.front));
  let hideAllFronts = $derived(
    frontLeaves.length > 0 &&
      frontLeaves.every((leaf) => hiddenFrontIds.has(leaf.id)),
  );
  let validationError = $derived(validateCabinet(cabinet));
  let dirty = $derived(
    JSON.stringify({ name: projectName, cabinet }) !== savedSnapshot,
  );

  async function refreshProjects(): Promise<void> {
    try {
      projects = await projectsApi.list();
    } catch (reason) {
      error =
        reason instanceof Error
          ? reason.message
          : "Nie udało się pobrać projektów.";
    }
  }

  function changeDimension(
    key: "width" | "height" | "depth" | "panelThickness",
    value: number,
  ): void {
    cabinet = { ...cabinet, [key]: value };
  }

  function changeContent(content: "empty" | "shelves" | "drawers"): void {
    cabinet = {
      ...cabinet,
      root: updateSegment(cabinet.root, selectedId, (segment) =>
        segment.type === "leaf"
          ? {
              ...segment,
              content,
              count: content === "empty" ? 0 : segment.count,
            }
          : segment,
      ),
    };
    if (content !== "empty") interiorMode = true;
  }

  function split(
    direction: SplitDirection,
    measuredSegment: "first" | "second",
    dimensionMm: number,
  ): void {
    if (selected?.type !== "leaf") return;
    const available =
      (direction === "vertical"
        ? selectedLayout?.width
        : selectedLayout?.height) ?? 0;
    const other = available - cabinet.panelThickness - dimensionMm;
    if (!Number.isInteger(dimensionMm) || dimensionMm < 100 || other < 100) {
      error = "Wymiar musi pozostawić co najmniej 100 mm dla obu segmentów.";
      return;
    }
    if (
      (selected.content !== "empty" || selected.front) &&
      !window.confirm(
        "Podział usunie zawartość i front tego segmentu. Kontynuować?",
      )
    ) {
      return;
    }
    const first = newLeaf();
    const second = newLeaf();
    cabinet = {
      ...cabinet,
      root: updateSegment(cabinet.root, selectedId, () => ({
        type: "split",
        id: crypto.randomUUID(),
        direction,
        measuredSegment,
        dimensionMm,
        first,
        second,
      })),
    };
    selectedId = first.id;
    interiorMode = false;
  }

  function updateSplitDimension(
    measuredSegment: "first" | "second",
    dimensionMm: number,
  ): void {
    cabinet = {
      ...cabinet,
      root: updateSegment(cabinet.root, selectedId, (segment) =>
        segment.type === "split"
          ? { ...segment, measuredSegment, dimensionMm }
          : segment,
      ),
    };
  }

  function removeSplit(): void {
    if (
      selected?.type !== "split" ||
      !window.confirm(
        "Usunięcie podziału usunie również konfigurację segmentów potomnych. Kontynuować?",
      )
    ) {
      return;
    }
    const leaf = newLeaf();
    cabinet = {
      ...cabinet,
      root: updateSegment(cabinet.root, selectedId, () => leaf),
    };
    selectedId = leaf.id;
    interiorMode = false;
  }

  async function save(): Promise<void> {
    if (busy || moduleBusy) return;
    error = "";
    notice = "";
    if (!projectName.trim()) {
      error = "Wpisz nazwę projektu.";
      return;
    }
    if (validationError) {
      error = validationError;
      return;
    }
    projectLoadRequest += 1;
    busy = true;
    try {
      const submittedDraft = JSON.stringify({ name: projectName, cabinet });
      const input = { name: projectName.trim(), cabinet };
      const saved = projectId
        ? await projectsApi.update(projectId, input)
        : await projectsApi.create(input);
      projectId = saved.id;
      if (JSON.stringify({ name: projectName, cabinet }) === submittedDraft) {
        projectName = saved.name;
        cabinet = saved.cabinet;
      }
      savedSnapshot = JSON.stringify({
        name: saved.name,
        cabinet: saved.cabinet,
      });
      notice = "Projekt zapisany.";
      await refreshProjects();
    } catch (reason) {
      error =
        reason instanceof Error
          ? reason.message
          : "Nie udało się zapisać projektu.";
    } finally {
      busy = false;
    }
  }

  async function loadProject(id: string): Promise<void> {
    if (!id || busy || moduleBusy) return;
    if (
      dirty &&
      !window.confirm("Masz niezapisane zmiany. Otworzyć inny projekt?")
    ) {
      return;
    }
    const requestId = ++projectLoadRequest;
    const draftAtStart = JSON.stringify({ name: projectName, cabinet });
    error = "";
    try {
      const loaded = await projectsApi.get(id);
      if (requestId !== projectLoadRequest) return;
      if (
        JSON.stringify({ name: projectName, cabinet }) !== draftAtStart &&
        !window.confirm(
          "Konfiguracja zmieniła się podczas wczytywania. Odrzucić te zmiany?",
        )
      ) {
        return;
      }
      projectId = loaded.id;
      projectName = loaded.name;
      cabinet = loaded.cabinet;
      selectedId = loaded.cabinet.root.id;
      hiddenFrontIds = new Set();
      savedSnapshot = JSON.stringify({
        name: loaded.name,
        cabinet: loaded.cabinet,
      });
      interiorMode = false;
      notice = "Projekt wczytany.";
    } catch (reason) {
      if (requestId !== projectLoadRequest) return;
      error =
        reason instanceof Error
          ? reason.message
          : "Nie udało się otworzyć projektu.";
    }
  }

  async function deleteProject(): Promise<void> {
    if (
      !projectId ||
      busy ||
      moduleBusy ||
      !window.confirm("Usunąć zapisany projekt?")
    )
      return;
    projectLoadRequest += 1;
    try {
      await projectsApi.remove(projectId);
      projectId = "";
      projectName = "Nowa zabudowa";
      cabinet = newCabinet();
      selectedId = cabinet.root.id;
      hiddenFrontIds = new Set();
      savedSnapshot = JSON.stringify({ name: projectName, cabinet });
      await refreshProjects();
      notice = "Projekt usunięty.";
    } catch (reason) {
      error =
        reason instanceof Error
          ? reason.message
          : "Nie udało się usunąć projektu.";
    }
  }

  async function applyModule(moduleId: string): Promise<void> {
    if (busy || moduleBusy) return;
    if (
      dirty &&
      !window.confirm("Masz niezapisane zmiany. Zastąpić bieżącą konfigurację?")
    ) {
      return;
    }
    projectLoadRequest += 1;
    const draftAtStart = JSON.stringify({ name: projectName, cabinet });
    moduleBusy = true;
    error = "";
    try {
      const generated = await plannerApi.generate(moduleId, {
        width: cabinet.width,
        height: cabinet.height,
        depth: cabinet.depth,
        panelThickness: cabinet.panelThickness,
        frontGap: cabinet.frontGap,
        shelfCount,
        drawerCount,
      });
      if (
        JSON.stringify({ name: projectName, cabinet }) !== draftAtStart &&
        !window.confirm(
          "Konfiguracja zmieniła się podczas generowania modułu. Zastąpić ją wynikiem?",
        )
      ) {
        return;
      }
      cabinet = generated;
      selectedId = cabinet.root.id;
      projectId = "";
      projectName = "Nowa zabudowa";
      savedSnapshot = JSON.stringify({
        name: projectName,
        cabinet: initialCabinet,
      });
      interiorMode = false;
      hiddenFrontIds = new Set();
      notice = "Wygenerowano konfigurację modułu.";
    } catch (reason) {
      error =
        reason instanceof Error
          ? reason.message
          : "Nie udało się wygenerować modułu.";
    } finally {
      moduleBusy = false;
    }
  }

  function changeFrontVisibility(frontVisible: boolean): void {
    if (selected?.type !== "leaf" || !selected.front) return;
    const updated = new Set(hiddenFrontIds);
    if (frontVisible) updated.delete(selectedId);
    else updated.add(selectedId);
    hiddenFrontIds = updated;
  }

  function toggleAllFronts(): void {
    hiddenFrontIds = hideAllFronts
      ? new Set()
      : new Set(frontLeaves.map((leaf) => leaf.id));
  }

  function changeEdge(itemId: string, edgeIndex: number, value: string): void {
    const item = cutList?.items.find((entry) => entry.id === itemId);
    if (!item) return;
    const edges: EdgeConfiguration = [...item.edges];
    if (!value) {
      edges[edgeIndex] = null;
    } else {
      const [code, thickness] = value.split(":");
      edges[edgeIndex] = { code, thicknessMm: Number(thickness) };
    }
    cabinet = {
      ...cabinet,
      edgeOverrides: {
        ...cabinet.edgeOverrides,
        ...Object.fromEntries(
          (item.memberIds.length ? item.memberIds : [item.id]).map((id) => [
            id,
            edges,
          ]),
        ),
      },
    };
  }

  function exportCsv(): void {
    if (!cutList) return;
    const csv = createCutListCsv(cutList);
    const url = URL.createObjectURL(
      new Blob([csv], { type: "text/csv;charset=utf-8" }),
    );
    const link = document.createElement("a");
    link.href = url;
    link.download = "formatki-i-okleiny.csv";
    link.click();
    window.setTimeout(() => URL.revokeObjectURL(url), 0);
  }

  $effect(() => {
    void refreshProjects();
    void plannerApi
      .modules()
      .then((catalog) => (modules = catalog))
      .catch((reason: unknown) => {
        error =
          reason instanceof Error
            ? reason.message
            : "Nie udało się pobrać katalogu modułów.";
      });
  });

  $effect(() => {
    const snapshot = cabinet;
    cutList = undefined;
    if (validationError) {
      return;
    }
    let cancelled = false;
    cutListError = "";
    void plannerApi
      .previewCutList(snapshot)
      .then((result) => {
        if (!cancelled) cutList = result;
      })
      .catch((reason: unknown) => {
        if (!cancelled) {
          cutListError =
            reason instanceof Error
              ? reason.message
              : "Nie udało się wyliczyć formatek.";
        }
      });
    return () => {
      cancelled = true;
    };
  });
</script>

<main class="app-shell">
  <header class="topbar">
    <a class="brand" href="/" aria-label="Forma — strona główna"
      ><span class="brand-mark">f.</span> forma</a
    >
    <div class="top-actions">
      <span class="saved-state"
        >{dirty
          ? "Niezapisane zmiany"
          : projectId
            ? "Zapisany projekt"
            : "Nowy projekt"}</span
      >
      <button
        class="save-button"
        disabled={busy || moduleBusy || !!validationError}
        onclick={save}>{busy ? "Zapisywanie…" : "Zapisz projekt"}</button
      >
    </div>
  </header>

  <section class="intro">
    <div>
      <p class="eyebrow">PROJEKTANT ZABUDOWY · 2D</p>
      <h1>Twoja przestrzeń,<br /><em>dobrze zaprojektowana.</em></h1>
    </div>
    <p class="intro-copy">
      Skonfiguruj wymiary, podziel wnętrze i dopasuj układ do swoich potrzeb.
    </p>
  </section>

  <div class="workspace" class:sidebar-collapsed={sidebarCollapsed}>
    {#if !sidebarCollapsed}
      <aside class="panel left-panel" aria-label="Katalog modułów i projekty">
        <div class="panel-heading">
          <span class="step">01</span>
          <h2>Moduły szaf</h2>
        </div>
        <div class="module-list">
          {#each modules as module (module.id)}
            <button
              class="module-card"
              disabled={moduleBusy}
              onclick={() => void applyModule(module.id)}
            >
              <svg class="module-sketch" viewBox="0 0 34 42" aria-hidden="true">
                <rect x="3" y="2" width="28" height="38" rx="2" />
                {#if module.id === "mixed"}
                  <line x1="17" y1="3" x2="17" y2="39" />
                  <line x1="18" y1="25" x2="30" y2="25" />
                  <line x1="18" y1="32" x2="30" y2="32" />
                {:else if module.id === "drawers"}
                  <line x1="4" y1="12" x2="30" y2="12" />
                  <line x1="4" y1="22" x2="30" y2="22" />
                  <line x1="4" y1="32" x2="30" y2="32" />
                {:else}
                  <line x1="4" y1="14" x2="30" y2="14" />
                  <line x1="4" y1="26" x2="30" y2="26" />
                {/if}
              </svg>
              <span>
                <strong>{module.name}</strong>
                <small>{module.description}</small>
                <small
                  >Parametry: {module.parameters
                    .map((item) => item.label)
                    .join(", ")}</small
                >
              </span>
            </button>
          {/each}
        </div>
        <label class="field-label"
          >Początkowa liczba półek
          <input
            type="number"
            min="0"
            max="20"
            value={shelfCount}
            oninput={(event) =>
              (shelfCount = Number(event.currentTarget.value))}
          />
        </label>
        <label class="field-label"
          >Początkowa liczba szuflad
          <input
            type="number"
            min="0"
            max="20"
            value={drawerCount}
            oninput={(event) =>
              (drawerCount = Number(event.currentTarget.value))}
          />
        </label>
        <div class="separator"></div>
        <div class="panel-heading">
          <span class="step">02</span>
          <h2>Projekt</h2>
        </div>
        <label class="field-label"
          >Nazwa projektu
          <input
            value={projectName}
            maxlength="100"
            oninput={(event) => (projectName = event.currentTarget.value)}
          />
        </label>
        <label class="field-label"
          >Otwórz zapisany
          <select
            value={projectId}
            onchange={(event) => void loadProject(event.currentTarget.value)}
          >
            <option value="">Wybierz projekt…</option>
            {#each projects as project (project.id)}
              <option value={project.id}>{project.name}</option>
            {/each}
          </select>
        </label>
        {#if projectId}<button class="delete-button" onclick={deleteProject}
            >Usuń projekt</button
          >{/if}
        <div class="separator"></div>
        <div class="panel-heading">
          <span class="step">03</span>
          <h2>Wymiary</h2>
        </div>
        <DimensionForm {cabinet} onChange={changeDimension} />
        <label class="field-label"
          >Materiał
          <input
            value={cabinet.material}
            maxlength="100"
            oninput={(event) =>
              (cabinet = { ...cabinet, material: event.currentTarget.value })}
          />
        </label>
      </aside>
    {/if}

    <section class="canvas-panel" aria-label="Podgląd zabudowy">
      <div class="canvas-toolbar">
        <button
          class="toolbar-button"
          aria-expanded={!sidebarCollapsed}
          aria-label={sidebarCollapsed ? "Pokaż katalog" : "Ukryj katalog"}
          onclick={() => (sidebarCollapsed = !sidebarCollapsed)}
          >{sidebarCollapsed ? "Pokaż moduły" : "Ukryj moduły"}</button
        >
        <span class="status-dot"></span>
        <span>{interiorMode ? "WNĘTRZE" : "PODGLĄD NA ŻYWO"} · MM</span>
        <button
          class="toolbar-button"
          onclick={() => (interiorMode = !interiorMode)}
          disabled={!selectedLayout}
          >{interiorMode ? "Cała szafa" : "Powiększ wnętrze"}</button
        >
        <button class="toolbar-button" onclick={toggleAllFronts}
          >{hideAllFronts ? "Pokaż fronty" : "Ukryj fronty"}</button
        >
      </div>
      <div class="canvas">
        <CabinetPreview
          {cabinet}
          {selectedId}
          {interiorMode}
          {hiddenFrontIds}
          onSelect={(id) => {
            selectedId = id;
            interiorMode = true;
          }}
        />
      </div>
    </section>

    <aside class="panel right-panel">
      <div class="panel-heading">
        <span class="step">04</span>
        <h2>Wnętrze i segment</h2>
      </div>
      <SegmentEditor
        segment={selected}
        dimensions={{
          width: selectedLayout?.width ?? 0,
          height: selectedLayout?.height ?? 0,
        }}
        panelThickness={cabinet.panelThickness}
        frontVisible={selected?.type === "leaf" &&
          !hiddenFrontIds.has(selected.id)}
        onSplit={split}
        onRemoveSplit={removeSplit}
        onDimension={updateSplitDimension}
        onContent={changeContent}
        onCount={(count) => {
          cabinet = {
            ...cabinet,
            root: updateSegment(cabinet.root, selectedId, (segment) =>
              segment.type === "leaf" ? { ...segment, count } : segment,
            ),
          };
        }}
        onFront={(front) => {
          if (
            !front &&
            selected?.type === "leaf" &&
            !window.confirm("Usunąć front z konfiguracji produkcyjnej?")
          ) {
            return;
          }
          cabinet = {
            ...cabinet,
            root: updateSegment(cabinet.root, selectedId, (segment) =>
              segment.type === "leaf" ? { ...segment, front } : segment,
            ),
          };
          const updated = new Set(hiddenFrontIds);
          updated.delete(selectedId);
          hiddenFrontIds = updated;
        }}
        onFrontVisible={changeFrontVisibility}
      />
      <div class="legend">
        <span><i class="legend-frame"></i> Korpus</span>
        <span><i class="legend-front"></i> Front (w projekcie)</span>
      </div>
    </aside>
  </div>

  <section class="cut-list-section" aria-labelledby="cut-list-heading">
    <div class="cut-list-heading">
      <div>
        <p class="eyebrow">PRODUKCJA</p>
        <h2 id="cut-list-heading">Formatki i okleiny</h2>
      </div>
      <div class="cut-list-actions">
        <button class="toolbar-button" onclick={exportCsv} disabled={!cutList}
          >Eksport CSV</button
        >
        <button class="toolbar-button" onclick={() => window.print()}
          >Drukuj</button
        >
      </div>
    </div>
    {#if cutListError}
      <p class="message-inline error" role="alert">{cutListError}</p>
    {:else if cutList}
      <p class="cut-list-summary">
        {cutList.totalItems} elementów · {cutList.totalAreaM2.toFixed(2)} m² płyty
      </p>
      <div class="table-scroll">
        <table>
          <thead>
            <tr>
              <th>Nazwa / segment</th><th>Kategoria</th>
              <th>Długość gotowa</th><th>Długość płyty</th>
              <th>Szerokość gotowa</th><th>Szerokość płyty</th>
              <th>Grubość</th><th>Materiał</th><th>Ilość</th>
              <th>Przód</th><th>Tył</th><th>Lewo</th><th>Prawo</th>
            </tr>
          </thead>
          <tbody>
            {#each cutList.items as item (item.id)}
              <tr>
                <td>
                  {item.name}
                  <small>{item.sourceSegment}</small>
                  <small>{item.memberIds.join(", ")}</small>
                </td>
                <td>{item.category}</td>
                <td>{item.lengthMm} mm</td>
                <td>{item.substrateLengthMm} mm</td>
                <td>{item.widthMm} mm</td>
                <td>{item.substrateWidthMm} mm</td>
                <td>{item.thicknessMm} mm</td>
                <td>{item.material}</td>
                <td>{item.quantity}</td>
                {#each item.edges as edge, index}
                  <td>
                    <label class="edge-select">
                      <span class="visually-hidden"
                        >Okleina krawędzi {["przód", "tył", "lewa", "prawej"][
                          index
                        ]}</span
                      >
                      <select
                        value={edge ? `${edge.code}:${edge.thicknessMm}` : ""}
                        onchange={(event) =>
                          changeEdge(item.id, index, event.currentTarget.value)}
                      >
                        <option value="">Brak</option>
                        <option value="ABS:1">ABS 1 mm</option>
                        <option value="ABS:2">ABS 2 mm</option>
                        <option value="PVC:2">PVC 2 mm</option>
                      </select>
                    </label>
                  </td>
                {/each}
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
      <h3>Zestawienie oklein</h3>
      {#if cutList.edgeSummary.length}
        <ul class="edge-summary">
          {#each cutList.edgeSummary as edge (`${edge.code}-${edge.thicknessMm}`)}
            <li>
              {edge.code}
              {edge.thicknessMm} mm: {edge.lengthM.toFixed(2)} m, {edge.edgeCount}
              krawędzi
            </li>
          {/each}
        </ul>
      {:else}
        <p>Brak krawędzi wymagających okleinowania.</p>
      {/if}
    {:else}
      <p>Rozpis zostanie wyliczony po poprawieniu konfiguracji.</p>
    {/if}
  </section>

  {#if error}<p class="message error" role="alert">{error}</p>{/if}
  {#if notice}<p class="message success" role="status">{notice}</p>{/if}
  {#if validationError}<p class="message error" role="alert">
      {validationError}
    </p>{/if}
  <footer>
    <span>FORMA STUDIO</span><span
      >Projektowanie zaczyna się od dobrego planu.</span
    >
  </footer>
</main>
