import { host, mount, View } from "nsh";
import { GenUiSurface, HybridCatalogRegistry, type CreateSurfaceMessage, type StandardStringsInput } from "nsh-gen-ui";
import { financeCatalog } from "fin-ui/catalog";

const STRINGS: StandardStringsInput = {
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

const surface: CreateSurfaceMessage = {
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
};

const registry = new HybridCatalogRegistry().registerLeafCatalog(financeCatalog({ strings: STRINGS, locale: "en" }));

mount(() => (
  <View class="flex-1 p-4">
    <GenUiSurface
      botId="bot"
      itemKey="kpi"
      surface={surface}
      catalogRegistry={registry}
      strings={STRINGS}
      onDiagnostic={(d) => host.post("diagnostic", d)}
    />
  </View>
));
