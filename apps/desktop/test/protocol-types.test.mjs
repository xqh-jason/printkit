import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "../../..");
const desktop = readFileSync(join(here, "../src/types.ts"), "utf8");
const sdk = readFileSync(join(root, "packages/sdk-ts/src/types.ts"), "utf8");

/// Field names of one `export type X = { … }` or `export interface X { … }`.
function fields(text, name) {
  const marker = [`export type ${name} = {`, `export interface ${name} {`]
    .map((candidate) => text.indexOf(candidate))
    .find((index) => index >= 0);
  if (marker === undefined) throw new Error(`no declaration for ${name}`);
  const open = text.indexOf("{", marker);
  let depth = 0;
  let end = open;
  for (; end < text.length; end += 1) {
    if (text[end] === "{") depth += 1;
    if (text[end] === "}") {
      depth -= 1;
      if (depth === 0) break;
    }
  }
  return new Set(
    [...text.slice(open + 1, end).matchAll(/^\s*([A-Za-z_][A-Za-z0-9_]*)\??:/gm)].map(
      (match) => match[1],
    ),
  );
}

// Tauri command views that mirror a wire type. The desktop keeps its own DTOs
// (some commands add admin-only shapes), but the shared fields must not drift.
// `RecordsSummary` intentionally omits the deprecated `todayDoneSheets`.
const pairs = [
  { desktop: "Printer", sdk: "Printer", omitted: [] },
  { desktop: "Paper", sdk: "PaperSize", omitted: [] },
  { desktop: "RecordView", sdk: "RecordView", omitted: [] },
  { desktop: "RecordStatsBucket", sdk: "StatsBucketView", omitted: [] },
  { desktop: "RecordsSummary", sdk: "RecordsSummaryView", omitted: ["todayDoneSheets"] },
  { desktop: "TraceEventView", sdk: "TraceEventView", omitted: [] },
];

for (const { desktop: desktopName, sdk: sdkName, omitted } of pairs) {
  const desktopFields = [...fields(desktop, desktopName)].sort();
  const sdkFields = [...fields(sdk, sdkName)]
    .filter((field) => !omitted.includes(field))
    .sort();
  assert.deepEqual(
    desktopFields,
    sdkFields,
    `${desktopName} drifted from ${sdkName}; update apps/desktop/src/types.ts or the mapping`,
  );
}

test("desktop view types keep the generated wire fields", () => {
  assert.ok(pairs.length > 0);
});
