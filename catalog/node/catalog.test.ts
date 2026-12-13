// The finance catalog against gen-ui at the tag catalog/gen-ui.json pins, read from the copy NSH installs for
// catalog/test (run `nsh check` there first): the test kit's catalog checks, Host registration (ADR-068 D3.1) and
// admission of model submissions.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { pathToFileURL } from "node:url";

import { FIXTURES } from "../../examples/gallery/fixtures.ts";
import { FINANCE_CATALOG_ID, financeAdapters } from "../../packages/fin-ui-spec/adapters.js";

const json = (path: string | URL) => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const pin = json("../gen-ui.json");
const locked = json("../test/nsh.lock").packages.find((p: { name: string }) => p.name === "nsh-gen-ui");
// NSH installs a tagged nshm once per machine, under $NSH_HOME/nshms at the lock's `dir`.
const genUi = pathToFileURL(join(process.env.NSH_HOME ?? join(homedir(), ".nsh"), "nshms", locked.dir, "/"));
const { checkVisibleWhenCopy } = await import(new URL("testkit/catalog-checks.ts", genUi).href);
const { admitModelSubmission, registerCatalog, snapshotValidatorKey } = await import(new URL("src/host/index.ts", genUi).href);
const catalog = json("../catalog.json");
const standard = json(new URL("catalogs/standard/catalog.json", genUi));

test("NSH resolves gen-ui to the pinned tag and commit", () => {
  assert.equal(json("../../nsh.json").dependencies["nsh-gen-ui"].tag, pin.tag);
  assert.deepEqual([locked.source, locked.commit], [`git+${pin.repository}?tag=${pin.tag}`, pin.commit]);
});

const KPI = {
  asOf: "2026-12-01",
  subject: { code: "0700.HK", name: "Tencent" },
  currency: "HKD",
  unit: "million",
  items: [
    { id: "revenue", label: "Revenue", kind: "amount", value: 125.5 },
    { id: "pe", label: "P/E", kind: "ratio", value: null },
  ],
};

test("copies gen-ui's visibleWhen schema byte for byte", () => {
  assert.deepEqual(checkVisibleWhenCopy(catalog, json(new URL("schemas/visible-when.json", genUi))), []);
});

test("a prop name shared with the standard catalog keeps its schema", () => {
  const strip = (schema: Record<string, unknown>) =>
    Object.fromEntries(Object.entries(schema).filter(([key]) => !["description", "title", "examples", "$comment"].includes(key)));
  const shared = new Map<string, unknown>();
  for (const definition of Object.values<any>(standard.components)) {
    for (const [prop, schema] of Object.entries<any>(definition.properties)) {
      if (prop !== "component") shared.set(prop, JSON.stringify(strip(schema)));
    }
  }
  let compared = 0;
  for (const [name, definition] of Object.entries<any>(catalog.components)) {
    for (const [prop, schema] of Object.entries<any>(definition.properties)) {
      if (prop === "component" || !shared.has(prop)) continue;
      assert.equal(JSON.stringify(strip(schema)), shared.get(prop), `${name}.${prop}`);
      compared += 1;
    }
  }
  assert.ok(compared > 0);
});

test("registers with the Host as Host-bound components", () => {
  const result = registerCatalog(catalog);
  assert.equal(result.ok, true, JSON.stringify(!result.ok && result.errors));
  assert.equal(catalog.catalogId, FINANCE_CATALOG_ID);
});

test("registration rejects a numeric literal prop or a second data prop on a Host-bound component", () => {
  const numeric = structuredClone(catalog);
  numeric.components.KpiStrip.properties.digits = { type: "number" };
  const second = structuredClone(catalog);
  second.components.KpiStrip.properties.other = { $ref: "common_types.json#/$defs/DataBinding" };
  for (const [broken, code] of [[numeric, "registration_numeric_prop"], [second, "registration_data_prop"]] as const) {
    const result = registerCatalog(broken);
    assert.equal(result.ok, false);
    assert.deepEqual(!result.ok && result.errors.map((e) => e.code), [code]);
  }
});

function admit(component: Record<string, unknown> & { component: string }, snapshot: unknown = KPI) {
  const registered = registerCatalog(catalog);
  assert.ok(registered.ok);
  const adapters = financeAdapters({ textEvidence: () => [] });
  return admitModelSubmission(
    { components: [{ id: "root", ...component }], bindings: { data: { ref: "data" } } },
    {
      defaultCatalogId: FINANCE_CATALOG_ID,
      catalogs: new Map([[FINANCE_CATALOG_ID, registered.catalog]]),
      snapshotValidators: new Map([
        [snapshotValidatorKey(FINANCE_CATALOG_ID, component.component), adapters[component.component].validateSnapshot],
      ]),
      presentation: "card",
      resolver: () => ({ ok: true, snapshotRoot: snapshot, sourceId: "tool" }),
      trustedSources: new Set(["tool"]),
      checkText: () => ({ ok: true }),
    },
  );
}

test("admits a KpiStrip whose subject comes from the bound snapshot", () => {
  const result = admit({ component: "KpiStrip", snapshot: { "@path": "/bindings/data" }, title: "Revenue" });
  assert.equal(result.ok, true, JSON.stringify(!result.ok && result.errors));
});

test("rejects a model-written code prop", () => {
  const result = admit({ component: "KpiStrip", snapshot: { "@path": "/bindings/data" }, code: "HK.9999" });
  // gen-ui reports an extra prop twice: once for the closed component schema and once for its own
  // `unevaluatedProperties: false` wrapper around it (closedSchema in src/host/admission/v1-validator.ts).
  assert.deepEqual(!result.ok && result.errors.map(({ code, pointer }) => ({ code, pointer })), [
    { code: "schema_invalid", pointer: "/components/0/code" },
    { code: "schema_invalid", pointer: "/components/0/code" },
  ]);
});

test("rejects a MetricCompare that selects one metric twice", () => {
  const result = admit(
    { component: "MetricCompare", snapshot: { "@path": "/bindings/data" }, metrics: ["revenue", "revenue"] },
    FIXTURES.w01!.snapshot,
  );
  assert.deepEqual(!result.ok && result.errors.map(({ code, pointer }) => ({ code, pointer })), [
    { code: "schema_invalid", pointer: "/components/0/metrics/1" },
  ]);
});
