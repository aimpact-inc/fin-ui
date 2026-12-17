import { expect, open, test } from "nsh/test";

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
