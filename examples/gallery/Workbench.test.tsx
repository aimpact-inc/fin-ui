import { expect, open, test, type LayoutTreeNode } from "nsh/test";

const status = (app: { texts(): string[] }) => app.texts().find((t) => /^1[DWM] · /.test(t)) ?? "";

test("Workbench restores saved settings and drops only the stale field", async () => {
  const app = await open("./Workbench.tsx", { platform: "macos", width: 900, height: 700 });
  expect(status(app)).toContain("1D · hollowCandle · linear");
  expect(status(app)).toContain("ma macd");
  expect(status(app)).toContain("restored without priceScale");
});

test("Workbench toolbar changes the period, the chart type, the scale and the indicators", async () => {
  const app = await open("./Workbench.tsx", { platform: "macos", width: 900, height: 700 });
  await app.press("role:button[1W]");
  expect(status(app)).toContain("1W · hollowCandle");
  await app.press("label:Chart type");
  await app.press("role:menuitemradio[Line]");
  expect(status(app)).toContain("1W · line · linear");
  await app.press("label:Chart type");
  await app.press("role:menuitemradio[Percent scale]");
  expect(status(app)).toContain("1W · line · percent");
  await app.press("label:Indicators");
  await app.press("role:menuitemcheckbox[BOLL]");
  expect(status(app)).toContain("ma macd boll");
  await app.press("label:Indicators");
  await app.press("role:menuitemcheckbox[MACD]");
  expect(status(app)).toContain("ma boll ·");
  await app.press("label:More");
  await app.press("role:menuitem[Reset chart]");
  expect(status(app)).toContain("1W · candle · linear · ma ·");
});

test("Workbench draws with the toolbar's tool and clears the drawings", async () => {
  const app = await open("./Workbench.tsx", { platform: "ios", width: 390, height: 844 });
  await app.press("label:Drawing tool");
  await app.press("role:menuitemradio[Trend line]");
  expect(app.texts()).toContain("Trend line");
  await app.drag("id:finance-kline-surface", { x: 80, y: -60 });
  expect(status(app)).toContain("1 drawings");
  // The tool turns off once the line is done.
  expect(app.texts()).toContain("Draw");
  await app.press("label:More");
  await app.press("role:menuitem[Clear drawings]");
  expect(status(app)).toContain("0 drawings");
});

test("Workbench takes an agent's view, indicator and drawing commands", async () => {
  const app = await open("./Workbench.tsx", { platform: "macos", width: 900, height: 700 });
  await app.press("role:button[Ask agent]");
  expect(status(app)).toContain("1D · area · log");
  expect(status(app)).toContain("ma macd boll");
  expect(status(app)).toContain("agent: area · log · BOLL · d1");
  expect(status(app)).toContain("1 drawings");
});

test("Workbench marks the high, the low, a risk note and the adjustment cutoff", async () => {
  const app = await open("./Workbench.tsx", { platform: "macos", width: 900, height: 700 });
  const high = () => app.texts().find((t) => /^High \d/.test(t));
  const low = () => app.texts().find((t) => /^Low \d/.test(t));
  expect(high()).toBeTruthy();
  expect(low()).toBeTruthy();
  expect(app.texts()).toContain("Halt");
  expect(app.texts()).toContain("Div 0.85");
  expect(app.texts()).toContain("Adj. cutoff");
  await app.press("label:Chart type");
  await app.press("role:menuitemcheckbox[High and low]");
  expect(high()).toBeUndefined();
  expect(low()).toBeUndefined();
  // The cutoff and the markers stay.
  expect(app.texts()).toContain("Adj. cutoff");
});

test("Workbench takes a screenshot of the sessions on screen", async () => {
  const app = await open("./Workbench.tsx", { platform: "macos", width: 900, height: 700 });
  await app.press("label:More");
  await app.press("role:menuitem[Screenshot]");
  const shot = status(app).match(/screenshot (\S+) to (\S+), (\d+) KB/);
  expect(shot).toBeTruthy();
  expect(shot![1]! < shot![2]!).toBe(true);
  expect(Number(shot![3])).toBeGreaterThan(0);
});

test("Workbench fills the window in full screen and comes back", async () => {
  const app = await open("./Workbench.tsx", { platform: "ios", width: 390, height: 844 });
  expect(app.texts()).toContain("Ask agent");
  await app.press("role:button[Full screen]");
  expect(app.texts()).not.toContain("Ask agent");
  expect(status(app)).toBe("");
  await app.press("role:button[Exit full screen]");
  expect(app.texts()).toContain("Ask agent");
});

test("Workbench switches symbols from the watchlist, each with its own drawings", async () => {
  const app = await open("./Workbench.tsx", { platform: "macos", width: 1100, height: 700 });
  expect(app.texts()).toContain("HBLH · HKD");
  expect(app.texts()).toContain("Lighthouse Telecom");
  await app.press("role:button[Ask agent]");
  expect(status(app)).toContain("1 drawings");
  await app.press("role:button[LHTX]");
  expect(app.texts()).toContain("LHTX · HKD");
  expect(status(app)).toContain("0 drawings");
  await app.press("role:button[HBLH]");
  expect(status(app)).toContain("1 drawings");
});

test("Workbench shows the book and the latest trades beside the chart, and only when wide", async () => {
  const wide = await open("./Workbench.tsx", { platform: "macos", width: 1100, height: 700 });
  expect(wide.texts()).toContain("Time");
  expect(wide.texts()).toContain("Size");
  await wide.press("label:Full screen");
  expect(wide.texts()).not.toContain("Lighthouse Telecom");
  expect(wide.texts()).not.toContain("Time");
  const narrow = await open("./Workbench.tsx", { platform: "ios", width: 390, height: 844 });
  expect(narrow.texts()).not.toContain("Lighthouse Telecom");
  expect(narrow.texts()).not.toContain("Time");
});

test("Workbench lays out four linked charts and shares the crosshair", async () => {
  const app = await open("./Workbench.tsx", { platform: "macos", width: 1400, height: 900 });
  await app.press("label:Layout");
  await app.press("role:menuitemradio[4 charts]");
  expect(status(app)).toContain("4 charts");
  expect(app.count("id:finance-kline-surface")).toBe(4);
  expect(app.texts()).toContain("LHTX");
  await app.hover("id:chart-2 >> id:finance-kline-surface");
  expect(status(app)).toMatch(/crosshair 2026-\d\d-\d\d on chart 2/);
  // Each of the four charts shows the crosshair's date twice: on its time axis and in its readout.
  expect(app.texts().filter((t) => t === status(app).match(/crosshair (\S+)/)![1]).length).toBe(8);
  // Zooming one chart out shows the older months on the first chart too.
  const months = () => app.texts().filter((t) => /^2026-0[67]$/.test(t)).length;
  expect(months()).toBe(0);
  await app.wheel("id:chart-2 >> id:finance-kline-surface", { x: 0, y: 300 });
  expect(months()).toBeGreaterThanOrEqual(4);
  await app.press("label:Layout");
  await app.press("role:menuitemradio[1 chart]");
  expect(app.count("id:finance-kline-surface")).toBe(1);
});

test("Workbench shows the volume by price of the bars on screen", async () => {
  const app = await open("./Workbench.tsx", { platform: "macos", width: 1100, height: 760 });
  const control = () => app.texts().filter((t) => /^POC \d+\.\d+$/.test(t));
  expect(control()).toEqual([]);
  await app.press("Volume by price");
  await app.waitUntil(() => control().length === 1);
  // Other bars on screen, another profile.
  const latest = control()[0];
  await app.wheel("id:finance-kline-surface", { x: 600, y: 0 });
  await app.waitUntil(() => control().length === 1 && control()[0] !== latest);
  await app.press("Hide volume by price");
  await app.waitUntil(() => control().length === 0);
});

test("Workbench compares the other symbols from the first bar on screen", async () => {
  const app = await open("./Workbench.tsx", { platform: "macos", width: 1100, height: 760 });
  const compared = () => app.texts().filter((t) => /^(HBPT|LHTX) [+-]\d+\.\d\d%$/.test(t));
  expect(compared()).toEqual([]);
  await app.press("Compare");
  await app.waitUntil(() => compared().length === 2);
  // Panned into history, with the latest bar past the right edge, the changes are the last bar on screen's.
  const latest = compared();
  await app.wheel("id:finance-kline-surface", { x: 600, y: 0 });
  await app.waitUntil(() => compared().length === 2 && compared()[0] !== latest[0]);
  await app.press("Stop comparing");
  await app.waitUntil(() => compared().length === 0);
});

test("a chart has a canvas only for what it draws", async () => {
  const app = await open("./Workbench.tsx", { platform: "macos", width: 900, height: 700 });
  const canvases = () => {
    const count = (nodes: LayoutTreeNode[]): number =>
      nodes.reduce((n, node) => n + (node.type === "canvas" ? 1 : 0) + count(node.children), 0);
    return count(app.layoutTree());
  };
  const before = canvases();
  // Two other symbols over the price: a line, so a canvas, each.
  await app.press("role:button[Compare]");
  expect(canvases()).toBe(before + 2);
  await app.press("role:button[Stop comparing]");
  expect(canvases()).toBe(before);
});

test("Workbench reads in Chinese for a Chinese reader", async () => {
  const app = await open("./Workbench.tsx", { platform: "macos", width: 1100, height: 760, locale: "zh-Hans" });
  for (const text of ["港湾灯塔控股", "问助手", "画线", "停牌", "复权截点"]) expect(app.texts()).toContain(text);
  expect(app.texts().some((text) => text.startsWith("1D · 空心蜡烛 · 普通坐标"))).toBe(true);
  await app.press("role:button[问助手]");
  expect(app.texts().some((text) => text.includes("助手：面积图 · 对数坐标 · BOLL · d1"))).toBe(true);
});
