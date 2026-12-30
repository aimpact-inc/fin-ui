import { setTheme, signal, Text, View } from "nsh";
import { Button } from "nsh/base";
import { chartPalette, type ChartPaletteName } from "fin-ui";
import { t } from "./language";
import manifest from "./nsh.json";

// fin-ui's chart palettes laid over the gallery's own theme, which keeps its primary, surfaces and price colors. The
// manifest has no chart colors, so every entry imports this module: each one mounts on its own.
const PALETTES: [ChartPaletteName, string][] = [
  ["starlight", t("Starlight", "星光黄")],
  ["violet_teal", t("Violet teal", "紫青")],
  ["violet_blue", t("Violet blue", "紫蓝")],
  ["slate", t("Slate", "石板")],
];
const palette = signal<ChartPaletteName>("starlight");
function applyPalette(name: ChartPaletteName) {
  const { theme, light, dark } = manifest.theme.cssVars;
  const colors = chartPalette(name);
  setTheme({ cssVars: { theme, light: { ...light, ...colors.light }, dark: { ...dark, ...colors.dark } } });
  palette.set(name);
}
applyPalette("starlight");

export function PalettePicker() {
  return (
    <View class="flex-row flex-wrap gap-2">
      {PALETTES.map(([name, label]) => (
        <Button
          class="rounded-md border border-border px-3 py-1.5 selected:border-primary selected:bg-primary/10"
          selected={palette() === name}
          onPress={() => applyPalette(name)}
        >
          <Text class="text-sm text-foreground">{label}</Text>
        </Button>
      ))}
    </View>
  );
}
