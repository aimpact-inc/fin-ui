import { cardVariants } from "nsh-design";
import { designTheme } from "nsh-design/themes";
import { host, mount, setTheme, token, View } from "nsh";
import manifest from "./nsh.json";
import { CatalogRegistry, GenUiItem, GenUiRenderer, type ItemAppearance, type ReadResult, type RendererSource } from "nsh-gen-ui";
import { standardBlockAppearance, standardCatalog, standardUpgradeAppearance } from "nsh-gen-ui/standard";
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
registry.register(standardCatalog({ strings: STRINGS, openLink: () => {} }));
const { useDesign } = host.params as { useDesign?: boolean };
registry.register(financeCatalog({
  strings: STRINGS,
  locale: "en",
  ...(useDesign ? { cardClass: cardVariants({ variant: "muted", size: "sm" }) } : {}),
}));
const renderer = new GenUiRenderer({ registry, source, profile: true, diagnostics: (d) => host.post("diagnostic", d) });
const appearance: ItemAppearance = { ...standardBlockAppearance(STRINGS), upgradeRequired: standardUpgradeAppearance(STRINGS) };

// The host owns appearance. Keep domain colors from the same manifest when
// replacing an entire NSH theme, without re-registering or rebuilding cards.
const domainColors = (palette: Record<string, string>) =>
  Object.fromEntries(Object.entries(palette).filter(([key]) => key.startsWith("ai-narrative") || key.startsWith("price-")));
const { light, dark } = manifest.theme.cssVars;
host.on("preset", () => setTheme(designTheme("soft", { light: domainColors(light), dark: domainColors(dark) })));
host.on("restore", () => setTheme(null));

host.on("tokens", () =>
  host.post("tokens", {
    card: token("card"),
    foreground: token("foreground"),
    muted: token("muted"),
    mutedForeground: token("muted-foreground"),
    aiNarrativeForeground: token("ai-narrative-foreground"),
    priceUp: token("price-up"),
    priceDown: token("price-down"),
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
