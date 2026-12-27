import { cardVariants } from "nsh-design";
import { designTheme } from "nsh-design/themes";
import { host, mount, setTheme, signal, Text, token, View } from "nsh";
import manifest from "./nsh.json";
import { GenUiSurface, HybridCatalogRegistry, type ComponentFallbackProps, type CreateSurfaceMessage } from "nsh-gen-ui";
import { financeCatalog, webSourcedCatalog, type FinanceCatalogOptions } from "fin-ui/catalog";
import { WEB_FIXTURES } from "../../examples/gallery/web-fixtures.ts";
import { ITEMS, STRINGS } from "./items.ts";

const STANDARD = "aimpact-inc/gen-ui/standard/v1";
const FINANCE = "aimpact-inc/fin-ui/finance/v1";
const WEB = "aimpact-inc/fin-ui/finance-web/v1";

function surface(itemKey: string): CreateSurfaceMessage {
  const item = ITEMS[itemKey]!;
  return {
    version: "1.0",
    createSurface: {
      surfaceId: `${itemKey}.r1`,
      catalogId: STANDARD,
      components: [
        { id: "root", component: "Column", children: ["blk"] },
        { id: "blk", component: item.component, "@catalogId": FINANCE, snapshot: { "@path": "/bindings/data" }, ...item.props },
      ],
      dataModel: { bindings: { data: item.snapshot }, status: { blk: item.status === "broken" ? "ready" : item.status }, ui: {} },
    },
  };
}

/** A web-sourced view in the same frame; its item keys start with `web_`. */
function webSurface(name: string): CreateSurfaceMessage {
  return {
    version: "1.0",
    createSurface: {
      surfaceId: `web_${name}.r1`,
      catalogId: STANDARD,
      components: [
        { id: "root", component: "Column", children: ["blk"] },
        { id: "blk", component: "WebSourced", "@catalogId": WEB, snapshot: { "@path": "/bindings/data" }, title: "Web title" },
      ],
      dataModel: { bindings: { data: WEB_FIXTURES[name] }, status: {}, ui: {} },
    },
  };
}

// What a reader's settings change while the cards stay on screen.
type Settings = Pick<FinanceCatalogOptions, "locale" | "convention">;
const settings = signal<Settings>({ locale: "en" });
host.on("settings", (data) => settings.set(data as Settings));

const { useDesign } = host.params as { useDesign?: boolean };
const options: FinanceCatalogOptions = {
  strings: STRINGS,
  get locale() {
    return settings().locale;
  },
  get convention() {
    return settings().convention;
  },
  allowedOrigins: ["https://www.hkexnews.hk"],
  openLink: (url) => host.post("open", url),
  ...(useDesign ? { cardClass: cardVariants({ variant: "muted", size: "sm" }) } : {}),
};
const registry = new HybridCatalogRegistry().registerLeafCatalog(financeCatalog(options)).registerLeafCatalog(webSourcedCatalog(options));
const fallback = (failed: ComponentFallbackProps) => (
  <Text testID={`fallback-${failed.testId}`}>{`${failed.componentType}: ${failed.error}`}</Text>
);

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
        <GenUiSurface
          botId="bot"
          itemKey={itemKey()}
          surface={surface(itemKey())}
          catalogRegistry={registry}
          strings={STRINGS}
          renderFallback={fallback}
          onDiagnostic={(d) => host.post("diagnostic", d)}
        />
      )}
    </Each>
    <Each of={Object.keys(WEB_FIXTURES)} key={(name) => name}>
      {(name) => (
        <GenUiSurface
          botId="bot"
          itemKey={`web_${name()}`}
          surface={webSurface(name())}
          catalogRegistry={registry}
          strings={STRINGS}
          renderFallback={fallback}
          onDiagnostic={(d) => host.post("diagnostic", d)}
        />
      )}
    </Each>
  </View>
));
