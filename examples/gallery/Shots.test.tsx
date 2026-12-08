import { open, test } from "nsh/test";

for (const scheme of ["light", "dark"] as const) {
  test(`shot ${scheme}`, async () => {
    const app = await open("./App.tsx", { colorScheme: scheme, size: { width: 1100, height: 900 } });
    await app.screenshot(`/tmp/finui-shots/gallery-${scheme}.png`);
  });
}
