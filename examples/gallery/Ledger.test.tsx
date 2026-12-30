import { expect, open, test } from "nsh/test";

test("a ledger keeps its columns where they fit, and turns each row into an entry where they do not", async () => {
  const wide = await open("./Ledger.tsx", { locale: "zh-Hans", width: 760, height: 1400 });
  await wide.waitFor("role:columnheader");
  expect(wide.count("role:columnheader")).toBe(5);
  expect(wide.texts().filter((text) => text === "自由現金流").length).toBe(1);

  const narrow = await open("./Ledger.tsx", { locale: "zh-Hans", width: 384, height: 1400 });
  // Every company now names its own cash flow, so nothing is off to the side.
  await narrow.waitUntil(() => narrow.texts().filter((text) => text === "自由現金流").length === 8);
  expect(narrow.count("role:columnheader")).toBe(0);
  expect(narrow.texts()).toContain("+$438 億");
});
