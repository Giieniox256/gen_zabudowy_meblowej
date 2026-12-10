import type { Project, ProjectInput } from "../domain/model";
import type { CutList } from "./planner";

const endpoint = "/api/projects";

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
  if (response.status === 204) return undefined as T;
  return (await response.json()) as T;
}

export const projectsApi = {
  list: () => request<Project[]>(endpoint),
  get: (id: string) =>
    request<Project>(`${endpoint}/${encodeURIComponent(id)}`),
  create: (input: ProjectInput) =>
    request<Project>(endpoint, { method: "POST", body: JSON.stringify(input) }),
  update: (id: string, input: ProjectInput) =>
    request<Project>(`${endpoint}/${encodeURIComponent(id)}`, {
      method: "PUT",
      body: JSON.stringify(input),
    }),
  remove: (id: string) =>
    request<void>(`${endpoint}/${encodeURIComponent(id)}`, {
      method: "DELETE",
    }),
  cutList: (id: string) =>
    request<CutList>(`${endpoint}/${encodeURIComponent(id)}/cut-list`),
};
