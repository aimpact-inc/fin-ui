import { expect, open, test } from "nsh/test";

test("opens the gallery", async () => {
  const app = await open("./App.tsx");
  expect(app.texts()).toContain("fin-ui gallery");
  expect(app.texts()).toContain("中间价");
  expect(app.texts()).toContain("费率差");
});

test("KLine retains the zoomed window through a landscape round trip", async () => {
  const app = await open("./KLine.tsx", { platform: "macos", width: 390, height: 844 });
  const dates = () => app.texts().filter((s) => /^(\d{4}-)?\d{2}-\d{2}$|^\d{4}-\d{2}$/.test(s));
  const initial = dates();
  await app.keyboard.press("tab");
  await app.keyboard.press("=");
  await app.keyboard.press("=");
  const zoomed = dates();
  expect(zoomed).not.toEqual(initial);
  await app.setViewport(844, 390);
  await app.setViewport(390, 844);
  expect(dates()).toEqual(zoomed);
});

test("KLine docks touch controls outside the plot and keeps the inspected session", async () => {
  const app = await open("./KLine.tsx", { platform: "ios", width: 390, height: 844 });
  const crosshair = "role:button[Crosshair]";
  const chart = "label:Price history";
  const portrait = app.layout(chart)!;
  expect(app.layout(crosshair)!.y).toBeGreaterThanOrEqual(portrait.y + portrait.height);
  await app.press(crosshair);
  const selected = app.accessibility(chart)!.value;
  expect(selected).toBeDefined();
  expect(app.accessibility(crosshair)?.selected).toBe(true);
  await app.setViewport(844, 390);
  const landscape = app.layout(chart)!;
  expect(app.layout(crosshair)!.x).toBeGreaterThanOrEqual(landscape.x + landscape.width);
  expect(app.accessibility(chart)?.value).toBe(selected);
  const dates = () => app.texts().filter((s) => /^\d\d-\d\d$/.test(s));
  const before = dates();
  await app.press("role:button[Zoom in]");
  expect(dates()).not.toEqual(before);
  expect(app.accessibility(chart)?.value).toBe(selected);
  await app.press("role:button[Zoom out]");
  expect(dates()).toEqual(before);
  await app.setViewport(390, 844);
  expect(app.accessibility(chart)?.value).toBe(selected);
  await app.press("role:button[Reset chart]");
  expect(app.accessibility(crosshair)?.selected).toBe(false);
  expect(app.accessibility(chart)?.value).toBeUndefined();
});

test("opens the portfolio cards", async () => {
  const app = await open("./Portfolio.tsx");
  expect(app.texts()).toContain("调仓建议");
});

test("opens the research cards", async () => {
  const app = await open("./Research.tsx");
  expect(app.texts()).toContain("同行对比");
});

test("opens the option cards", async () => {
  const app = await open("./Options.tsx");
  expect(app.texts()).toContain("策略盈亏");
});

test("opens the warrant cards", async () => {
  const app = await open("./Warrants.tsx");
  expect(app.texts()).toContain("哪天收回最多");
});

test("opens the order book ladder and the chip distribution", async () => {
  const app = await open("./App.tsx");
  expect(app.texts()).toContain("价格 (USDT)");
  expect(app.texts()).toContain("获利比例");
  // Pressing a level sums filling the book through it.
  expect(app.texts()).not.toContain("距中间价");
  await app.press("text:95,118.5");
  expect(app.texts()).toContain("距中间价");
});
