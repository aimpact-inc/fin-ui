import { expect, open, test } from "nsh/test";

test("each figure of a web-sourced view opens its quote, one at a time", async () => {
  const app = await open("./WebSourced.tsx", { platform: "macos", width: 900, height: 2400 });
  const at = (rest: string) => `id:web-statement >> ${rest}`;
  await app.press(at("id:web-quotes"));
  const figure = (period: number) => at(`id:web-figure-/statementChart/periods/${period}/metrics/revenue`);
  await app.press(figure(0));
  expect(app.shows(at("text:Revenue of CNY751.8 billion, up 14%"))).toBe(true);
  await app.press(figure(1));
  expect(app.shows(at("text:Revenue of CNY751.8 billion, up 14%"))).toBe(false);
  expect(app.shows(at("text:Revenue 751,766 660,257"))).toBe(true);
  await app.press(at("id:web-quotes"));
  expect(app.shows(at("id:web-figures"))).toBe(false);
});

test("a KPI strip too narrow for its figures breaks its row and cuts none", async () => {
  const below = async (width: number) => {
    const app = await open("./WebSourced.tsx", { platform: "macos", width, height: 2400 });
    const top = (text: string) => app.layout(`id:web-kpi >> text:${text}`)!.y;
    return top("Payout ratio") > top("Revenue");
  };
  expect(await below(900)).toBe(false);
  expect(await below(390)).toBe(true);
});
