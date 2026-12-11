<script lang="ts">
  import CabinetFinishForm from "$lib/components/CabinetFinishForm.svelte";
  import CabinetPreview from "$lib/components/CabinetPreview.svelte";
  import DimensionForm from "$lib/components/DimensionForm.svelte";
  import SegmentEditor from "$lib/components/SegmentEditor.svelte";
  import { plannerApi, type CutList } from "$lib/api/planner";
  import { projectsApi } from "$lib/api/projects";
  import { calculateLayout } from "$lib/domain/layout";
  import { createCutListCsv } from "$lib/domain/cutListCsv";
  import {
    DEFAULT_CONTENT_COUNT,
    findSegment,
    newBox,
    newCabinet,
    newLeaf,
    updateBox,
    updateSegment,
    validateCabinet,
    type Cabinet,
    type CabinetBox,
    type ContentKind,
    type DrawerSystem,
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
  let selectedBoxId = $state(initialCabinet.boxes[0]?.id ?? "");
  let selectedId = $state(initialCabinet.boxes[0]?.root.id ?? "");
  let projectId = $state("");
  let projectLoadRequest = 0;
  let projects = $state<Project[]>([]);
  let error = $state("");
  let notice = $state("");
  let busy = $state(false);
  let interiorMode = $state(false);
  let hiddenFrontIds = $state<Set<string>>(new Set());
  let cutList = $state<CutList>();
  let cutListError = $state("");

  let selectedBox = $derived(
    cabinet.boxes.find((box) => box.id === selectedBoxId) ?? cabinet.boxes[0],
  );
  let selected = $derived(
    selectedBox ? findSegment(selectedBox.root, selectedId) : undefined,
  );
  let selectedBoxLayout = $derived(
    selectedBox ? calculateLayout(selectedBox) : undefined,
  );
  let selectedLayout = $derived(
    selectedBoxLayout?.leaves.find((leaf) => leaf.id === selectedId) ??
      selectedBoxLayout?.splits.find((split) => split.id === selectedId),
  );
  let frontLeaves = $derived(
    cabinet.boxes.flatMap((box) =>
      calculateLayout(box).leaves.filter((leaf) => leaf.front),
    ),
  );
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
    key: "width" | "height" | "depth" | "panelThickness" | "frontGap",
    value: number,
  ): void {
    if (!selectedBox) return;
    cabinet = updateBox(cabinet, selectedBox.id, (box) => ({
      ...box,
      [key]: value,
    }));
  }

  function changeCarcassJoin(value: CabinetBox["carcassJoin"]): void {
    if (!selectedBox) return;
    cabinet = updateBox(cabinet, selectedBox.id, (box) => ({
      ...box,
      carcassJoin: value,
    }));
  }

  function nextBoxName(): string {
    const highest = cabinet.boxes.reduce((maximum, box) => {
      const match = /^BOX (\d+)$/.exec(box.name.trim());
      return match ? Math.max(maximum, Number(match[1])) : maximum;
    }, 0);
    return `BOX ${highest + 1}`;
  }

  function addBox(): void {
    if (cabinet.boxes.length >= 20) {
      error = "Możliwość dodania maksymalnie 20 modułów BOX.";
      return;
    }
    const template = selectedBox ?? cabinet.boxes[0];
    const box = newBox(nextBoxName(), {
      width: template?.width ?? 2000,
      height: template?.height ?? 2400,
      depth: template?.depth ?? 600,
      panelThickness: template?.panelThickness ?? 18,
      frontGap: template?.frontGap ?? 2,
    });
    cabinet = { ...cabinet, boxes: [...cabinet.boxes, box] };
    selectedBoxId = box.id;
    selectedId = box.root.id;
    interiorMode = false;
    notice = `Dodano ${box.name}.`;
  }

  function addBoxAbove(): void {
    if (!selectedBox) return;
    if (cabinet.boxes.length >= 20) {
      error = "Możliwość dodania maksymalnie 20 modułów BOX.";
      return;
    }
    const box = newBox(
      nextBoxName(),
      {
        width: selectedBox.width,
        height: 600,
        depth: selectedBox.depth,
        panelThickness: selectedBox.panelThickness,
        frontGap: selectedBox.frontGap,
      },
      { stackedOnBoxId: selectedBox.id, carcassJoin: selectedBox.carcassJoin },
    );
    cabinet = { ...cabinet, boxes: [...cabinet.boxes, box] };
    selectedBoxId = box.id;
    selectedId = box.root.id;
    interiorMode = false;
    notice = `Dodano ${box.name} nad ${selectedBox.name}.`;
  }

  function removeBox(): void {
    if (cabinet.boxes.length <= 1 || !selectedBox) return;
    if (
      !window.confirm(
        `Usunąć ${selectedBox.name} wraz z jego segmentami i frontami?`,
      )
    ) {
      return;
    }
    const removed = selectedBox;
    const index = cabinet.boxes.findIndex((box) => box.id === removed.id);
    const nextBox = cabinet.boxes[index + 1] ?? cabinet.boxes[index - 1];
    if (!nextBox) return;
    cabinet = {
      ...cabinet,
      boxes: cabinet.boxes
        .filter((box) => box.id !== removed.id)
        .map((box) =>
          box.stackedOnBoxId === removed.id
            ? { ...box, stackedOnBoxId: removed.stackedOnBoxId }
            : box,
        ),
    };
    selectedBoxId = nextBox.id;
    selectedId = nextBox.root.id;
    interiorMode = false;
    notice = "Moduł BOX został usunięty.";
  }

  function selectBox(box: CabinetBox): void {
    selectedBoxId = box.id;
    selectedId = box.root.id;
    interiorMode = false;
  }

  function changeContent(content: ContentKind): void {
    if (!selectedBox) return;
    cabinet = updateBox(cabinet, selectedBox.id, (box) => ({
      ...box,
      root: updateSegment(box.root, selectedId, (segment) => {
        if (segment.type !== "leaf") return segment;
        const count =
          content === "empty"
            ? 0
            : segment.count === 0
              ? DEFAULT_CONTENT_COUNT
              : segment.count;
        return { ...segment, content, count };
      }),
    }));
  }

  function changeDrawerConfiguration(
    system: DrawerSystem,
    sideHeight: string,
    runnerLengthMm: number,
  ): void {
    if (!selectedBox) return;
    cabinet = updateBox(cabinet, selectedBox.id, (box) => ({
      ...box,
      root: updateSegment(box.root, selectedId, (segment) =>
        segment.type === "leaf"
          ? {
              ...segment,
              drawerSystem: system,
              drawerSideHeight: sideHeight,
              drawerRunnerLengthMm: runnerLengthMm,
            }
          : segment,
      ),
    }));
  }

  function changePlinth(heightMm: number): void {
    cabinet = { ...cabinet, plinthHeightMm: heightMm };
  }

  function changeFiller(
    side: "left" | "right" | "top",
    enabled: boolean,
  ): void {
    const value = enabled ? 50 : null;
    cabinet = {
      ...cabinet,
      ...(side === "left" ? { leftFillerMm: value } : {}),
      ...(side === "right" ? { rightFillerMm: value } : {}),
      ...(side === "top" ? { topFillerMm: value } : {}),
    };
  }

  function changeFillerDimension(
    side: "left" | "right" | "top",
    valueMm: number,
  ): void {
    cabinet = {
      ...cabinet,
      ...(side === "left" ? { leftFillerMm: valueMm } : {}),
      ...(side === "right" ? { rightFillerMm: valueMm } : {}),
      ...(side === "top" ? { topFillerMm: valueMm } : {}),
    };
  }

  function split(
    direction: SplitDirection,
    measuredSegment: "first" | "second",
    dimensionMm: number,
  ): void {
    if (!selectedBox || selected?.type !== "leaf") return;
    const available =
      (direction === "vertical"
        ? selectedLayout?.width
        : selectedLayout?.height) ?? 0;
    const other = available - selectedBox.panelThickness - dimensionMm;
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
    cabinet = updateBox(cabinet, selectedBox.id, (box) => ({
      ...box,
      root: updateSegment(box.root, selectedId, () => ({
        type: "split",
        id: crypto.randomUUID(),
        direction,
        measuredSegment,
        dimensionMm,
        first,
        second,
      })),
    }));
    selectedId = first.id;
    interiorMode = false;
  }

  function updateSplitDimension(
    measuredSegment: "first" | "second",
    dimensionMm: number,
  ): void {
    if (!selectedBox) return;
    cabinet = updateBox(cabinet, selectedBox.id, (box) => ({
      ...box,
      root: updateSegment(box.root, selectedId, (segment) =>
        segment.type === "split"
          ? { ...segment, measuredSegment, dimensionMm }
          : segment,
      ),
    }));
  }

  function removeSplit(): void {
    if (
      !selectedBox ||
      selected?.type !== "split" ||
      !window.confirm(
        "Usunięcie podziału usunie również konfigurację segmentów potomnych. Kontynuować?",
      )
    ) {
      return;
    }
    const leaf = newLeaf();
    cabinet = updateBox(cabinet, selectedBox.id, (box) => ({
      ...box,
      root: updateSegment(box.root, selectedId, () => leaf),
    }));
    selectedId = leaf.id;
    interiorMode = false;
  }

  async function save(): Promise<void> {
    if (busy) return;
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
        selectedBoxId = saved.cabinet.boxes[0]?.id ?? selectedBoxId;
        selectedId = saved.cabinet.boxes[0]?.root.id ?? selectedId;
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
    if (!id || busy) return;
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
      selectedBoxId = loaded.cabinet.boxes[0]?.id ?? "";
      selectedId = loaded.cabinet.boxes[0]?.root.id ?? "";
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
    if (!projectId || busy || !window.confirm("Usunąć zapisany projekt?")) {
      return;
    }
    projectLoadRequest += 1;
    try {
      await projectsApi.remove(projectId);
      projectId = "";
      projectName = "Nowa zabudowa";
      cabinet = newCabinet();
      selectedBoxId = cabinet.boxes[0]?.id ?? "";
      selectedId = cabinet.boxes[0]?.root.id ?? "";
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
  });

  $effect(() => {
    const snapshot = cabinet;
    cutList = undefined;
    if (validationError) return;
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
        disabled={busy || !!validationError}
        onclick={save}>{busy ? "Zapisywanie…" : "Zapisz projekt"}</button
      >
    </div>
  </header>

  <div class="workspace">
    <aside class="panel left-panel" aria-label="Moduły BOX i projekt">
      <div class="panel-heading">
        <h2>Moduły BOX</h2>
      </div>
      <div class="box-list">
        {#each cabinet.boxes as box (box.id)}
          <button
            class="box-card"
            class:active={box.id === selectedBoxId}
            aria-current={box.id === selectedBoxId ? "true" : undefined}
            onclick={() => selectBox(box)}
          >
            <strong>{box.name}</strong>
            <small>{box.width} × {box.height} × {box.depth} mm</small>
          </button>
        {/each}
      </div>
      <button class="add-box-button" onclick={addBox}
        >+ Dodaj pusty BOX obok</button
      >
      <button class="add-box-button secondary" onclick={addBoxAbove}
        >+ Dodaj pusty BOX nad wybranym</button
      >
      {#if cabinet.boxes.length > 1}
        <button class="delete-button" onclick={removeBox}
          >Usuń {selectedBox?.name ?? "wybrany BOX"}</button
        >
      {/if}
      <div class="separator"></div>
      {#if selectedBox}
        <div class="panel-heading">
          <h2>Wymiary {selectedBox.name}</h2>
        </div>
        <DimensionForm
          box={selectedBox}
          onChange={changeDimension}
          onCarcassJoin={changeCarcassJoin}
        />
      {/if}
      <div class="separator"></div>
      <CabinetFinishForm
        {cabinet}
        onPlinth={changePlinth}
        onFillerToggle={changeFiller}
        onFillerDimension={changeFillerDimension}
      />
      <label class="field-label"
        >Materiał
        <input
          value={cabinet.material}
          maxlength="100"
          oninput={(event) =>
            (cabinet = { ...cabinet, material: event.currentTarget.value })}
        />
      </label>
      <div class="separator"></div>
      <div class="panel-heading">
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
    </aside>

    <section class="canvas-panel" aria-label="Podgląd zabudowy">
      <div class="canvas-toolbar">
        <span class="status-dot"></span>
        <span>{interiorMode ? "WNĘTRZE" : "PODGLĄD NA ŻYWO"} · MM</span>
        <button
          class="toolbar-button"
          onclick={() => (interiorMode = !interiorMode)}
          disabled={!selectedLayout}
          >{interiorMode ? "Cała zabudowa" : "Powiększ wnętrze"}</button
        >
        <button class="toolbar-button" onclick={toggleAllFronts}
          >{hideAllFronts ? "Pokaż fronty" : "Ukryj fronty"}</button
        >
      </div>
      <div class="canvas">
        <CabinetPreview
          {cabinet}
          {selectedBoxId}
          {selectedId}
          {interiorMode}
          {hiddenFrontIds}
          onSelect={(boxId, segmentId) => {
            selectedBoxId = boxId;
            selectedId = segmentId;
          }}
        />
      </div>
    </section>

    <aside class="panel right-panel">
      <div class="panel-heading">
        <h2>Wnętrze i segment</h2>
      </div>
      <SegmentEditor
        segment={selected}
        dimensions={{
          width: selectedLayout?.width ?? 0,
          height: selectedLayout?.height ?? 0,
        }}
        boxDepth={selectedBox?.depth ?? 0}
        panelThickness={selectedBox?.panelThickness ?? 18}
        frontGap={selectedBox?.frontGap ?? 2}
        frontVisible={selected?.type === "leaf" &&
          !hiddenFrontIds.has(selected.id)}
        onSplit={split}
        onRemoveSplit={removeSplit}
        onDimension={updateSplitDimension}
        onContent={changeContent}
        onCount={(count) => {
          if (!selectedBox) return;
          cabinet = updateBox(cabinet, selectedBox.id, (box) => ({
            ...box,
            root: updateSegment(box.root, selectedId, (segment) =>
              segment.type === "leaf" ? { ...segment, count } : segment,
            ),
          }));
        }}
        onDrawerConfiguration={changeDrawerConfiguration}
        onFront={(front) => {
          if (
            !front &&
            selected?.type === "leaf" &&
            !window.confirm("Usunąć front z konfiguracji produkcyjnej?")
          ) {
            return;
          }
          if (!selectedBox) return;
          cabinet = updateBox(cabinet, selectedBox.id, (box) => ({
            ...box,
            root: updateSegment(box.root, selectedId, (segment) =>
              segment.type === "leaf" ? { ...segment, front } : segment,
            ),
          }));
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
                        >Okleina krawędzi {["przód", "tył", "lewa", "prawa"][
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
</main>
