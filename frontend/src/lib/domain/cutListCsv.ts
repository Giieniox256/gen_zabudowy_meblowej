import type { CutList } from "$lib/api/planner";

export function createCutListCsv(cutList: CutList): string {
  const columns = [
    "ID",
    "Nazwa",
    "Segment",
    "Kategoria",
    "Długość gotowa (mm)",
    "Długość płyty (mm)",
    "Szerokość gotowa (mm)",
    "Szerokość płyty (mm)",
    "Grubość (mm)",
    "Materiał",
    "Ilość",
    "Usłojenie",
    "Przód",
    "Tył",
    "Lewo",
    "Prawo",
  ];
  const escape = (value: string | number): string => {
    const text = String(value);
    const safe = /^[=+\-@\t\r]/.test(text) ? `'${text}` : text;
    return `"${safe.replaceAll('"', '""')}"`;
  };
  const rows = cutList.items.map((item) => [
    item.memberIds.join(", "),
    item.name,
    item.sourceSegment,
    item.category,
    item.lengthMm,
    item.substrateLengthMm,
    item.widthMm,
    item.substrateWidthMm,
    item.thicknessMm,
    item.material,
    item.quantity,
    item.grainDirection,
    ...item.edges.map((edge) =>
      edge ? `${edge.code} ${edge.thicknessMm} mm` : "brak",
    ),
  ]);
  const edgeRows = cutList.edgeSummary.map((edge) => [
    edge.code,
    `${edge.thicknessMm} mm`,
    `${edge.lengthM.toFixed(3)} m`,
    edge.edgeCount,
  ]);
  return `\uFEFF${[
    columns,
    ...rows,
    [],
    ["ZESTAWIENIE OKLEIN"],
    ["Kod okleiny", "Grubość", "Łączna długość", "Liczba krawędzi"],
    ...edgeRows,
  ]
    .map((row) => row.map(escape).join(";"))
    .join("\r\n")}`;
}
