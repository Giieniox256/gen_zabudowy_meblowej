<script lang="ts">
  import CabinetPreview from "$lib/components/CabinetPreview.svelte";
  import DimensionForm from "$lib/components/DimensionForm.svelte";
  import SegmentEditor from "$lib/components/SegmentEditor.svelte";
  import { projectsApi } from "$lib/api/projects";
  import {
    findSegment,
    newCabinet,
    newLeaf,
    updateSegment,
    validateCabinet,
    type Cabinet,
    type Project,
  } from "$lib/domain/model";
  import type { SplitDirection } from "$lib/domain/model";
  import { calculateLayout } from "$lib/domain/layout";

  const initialCabinet = newCabinet();
  let projectName = $state("Nowa zabudowa");
  let cabinet = $state<Cabinet>(initialCabinet);
  let selectedId = $state(initialCabinet.root.id);
  let projectId = $state("");
  let projects = $state<Project[]>([]);
  let error = $state("");
  let notice = $state("");
  let busy = $state(false);
  let selected = $derived(findSegment(cabinet.root, selectedId));
  let selectedLayout = $derived(
    calculateLayout(cabinet).leaves.find((leaf) => leaf.id === selectedId) ??
      calculateLayout(cabinet).splits.find((split) => split.id === selectedId),
  );
  let validationError = $derived(validateCabinet(cabinet));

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
  }

  function split(direction: SplitDirection, ratio: number): void {
    if (selected?.type !== "leaf") return;
    if (
      (selected.content !== "empty" || selected.front) &&
      !window.confirm(
        "Podział usunie zawartość i front tego segmentu. Kontynuować?",
      )
    )
      return;
    const first = newLeaf();
    const second = newLeaf();
    const splitId = crypto.randomUUID();
    cabinet = {
      ...cabinet,
      root: updateSegment(cabinet.root, selectedId, () => ({
        type: "split",
        id: splitId,
        direction,
        ratio,
        first,
        second,
      })),
    };
    selectedId = first.id;
  }

  function removeSplit(): void {
    if (
      selected?.type !== "split" ||
      !window.confirm(
        "Usunięcie podziału usunie również konfigurację segmentów potomnych. Kontynuować?",
      )
    )
      return;
    const leaf = newLeaf();
    cabinet = {
      ...cabinet,
      root: updateSegment(cabinet.root, selectedId, () => leaf),
    };
    selectedId = leaf.id;
  }

  async function save(): Promise<void> {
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
    busy = true;
    try {
      const input = { name: projectName.trim(), cabinet };
      const saved = projectId
        ? await projectsApi.update(projectId, input)
        : await projectsApi.create(input);
      projectId = saved.id;
      projectName = saved.name;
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
    if (!id) return;
    error = "";
    try {
      const loaded = await projectsApi.get(id);
      projectId = loaded.id;
      projectName = loaded.name;
      cabinet = loaded.cabinet;
      selectedId = loaded.cabinet.root.id;
      notice = "Projekt wczytany.";
    } catch (reason) {
      error =
        reason instanceof Error
          ? reason.message
          : "Nie udało się otworzyć projektu.";
    }
  }

  async function deleteProject(): Promise<void> {
    if (!projectId || !window.confirm("Usunąć zapisany projekt?")) return;
    try {
      await projectsApi.remove(projectId);
      projectId = "";
      projectName = "Nowa zabudowa";
      cabinet = newCabinet();
      selectedId = cabinet.root.id;
      await refreshProjects();
      notice = "Projekt usunięty.";
    } catch (reason) {
      error =
        reason instanceof Error
          ? reason.message
          : "Nie udało się usunąć projektu.";
    }
  }

  $effect(() => {
    void refreshProjects();
  });
</script>

<main class="app-shell">
  <header class="topbar">
    <a class="brand" href="/" aria-label="Forma — strona główna"
      ><span class="brand-mark">f.</span> forma</a
    >
    <div class="top-actions">
      <span class="saved-state"
        >{projectId ? "Zapisany projekt" : "Nowy projekt"}</span
      >
      <button
        class="save-button"
        disabled={busy || !!validationError}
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

  <div class="workspace">
    <aside class="panel left-panel">
      <div class="panel-heading">
        <span class="step">01</span>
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
        <span class="step">02</span>
        <h2>Wymiary</h2>
      </div>
      <DimensionForm {cabinet} onChange={changeDimension} />
      <p class="hint">
        Głębokość zapisujemy w projekcie. Widok pokazuje zabudowę od frontu.
      </p>
    </aside>

    <section class="canvas-panel" aria-label="Podgląd zabudowy">
      <div class="canvas-toolbar">
        <div><span class="status-dot"></span> Podgląd na żywo</div>
        <span>FRONT · MILIMETRY</span>
      </div>
      <div class="canvas">
        <CabinetPreview
          {cabinet}
          {selectedId}
          onSelect={(id) => (selectedId = id)}
        />
      </div>
    </section>

    <aside class="panel right-panel">
      <div class="panel-heading">
        <span class="step">03</span>
        <h2>Wnętrze</h2>
      </div>
      <SegmentEditor
        segment={selected}
        dimensions={{
          width: selectedLayout?.width ?? 0,
          height: selectedLayout?.height ?? 0,
        }}
        onSplit={split}
        onRemoveSplit={removeSplit}
        onRatio={(ratio) => {
          cabinet = {
            ...cabinet,
            root: updateSegment(cabinet.root, selectedId, (segment) =>
              segment.type === "split" ? { ...segment, ratio } : segment,
            ),
          };
        }}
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
          cabinet = {
            ...cabinet,
            root: updateSegment(cabinet.root, selectedId, (segment) =>
              segment.type === "leaf" ? { ...segment, front } : segment,
            ),
          };
        }}
      />
      <div class="legend">
        <span><i class="legend-frame"></i> Korpus</span>
        <span><i class="legend-front"></i> Front</span>
      </div>
    </aside>
  </div>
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
