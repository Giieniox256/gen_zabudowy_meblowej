import { afterEach, describe, expect, it, vi } from "vitest";
import { projectsApi } from "./projects";

describe("projectsApi", () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("accepts the empty 204 response from project deletion", async () => {
    const fetchMock = vi
      .fn()
      .mockResolvedValue(new Response(null, { status: 204 }));
    vi.stubGlobal("fetch", fetchMock);

    await expect(projectsApi.remove("project-id")).resolves.toBeUndefined();
    expect(fetchMock).toHaveBeenCalledWith(
      "/api/projects/project-id",
      expect.objectContaining({ method: "DELETE" }),
    );
  });
});
