import { expect, open, test } from "nsh/test";

test("opens the gallery", async () => {
  const app = await open("./App.tsx");
  expect(app.texts()).toContain("fin-ui gallery");
});
