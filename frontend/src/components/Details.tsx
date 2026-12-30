import type { Academic } from "../types";
export function Details({
  record,
  review = false,
}: {
  record: Academic;
  review?: boolean;
}) {
  const { college, department, program, roll, uni, year, semester, section } =
    record;
  const rows = [
    ["College", college?.name],
    ["Department", department?.name],
    ["Program", program?.program_name],
    ["Admission batch", year],
    ...(review
      ? [
          ["College roll number", roll],
          ["University roll number", uni],
        ]
      : [
          ["Semester", semester],
          ["Section (local)", section?.section_name],
        ]),
  ];
  return (
    <dl>
      {rows.map(([label, value]) => (
        <div key={label}>
          <dt>{label}</dt>
          <dd>{value || "Not selected"}</dd>
        </div>
      ))}
    </dl>
  );
}
