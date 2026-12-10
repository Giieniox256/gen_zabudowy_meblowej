import type { Cabinet, ContentKind } from "../domain/model";

export interface ModuleMetadata {
  id: string;
  name: string;
  description: string;
  defaultContent: ContentKind;
  parameters: Array<{
    id: string;
    label: string;
    min: number;
    max: number;
    default: number;
  }>;
}

export interface ModuleParameters {
  width: number;
  height: number;
  depth: number;
  panelThickness: number;
  frontGap: number;
  shelfCount?: number;
  drawerCount?: number;
}

export interface EdgeBanding {
  code: string;
  thicknessMm: number;
}

export interface CutListItem {
  id: string;
  memberIds: string[];
  name: string;
  sourceSegment: string;
  category: string;
  lengthMm: number;
  widthMm: number;
  substrateLengthMm: number;
  substrateWidthMm: number;
  thicknessMm: number;
  material: string;
  quantity: number;
  grainDirection: string;
  edges: [
    EdgeBanding | null,
    EdgeBanding | null,
    EdgeBanding | null,
    EdgeBanding | null,
  ];
}

export interface EdgeSummary {
  code: string;
  thicknessMm: number;
  lengthM: number;
  edgeCount: number;
}

export interface CutList {
  items: CutListItem[];
  edgeSummary: EdgeSummary[];
  totalAreaM2: number;
  totalItems: number;
}

async function request<T>(url: string, init?: RequestInit): Promise<T> {
  const response = await fetch(url, {
    ...init,
    headers: { "content-type": "application/json", ...init?.headers },
  });
  if (!response.ok) {
    const payload: unknown = await response.json().catch(() => undefined);
    const message =
      typeof payload === "object" &&
      payload !== null &&
      "error" in payload &&
      typeof payload.error === "object" &&
      payload.error !== null &&
      "message" in payload.error &&
      typeof payload.error.message === "string"
        ? payload.error.message
        : "Nie udało się wykonać operacji.";
    throw new Error(message);
  }
  return (await response.json()) as T;
}

export const plannerApi = {
  modules: () => request<ModuleMetadata[]>("/api/modules"),
  generate: (moduleId: string, parameters: ModuleParameters) =>
    request<Cabinet>(`/api/modules/${encodeURIComponent(moduleId)}/generate`, {
      method: "POST",
      body: JSON.stringify(parameters),
    }),
  previewCutList: (cabinet: Cabinet) =>
    request<CutList>("/api/cut-list/preview", {
      method: "POST",
      body: JSON.stringify(cabinet),
    }),
};
