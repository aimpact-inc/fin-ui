import { host, mount, View } from "nsh";
import { CatalogRegistry, GenUiItem, GenUiRenderer, type ReadResult, type RendererSource } from "nsh-gen-ui";
import { standardBlockAppearance, standardCatalog, type StandardStrings } from "nsh-gen-ui/standard";
import { financeCatalog } from "fin-ui/catalog";

const STRINGS: StandardStrings = {
  noValue: "No value",
  aiInterpretation: "AI interpretation",
  dataAsOf: (asOf) => `Data as of ${asOf}`,
  status: { ready: "Ready", partial: "Partial", empty: "No data", degraded: "Degraded", failed: "Failed" },
  blockFailed: "This block could not be loaded",
  blockDegraded: "Part of this data is missing",
  retry: "Retry",
  cancel: "Cancel",
  upgradeRequired: "Update the app to view this content",
};

const KPI = {
  asOf: "2026-12-01",
  subject: { code: "0700.HK", name: "Tencent" },
  currency: "HKD",
  unit: "million",
  items: [{ id: "revenue", label: "Revenue", kind: "amount", value: 125.5 }],
};

const surface: ReadResult = {
  kind: "surface",
  rev: 1,
  createSurface: {
    version: "1.0",
    createSurface: {
      surfaceId: "kpi.r1",
      catalogId: "aimpact-inc/gen-ui/standard/v1",
      components: [
        { id: "root", component: "Column", children: ["blk"] },
        { id: "blk", component: "KpiStrip", "@catalogId": "aimpact-inc/fin-ui/finance/v1", snapshot: { "@path": "/bindings/data" }, title: "Revenue" },
      ],
      dataModel: { bindings: { data: KPI }, status: { blk: "ready" }, ui: {} },
    },
  },
};

const source: RendererSource = { read: async () => surface, act: async () => {}, retryBlock: async () => {} };
const registry = new CatalogRegistry();
registry.register(standardCatalog({ strings: STRINGS, openLink: () => {} }));
registry.register(financeCatalog({ strings: STRINGS, locale: "en" }));
const renderer = new GenUiRenderer({ registry, source, profile: true, diagnostics: (d) => host.post("diagnostic", d) });

mount(() => (
  <View class="flex-1 p-4">
    <GenUiItem renderer={renderer} botId="bot" itemKey="kpi" projection={() => ({ rev: 1, acceptedActions: [] })} appearance={standardBlockAppearance(STRINGS)} />
  </View>
));
