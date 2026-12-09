import { expect, open, test } from "nsh/test";

test("opens the gallery", async () => {
  const app = await open("./App.tsx");
  expect(app.texts()).toContain("fin-ui gallery");
  expect(app.texts()).toContain("中间价");
  expect(app.texts()).toContain("费率差");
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
