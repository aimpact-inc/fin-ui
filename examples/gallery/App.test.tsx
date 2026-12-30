import { expect, open, test } from "nsh/test";

test("opens the gallery", async () => {
  const app = await open("./App.tsx", { locale: "zh-Hans" });
  expect(app.texts()).toContain("fin-ui gallery");
  expect(app.texts()).toContain("中间价");
  expect(app.texts()).toContain("费率差");
});

test("the radar chart labels its spokes and reads each series with its values", async () => {
  const app = await open("./App.tsx", { locale: "zh-Hans" });
  for (const axis of ["价值", "成长", "动量", "质量", "低波", "规模"]) expect(app.texts()).toContain(axis);
  expect(app.texts()).toContain("组合");
  expect(app.texts()).toContain("沪深300");
  expect((app.accessibility("label:组合: 价值 1.4, 成长 0.6, 动量 1.1, 质量 1.7, 低波 0.9, 规模 0.4") as { label?: string } | null)?.label).toBe(
    "组合: 价值 1.4, 成长 0.6, 动量 1.1, 质量 1.7, 低波 0.9, 规模 0.4",
  );
});

test("a pressable figure chip is a button that says it opens its source, and reports the press", async () => {
  const app = await open("./App.tsx", { locale: "zh-Hans" });
  const chip = "id:finance-figure";
  expect((app.accessibility(chip) as { label?: string } | null)?.label).toBe(
    "Last close 41.85 HKD，上涨 1.23%，截至 2026-11-27。打开来源",
  );
  await app.press(chip);
  await app.waitUntil(() => app.texts().includes("来源已打开 1 次"));
});

test("KLine retains the zoomed window through a landscape round trip", async () => {
  const app = await open("./KLine.tsx", { platform: "macos", width: 390, height: 844 });
  const dates = () => app.texts().filter((s) => /^(\d{4}-)?\d{2}-\d{2}$|^\d{4}-\d{2}$/.test(s));
  const initial = dates();
  // The first stops are the chart type, price scale, drawing tool and live/pause buttons above the chart.
  for (let i = 0; i < 5; i += 1) await app.keyboard.press("tab");
  await app.keyboard.press("=");
  await app.keyboard.press("=");
  const zoomed = dates();
  expect(zoomed).not.toEqual(initial);
  await app.setViewport(844, 390);
  await app.setViewport(390, 844);
  expect(dates()).toEqual(zoomed);
});

test("KLine switches its chart type and price scale", async () => {
  const app = await open("./KLine.tsx", { platform: "macos", width: 390, height: 844 });
  const percents = () => app.texts().filter((s) => /^[+-]?\d+(\.\d+)?%$/.test(s));
  expect(percents()).toEqual([]);
  await app.press("role:button[linear]");
  expect(app.texts()).toContain("log");
  await app.press("role:button[log]");
  expect(app.texts()).toContain("percent");
  // The axis and the last price read as changes from the first visible close.
  expect(percents().length).toBeGreaterThan(2);
  await app.press("role:button[candle]");
  expect(app.texts()).toContain("hollowCandle");
});

test("KLine draws a trend line with a finger, selects it and deletes it", async () => {
  const app = await open("./KLine.tsx", { platform: "ios", width: 390, height: 844 });
  const surface = "id:finance-kline-surface";
  await app.press("role:button[Live · pause]");
  expect(app.texts()).toContain("3 drawings");
  await app.press("role:button[draw: off]");
  expect(app.texts()).toContain("draw: trendLine");
  // A drag places both points; the tool turns off once the line is done, and the new line is selected.
  await app.drag(surface, { x: 80, y: -60 });
  expect(app.texts()).toContain("4 drawings · d4 selected");
  expect(app.texts()).toContain("draw: off");
  // Escape lets go of it; a tap on its first point picks it again, and Delete removes it.
  await app.keyboard.press("escape");
  expect(app.texts()).toContain("4 drawings");
  await app.drag(surface, { x: 0, y: 0 });
  expect(app.texts()).toContain("4 drawings · d4 selected");
  await app.keyboard.press("delete");
  expect(app.texts()).toContain("3 drawings");
});

test("KLine draws with a finger drag while a tool is on", async () => {
  const app = await open("./KLine.tsx", { platform: "ios", width: 390, height: 844 });
  await app.press("role:button[Live · pause]");
  await app.press("role:button[draw: off]");
  await app.press("role:button[draw: trendLine]");
  await app.press("role:button[draw: horizontalLine]");
  expect(app.texts()).toContain("draw: rectangle");
  // One drag places both corners of the box.
  await app.drag("id:finance-kline-surface", { x: 80, y: 60 });
  expect(app.texts()).toContain("4 drawings · d4 selected");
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
  const app = await open("./Portfolio.tsx", { locale: "zh-Hans" });
  expect(app.texts()).toContain("调仓建议");
});

test("opens the research cards", async () => {
  const app = await open("./Research.tsx", { locale: "zh-Hans" });
  expect(app.texts()).toContain("同行对比");
});

test("the economic calendar sorts events by day and time and can keep the important ones", async () => {
  const app = await open("./Calendar.tsx", { locale: "zh-Hans" });
  const shown = (...names: string[]) => app.texts().filter((t) => names.some((n) => t.startsWith(n)));
  expect(shown("2026-12-10 ·", "2026-12-11 ·", "PPI", "CPI")).toEqual([
    "2026-12-10 · 周四", "PPI 同比 (11 月)", "CPI 同比 (11 月)", "2026-12-11 · 周五",
  ]);
  expect(shown("较预测", "符合预测")).toEqual(["符合预测", "较预测 ▲ +0.1 个百分点", "较预测 ▼ −7,000"]);
  await app.press("只看重要");
  await app.waitUntil(() => shown("PPI").length === 0);
  expect(shown("CPI").length).toBe(1);
});

test("opens the option cards", async () => {
  const app = await open("./Options.tsx", { locale: "zh-Hans" });
  expect(app.texts()).toContain("策略盈亏");
  expect(app.texts()).toContain("Gamma 翻转价");
  expect(app.texts()).toContain("395.25");
});

test("opens the warrant cards", async () => {
  const app = await open("./Warrants.tsx", { locale: "zh-Hans" });
  expect(app.texts()).toContain("哪天收回最多");
});

test("a narrow card cuts no figure of the warrant table or the option chain", async () => {
  // A cut figure is laid out narrower than the same one in a wide window. The test font is narrower than an app's, so
  // the chain runs out of room later here than on screen.
  for (const [entry, width, figures] of [
    ["./Warrants.tsx", 720, ["27-06-29", "9.55%", "−16.1 倍", "+31.1%"]],
    ["./Options.tsx", 670, ["1.49万", "+26.91%", "−0.86", "50.86"]],
  ] as const) {
    const app = await open(entry, { locale: "zh-Hans", width: 1400, height: 900 });
    const widths = () => figures.map((f) => Math.round(app.layout(`text:${f}`)!.width));
    const whole = widths();
    await app.setViewport(width, 900);
    expect(widths()).toEqual(whole);
  }
});

test("on a phone the warrant table and the option chain scroll beside the codes and the strikes", async () => {
  // Of one row each: the figures left to right, one list for each part that scrolls.
  for (const [entry, fixed, other, sides] of [
    ["./Warrants.tsx", "45678", "牛证 2", [["45678", "27-06-29", "17.8 倍", "0.236", "+31.1%"]]],
    ["./Options.tsx", "行权价", "只看认沽", [["1.27万", "0.40", "+26.91%", "9.01"], ["19.38", "−5.49%", "−0.60", "6,766"]]],
  ] as const) {
    const app = await open(entry, { locale: "zh-Hans", width: 375, height: 900 });
    const at = (figure: string) => app.layout(`text:${figure}`)!;
    const still = at(fixed);
    for (const figures of sides) {
      for (const [i, figure] of figures.slice(1).entries()) {
        const before = at(figures[i]!);
        expect(before.x + before.width).toBeLessThanOrEqual(at(figure).x);
        // Level with its row; a code stands above its issuer, so half a line higher.
        expect(Math.abs(at(figure).y - at(sides[0][0]).y)).toBeLessThanOrEqual(10);
      }
    }
    // The last column starts out of sight, and comes in while the code or the strike stays.
    const last = sides.at(-1)!.at(-1)!;
    expect(at(last).clipped).toBe(true);
    await app.scroll(`text:${last}`, 1000);
    expect(at(last).clipped).toBe(false);
    expect(at(fixed)).toEqual(still);
    // It stays in when another filter or side makes the table again.
    await app.press(other);
    expect(at(last).clipped).toBe(false);
  }
});

test("a sector's label ends before its cell", async () => {
  const app = await open("./App.tsx", { locale: "zh-Hans", width: 720, height: 900 });
  const label = app.layout("text:Technology · +30.6亿")!;
  expect(label.x + label.width).toBeLessThanOrEqual(app.layout("label:Technology · +30.6亿 · 变动: 2.85%")!.x);
});

test("opens the order book ladder and the chip distribution", async () => {
  const app = await open("./App.tsx", { locale: "zh-Hans" });
  expect(app.texts()).toContain("价格 (USDT)");
  expect(app.texts()).toContain("获利比例");
  // Pressing a level sums filling the book through it.
  expect(app.texts()).not.toContain("距中间价");
  await app.press("text:95,118.5");
  expect(app.texts()).toContain("距中间价");
});

for (const colorScheme of ["light", "dark"] as const) {
  test(`a segmented control follows presses and arrow keys (${colorScheme})`, async () => {
    const app = await open("./Research.tsx", { locale: "zh-Hans", platform: "macos", colorScheme });
    const on = (name: string) => app.accessibility(`role:tab[${name}]`)?.selected;
    await app.press("role:tab[利好]");
    expect([on("全部"), on("利好"), on("利空")]).toEqual([false, true, false]);
    // The only stop of the keyboard focus on the page: the list, at its selected tab.
    await app.keyboard.press("tab");
    await app.keyboard.press("right");
    expect([on("全部"), on("利好"), on("利空")]).toEqual([false, false, true]);
    await app.keyboard.press("right");
    expect([on("全部"), on("利好"), on("利空")]).toEqual([true, false, false]);
  });
}

test("every page is in English for a reader of another language", async () => {
  for (const page of ["App", "Backtest", "Bonds", "Calendar", "Ledger", "Options", "Portfolio", "Research", "Warrants", "Workbench"]) {
    const app = await open(`./${page}.tsx`, { locale: "en-US" });
    expect([page, app.texts().filter((text) => /\p{Script=Han}/u.test(text))]).toEqual([page, []]);
  }
});
