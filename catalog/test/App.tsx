import { cardVariants } from "nsh-design";
import { host, mount, token, View } from "nsh";
import { CatalogRegistry, GenUiItem, GenUiRenderer, type ItemAppearance, type ReadResult, type RendererSource } from "gen-ui";
import { standardBlockAppearance, standardCatalog, standardUpgradeAppearance } from "gen-ui/standard";
import { financeCatalog } from "fin-ui/catalog";
import { ITEMS, STRINGS } from "./items.ts";

const STANDARD = "aimpact-inc/gen-ui/standard/v1";
const FINANCE = "aimpact-inc/fin-ui/finance/v1";

function read(itemKey: string): ReadResult {
  const item = ITEMS[itemKey]!;
  return {
    kind: "surface",
    rev: 1,
    createSurface: {
      version: "1.0",
      createSurface: {
        surfaceId: `${itemKey}.r1`,
        catalogId: STANDARD,
        components: [
          { id: "root", component: "Column", children: ["blk"] },
          { id: "blk", component: item.component, "@catalogId": FINANCE, snapshot: { "@path": "/bindings/data" }, ...item.props },
        ],
        dataModel: { bindings: { data: item.snapshot }, status: { blk: item.status }, ui: {} },
      },
    },
  };
}

const source: RendererSource = {
  read: async (_botId, itemKey) => read(itemKey),
  act: async () => {},
  retryBlock: async () => {},
};

const registry = new CatalogRegistry();
registry.register(standardCatalog({ strings: STRINGS, allowLink: () => false }));
const { useDesign } = host.params as { useDesign?: boolean };
registry.register(financeCatalog({
  strings: STRINGS,
  locale: "en",
  ...(useDesign ? { cardClass: cardVariants({ variant: "muted", size: "sm" }) } : {}),
}));
const renderer = new GenUiRenderer({ registry, source, profile: true, diagnostics: (d) => host.post("diagnostic", d) });
const appearance: ItemAppearance = { ...standardBlockAppearance(STRINGS), upgradeRequired: standardUpgradeAppearance(STRINGS) };

host.on("tokens", () =>
  host.post("tokens", {
    card: token("card"),
    foreground: token("foreground"),
    muted: token("muted"),
    mutedForeground: token("muted-foreground"),
    aiNarrativeForeground: token("ai-narrative-foreground"),
  }),
);

mount(() => (
  <View class="flex-1 gap-3 bg-background p-4">
    <Each of={Object.keys(ITEMS)} key={(itemKey) => itemKey}>
      {(itemKey) => (
        <GenUiItem renderer={renderer} botId="bot" itemKey={itemKey()} projection={() => ({ rev: 1, acceptedActions: [] })} appearance={appearance} />
      )}
    </Each>
  </View>
));
