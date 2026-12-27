// The finance catalog against gen-ui at the release catalog/gen-ui.json pins: the test kit's catalog checks, read from
// the crates.io package NSH installs for catalog/test (run `nsh check` there first), and Host registration (ADR-068
// D3.1) and admission of model submissions with the matching npm package.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { pathToFileURL } from "node:url";

import { admitModelSubmission, projectSurfaceForRenderer, registerCatalog, snapshotValidatorKey } from "@aimpact-inc/gen-ui-host";

import { FIXTURES } from "../../examples/gallery/fixtures.ts";
import { WEB_FIXTURES } from "../../examples/gallery/web-fixtures.ts";
import { FINANCE_CATALOG_ID, WEB_SOURCED_CATALOG_ID, financeAdapters, webSourcedAdapter } from "../../packages/fin-ui-spec/adapters.js";

const json = (path: string | URL) => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const pin = json("../gen-ui.json");
const locked = json("../test/nsh.lock").packages.find((p: { name: string }) => p.name === "nsh-gen-ui");
// NSH installs a crates.io nshm once per machine, under $NSH_HOME/nshms at the lock's `dir`.
const genUi = pathToFileURL(join(process.env.NSH_HOME ?? join(homedir(), ".nsh"), "nshms", locked.dir, "/"));
const { checkVisibleWhenCopy } = await import(new URL("testkit/catalog-checks.ts", genUi).href);
const catalog = json("../catalog.json");
const webCatalog = json("../web-catalog.json");
const standard = json(new URL("catalogs/standard/catalog.json", genUi));

test("NSH resolves gen-ui to the pinned crates.io release and matching Host version", () => {
  assert.deepEqual(json("../../nsh.json").dependencies["nsh-gen-ui"], { version: `^${pin.version}` });
  assert.deepEqual(
    [locked.source, locked.version, locked.checksum],
    ["crates.io", pin.version, pin.checksum],
  );
  assert.equal(json("package.json").dependencies["@aimpact-inc/gen-ui-host"], pin.hostVersion);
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
  for (const definition of [catalog, webCatalog]) {
    assert.deepEqual(checkVisibleWhenCopy(definition, json(new URL("schemas/visible-when.json", genUi))), []);
  }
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
  assert.deepEqual(!result.ok && result.errors.map(({ code, pointer }) => ({ code, pointer })), [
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

test("the web-sourced catalog registers on its own and admits a snapshot its adapter accepts", () => {
  const registered = registerCatalog(webCatalog);
  assert.ok(registered.ok, JSON.stringify(!registered.ok && registered.errors));
  assert.equal(webCatalog.catalogId, WEB_SOURCED_CATALOG_ID);
  const submit = (snapshot: unknown) =>
    admitModelSubmission(
      { components: [{ id: "root", component: "WebSourced", snapshot: { "@path": "/bindings/data" } }], bindings: { data: { ref: "data" } } },
      {
        defaultCatalogId: WEB_SOURCED_CATALOG_ID,
        catalogs: new Map([[WEB_SOURCED_CATALOG_ID, registered.catalog]]),
        snapshotValidators: new Map([[snapshotValidatorKey(WEB_SOURCED_CATALOG_ID, "WebSourced"), webSourcedAdapter().validateSnapshot]]),
        presentation: "card",
        resolver: () => ({ ok: true, snapshotRoot: snapshot, sourceId: "web-evidence" }),
        trustedSources: new Set(["web-evidence"]),
        checkText: () => ({ ok: true }),
      },
    );
  for (const [name, snapshot] of Object.entries(WEB_FIXTURES)) assert.equal(submit(snapshot).ok, true, name);
  assert.equal(submit({ ...WEB_FIXTURES.kpi, figures: {} }).ok, false);
});

test("the Host sends a renderer without the web-sourced catalog an upgrade notice and none of its figures", () => {
  const standardId = "aimpact-inc/gen-ui/standard/v1";
  const read = (supported: string[]) =>
    projectSurfaceForRenderer(
      {
        itemId: "report",
        rev: 1,
        defaultCatalogId: standardId,
        components: [
          { id: "root", component: "Column", children: ["web"] },
          { id: "web", component: "WebSourced", "@catalogId": WEB_SOURCED_CATALOG_ID, snapshot: { "@path": "/bindings/data" } },
        ],
        bindings: new Map([["data", { snapshotRoot: WEB_FIXTURES.kpi }]]),
        hostBoundByComponentId: new Map([["web", { catalogId: WEB_SOURCED_CATALOG_ID, component: "WebSourced", bindingName: "data" }]]),
        statusByComponentId: { web: "ready" },
        uiInitial: {},
      },
      new Set([standardId, ...supported]),
    );
  const old = read([FINANCE_CATALOG_ID]);
  assert.ok(old.kind === "surface");
  assert.deepEqual(old.substitutedBlocks, ["web"]);
  const text = JSON.stringify(old.createSurface);
  assert.match(text, /"component":"UpgradeRequired"/);
  assert.doesNotMatch(text, /751/);
  const current = read([FINANCE_CATALOG_ID, WEB_SOURCED_CATALOG_ID]);
  assert.ok(current.kind === "surface");
  assert.deepEqual(current.substitutedBlocks, []);
});
