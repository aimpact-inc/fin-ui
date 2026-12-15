import { describe, expect, open, test } from "nsh/test";

describe("fin-ui/catalog installed by tag", () => {
  test("renders a finance component through gen-ui's HybridCatalogRegistry", async () => {
    const app = await open("./App.tsx", { platform: "macos", width: 800, height: 600, host: { handlers: { diagnostic: null } } });
    await app.waitUntil(() => app.shows("id:a2ui-kpi-blk >> text:Tencent · 0700.HK"));
    expect(app.shows("id:a2ui-kpi-blk >> text:Revenue")).toBe(true);
    expect(app.host.posts().filter((p) => p.name === "diagnostic")).toEqual([]);
  });
});
