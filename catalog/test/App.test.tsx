import { describe, expect, open, test, type App } from "nsh/test";
import { checkBlockAppearance, checkDataAsOf, checkMissingValue } from "nsh-gen-ui/testkit/render";
import catalog from "../catalog.json";
import { framed, ITEMS, STRINGS } from "./items.ts";

type Scheme = "light" | "dark";
const SCHEMES: readonly Scheme[] = ["light", "dark"];
const block = (itemKey: string) => `id:a2ui-${itemKey}-blk`;

async function openApp(colorScheme: Scheme, useDesign = false): Promise<App> {
  const app = await open("./App.tsx", {
    platform: "macos",
    width: 1000,
    height: 9000,
    colorScheme,
    host: { params: { useDesign }, handlers: { tokens: null, diagnostic: null, open: null } },
  });
  await app.waitUntil(() => app.texts().some((t) => t.includes(STRINGS.blockFailed)));
  return app;
}

async function tokens(app: App) {
  const before = app.host.posts().length;
  await app.host.send("tokens");
  await app.waitUntil(() => app.host.posts().slice(before).some((p) => p.name === "tokens"));
  return app.host.posts().slice(before).findLast((p) => p.name === "tokens")!.data as Record<string, string>;
}

const diagnostics = (app: App) =>
  app.host.posts().filter((p) => p.name === "diagnostic").map((p) => p.data as Record<string, unknown>);
const unexpectedDiagnostics = (app: App) => diagnostics(app).filter((d) => d.surfaceId !== "kpi_broken.r1");

describe("finance catalog through gen-ui's renderer", () => {
  for (const scheme of SCHEMES) {
    test("switching brands preserves price direction and narrative styling in " + scheme, async () => {
      const app = await openApp(scheme, true);
      const initial = await tokens(app);
      const surface = (key: string) => app.viewStyle(block(key))?.backgroundColor;
      await app.host.send("preset");
      await app.waitUntil(() => surface("KpiStrip") !== initial.muted);
      const preset = await tokens(app);
      for (const key of ["priceUp", "priceDown", "aiNarrativeForeground"]) expect(preset[key]).toBe(initial[key]);
      expect(preset.priceUp).not.toBe(preset.priceDown);
      expect(preset.aiNarrativeForeground).not.toBe(preset.foreground);
      expect(app.spanStyle(`${block("KpiStrip")} >> text:KpiStrip title 42%`).color).toBe(initial.aiNarrativeForeground);
      for (const [key, item] of Object.entries(ITEMS)) {
        if (item.status === "ready" && framed(item.component)) expect(surface(key)).toBe(preset.muted);
      }
      await app.host.send("restore");
      await app.waitUntil(() => surface("KpiStrip") === initial.muted);
      expect(await tokens(app)).toEqual(initial);
      expect(unexpectedDiagnostics(app)).toEqual([]);
    });

    for (const useDesign of [false, true]) {
      test("block surfaces in " + scheme + (useDesign ? " with NSH Design" : " by default"), async () => {
        const app = await openApp(scheme, useDesign);
        const theme = await tokens(app);
        for (const [itemKey, item] of Object.entries(ITEMS)) {
          if (item.status !== "ready" || !framed(item.component)) continue;
          expect(app.viewStyle(block(itemKey))?.backgroundColor).toBe(useDesign ? theme.muted : theme.card);
          expect(app.shows(block(itemKey) + "-title")).toBe(true);
        }
        expect(unexpectedDiagnostics(app)).toEqual([]);
      });
    }
  }

  test("every component draws its bound snapshot, with the subject from the snapshot", async () => {
    const app = await openApp("light");
    expect(unexpectedDiagnostics(app)).toEqual([]);
    const ready = new Set(Object.values(ITEMS).filter((item) => item.status === "ready").map((item) => item.component));
    expect(Object.keys(catalog.components).filter((name) => !ready.has(name))).toEqual([]);
    for (const [itemKey, item] of Object.entries(ITEMS)) {
      if (item.status === "failed" || item.status === "broken") continue;
      expect([itemKey, app.shows(block(itemKey))]).toEqual([itemKey, true]);
      const subject =
        typeof item.snapshot.subject === "string"
          ? (item.snapshot.companies as { code: string; name: string }[]).find((c) => c.code === item.snapshot.subject)
          : (item.snapshot.subject as { code: string; name: string } | undefined);
      if (subject) {
        const shown = app.shows(`${block(itemKey)} >> text:${subject.name} · ${subject.code}`);
        expect([itemKey, shown]).toEqual([itemKey, framed(item.component)]);
      }
      const source = typeof item.snapshot.source === "string" ? `Source: ${item.snapshot.source}` : undefined;
      expect([itemKey, app.shows(`${block(itemKey)}-source`)]).toEqual([itemKey, source !== undefined]);
      if (source) expect([itemKey, app.shows(`${block(itemKey)} >> text:${source}`)]).toEqual([itemKey, true]);
    }
  });

  test("the cards on screen follow the reader's language and price convention", async () => {
    const app = await openApp("light");
    const theme = await tokens(app);
    const event = (label: string) => app.shows(`${block("EventTimeline")} >> text:${label}`);
    const rise = () => app.spanStyle(`${block("KpiStrip")} >> text:▲ +1.23%`).color;
    // A security profile's frame names the security as its card does, in the catalog's language.
    const profile = (subject: string) => app.shows(`${block("SecuritySummary")} >> text:${subject}`);
    expect([event("Dividend"), rise(), profile("Harbour Lighthouse Holdings · HBLH")]).toEqual([true, theme.priceUp, true]);
    await app.host.send("settings", { locale: "zh-Hans" });
    await app.waitUntil(() => event("派息"));
    expect([event("Dividend"), rise()]).toEqual([false, theme.priceDown]);
    await app.waitUntil(() => profile("港湾灯塔控股 · HBLH"));
    // The sector map's grid draws with the theme's heat tokens, its inflows signed in the reader's units.
    const sector = (text: string) => app.shows(`${block("SectorMap")} >> text:${text}`);
    expect([sector("Banks · +12.3亿"), sector("1.23%")]).toEqual([true, true]);
    await app.host.send("settings", { locale: "zh-Hans", convention: "green_up" });
    await app.waitUntil(() => rise() === theme.priceUp);
  });

  test("a snapshot fin-ui cannot decode draws the host's fallback in its block only", async () => {
    const app = await openApp("light");
    expect(app.texts().filter((t) => t.startsWith("KpiStrip: ")).length).toBe(1);
    expect(app.shows(`id:fallback-a2ui-kpi_broken-blk`)).toBe(true);
    expect(app.shows(block("KpiStrip"))).toBe(true);
    expect(
      diagnostics(app).map(({ kind, surfaceId, componentId, componentType, code }) => ({
        kind,
        surfaceId,
        componentId,
        componentType,
        code,
      })),
    ).toEqual([
      {
        kind: "a2ui_error",
        surfaceId: "kpi_broken.r1",
        componentId: "blk",
        componentType: "KpiStrip",
        code: "COMPONENT_ERROR",
      },
    ]);
  });

  test("the figure chip writes its move with a mark, has no frame, and speaks one sentence", async () => {
    const app = await openApp("light");
    const chip = block("FigureChip");
    expect(app.shows(`${chip}-title`)).toBe(false);
    expect(app.shows(`${chip} >> text:▲ +1.23%`)).toBe(true);
    expect((app.accessibility(`${chip} >> id:finance-figure`) as { label?: string } | null)?.label).toBe(
      "Last close 41.85 HKD, up 1.23%, as of 2026-11-27",
    );
  });

  test("an event's link reaches the host", async () => {
    const app = await openApp("light");
    await app.press(`${block("EventTimeline")} >> text:Announcement on HKEXnews`);
    expect(app.host.posts().filter((p) => p.name === "open").map((p) => p.data)).toEqual(["https://www.hkexnews.hk/index.htm"]);
  });

  test("a web-sourced block is marked, follows the reader's language, and shows an unlisted address as text", async () => {
    const app = await openApp("light");
    expect(unexpectedDiagnostics(app)).toEqual([]);
    const web = (name: string) => block(`web_${name}`);
    for (const name of ["kpi", "table", "statement", "peers"]) {
      const shows = (text: string) => app.shows(`${web(name)} >> text:${text}`);
      expect([name, shows("From the web · not verified"), shows("Web title"), shows("Data as of 2025-12-31")]).toEqual([name, true, true, false]);
    }
    await app.press(`${web("kpi")} >> id:web-quotes`);
    await app.press(`${web("kpi")} >> id:web-figure-/kpiStrip/items/0/value`);
    expect(app.shows(`${web("kpi")} >> text:Revenue of CNY751.8 billion, up 14%`)).toBe(true);
    // `www.hkexnews.hk` is on the app's list; the other site's address is not a link.
    await app.press(`${web("kpi")} >> text:https://www.hkexnews.hk/listedco/listconews/sehk/2026/0318/annual-results.pdf >> nth=0`);
    expect(app.host.posts().filter((p) => p.name === "open").length).toBe(1);
    await app.press(`${web("kpi")} >> id:web-figure-/kpiStrip/items/1/value`);
    const address = app.accessibility(`${web("kpi")} >> text:https://news.example.com/markets/harbour-lighthouse-2025`) as { role?: string } | null;
    expect(address?.role === "link").toBe(false);
    await app.host.send("settings", { locale: "zh-Hans" });
    await app.waitUntil(() => app.shows(`${web("kpi")} >> text:网页来源 · 未核实`));
  });

  test("every blank value in every block reads as no value, in its value as well as its label", async () => {
    const app = await openApp("light");
    type Node = { label?: string; value?: string; children: Node[] };
    const blanks: string[] = [];
    const walk = (itemKey: string, node: Node) => {
      if (node.label === STRINGS.noValue || node.label?.endsWith(`: ${STRINGS.noValue}`)) {
        blanks.push(itemKey);
        expect([itemKey, node.label, node.value]).toEqual([itemKey, node.label, STRINGS.noValue]);
      }
      node.children.forEach((child) => walk(itemKey, child));
    };
    for (const itemKey of Object.keys(ITEMS)) {
      const root = app.accessibility(block(itemKey)) as Node | null;
      if (root) walk(itemKey, root);
    }
    expect(blanks).toContain("kpi_missing");
    const unknown = ITEMS.compare_unknown!;
    const label = (id: unknown) => (unknown.snapshot.metrics as { id: string; label: string }[]).find((m) => m.id === id)!.label;
    const unselected = (unknown.snapshot.metrics as { id: string }[]).find((m) => !(unknown.props.metrics as string[]).includes(m.id))!;
    expect(app.shows(`${block("compare_unknown")} >> text:${label((unknown.props.metrics as string[])[0])}`)).toBe(true);
    expect(app.shows(`${block("compare_unknown")} >> text:${label(unselected.id)}`)).toBe(false);
    expect(app.shows(`${block("compare_unknown")} >> text:made_up_metric`)).toBe(false);
  });

  test("a blank KPI value beside its info cue adds no width to its row", async () => {
    const app = await openApp("light");
    const name = (ITEMS.kpi_pending!.snapshot.items as { label: string }[])[0]!.label;
    const label = app.layout(`${block("kpi_pending")} >> text:${name}`)!;
    const cue = app.layout(`${block("kpi_pending")} >> text:ⓘ`)!;
    // The value row starts under the label; only its gap-1 lies between the blank value and the cue.
    expect(cue.x - label.x).toBe(4);
  });

  for (const scheme of SCHEMES) {
    test(`a model-written title draws as model text (${scheme})`, async () => {
      const app = await openApp(scheme);
      const theme = await tokens(app);
      expect(theme.aiNarrativeForeground).not.toBe(theme.foreground);
      expect(app.spanStyle(`${block("KpiStrip")} >> text:KpiStrip title 42%`).color).toBe(theme.aiNarrativeForeground);
    });

    test(`test kit: missing value, data as of, failed and degraded blocks (${scheme})`, async () => {
      const app = await openApp(scheme);
      const theme = await tokens(app);
      expect(checkMissingValue(app, `${block("kpi_missing")} >> id:fin-ui-missing-value >> nth=0`, STRINGS.noValue)).toEqual([]);
      expect(checkMissingValue(app, `${block("trend_missing")} >> id:fin-ui-missing-value >> nth=0`, STRINGS.noValue)).toEqual([]);
      for (const [itemKey, item] of Object.entries(ITEMS)) {
        if (item.status === "failed" || item.status === "broken") continue;
        // The figure chip writes its date bare, in its one line; a card's frame says "Data as of".
        const dataAsOf = framed(item.component) ? STRINGS.dataAsOf : (asOf: string) => asOf;
        const input = { catalog, component: item.component, snapshot: item.snapshot, block: block(itemKey), dataAsOf };
        expect([itemKey, checkDataAsOf(app, input)]).toEqual([itemKey, []]);
      }
      expect(
        checkBlockAppearance(app, {
          status: "failed",
          content: block("kpi_failed"),
          state: `text:⚠ ${STRINGS.blockFailed}`,
          mutedForeground: theme.mutedForeground!,
          container: "id:block-failed-blk",
          muted: theme.muted!,
        }),
      ).toEqual([]);
      expect(
        checkBlockAppearance(app, {
          status: "degraded",
          content: block("kpi_degraded"),
          // trend_missing is degraded too; the first status line is kpi_degraded's.
          state: `text:◑ ${STRINGS.blockDegraded} >> nth=0`,
          mutedForeground: theme.mutedForeground!,
        }),
      ).toEqual([]);
    });
  }
});
