import { describe, expect, it } from "vitest";
import { createCutListCsv } from "./cutListCsv";
import type { CutList } from "$lib/api/planner";

describe("createCutListCsv", () => {
  it("exports UTF-8 Polish data, finished/core dimensions and edge summary", () => {
    const cutList: CutList = {
      items: [
        {
          id: "front-a",
          memberIds: ["front-a", "front-b"],
          name: "Front; sypialnia",
          sourceSegment: "segment-a",
          category: "front",
          lengthMm: 596,
          widthMm: 796,
          substrateLengthMm: 594,
          substrateWidthMm: 794,
          thicknessMm: 18,
          material: "Płyta meblowa",
          quantity: 2,
          grainDirection: "length",
          edges: [{ code: "ABS", thicknessMm: 1 }, null, null, null],
        },
      ],
      edgeSummary: [
        { code: "ABS", thicknessMm: 1, lengthM: 1.192, edgeCount: 2 },
      ],
      totalAreaM2: 0.944,
      totalItems: 2,
    };

    const csv = createCutListCsv(cutList);

    expect(csv.startsWith("\uFEFF")).toBe(true);
    expect(csv).toContain('"Długość gotowa (mm)";"Długość płyty (mm)"');
    expect(csv).toContain('"Front; sypialnia"');
    expect(csv).toContain('"596";"594";"796";"794"');
    expect(csv).toContain('"Płyta meblowa"');
    expect(csv).toContain('"ABS";"1 mm";"1.192 m";"2"');
  });

  it("neutralizes spreadsheet formulas in exported text fields", () => {
    const cutList: CutList = {
      items: [
        {
          id: "part",
          memberIds: ["part"],
          name: "Part",
          sourceSegment: "root",
          category: "shelf",
          lengthMm: 500,
          widthMm: 400,
          substrateLengthMm: 499,
          substrateWidthMm: 400,
          thicknessMm: 18,
          material: '=IMPORTXML("https://example.test", "//x")',
          quantity: 1,
          grainDirection: "length",
          edges: [null, null, null, null],
        },
      ],
      edgeSummary: [],
      totalAreaM2: 0.2,
      totalItems: 1,
    };

    expect(createCutListCsv(cutList)).toContain(
      '"\'=IMPORTXML(""https://example.test"", ""//x"")"',
    );
  });
});
