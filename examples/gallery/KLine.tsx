import { mount, platform, safeArea, Text, View } from "nsh";
import { KLine } from "fin-ui";
import { FIXTURES } from "./fixtures";
import "./palette";

const { subject, currency, bars, asOf } = FIXTURES["w04"]!.snapshot;

mount(() => (
  <View class="flex-1 bg-background" style={{
    paddingTop: safeArea().top, paddingBottom: safeArea().bottom,
    paddingLeft: safeArea().left, paddingRight: safeArea().right,
  }}>
    <View class="flex-row items-center justify-between px-3 py-2">
      <Text class="text-sm font-semibold text-foreground">{subject.code} · {currency}</Text>
      <Text class="text-xs text-muted-foreground">As of {asOf}</Text>
    </View>
    <KLine
      class="flex-1"
      data={bars}
      tools={platform.desktop || undefined}
      accessibilityLabel="Price history"
      upClass="fill-price-up stroke-price-up"
      downClass="fill-price-down stroke-price-down"
      flatClass="fill-muted-foreground stroke-muted-foreground"
      seriesClasses={["stroke-chart-1", "stroke-chart-3", "stroke-chart-4", "stroke-chart-5"]}
      gridClass="stroke-border"
      crosshairClass="stroke-muted-foreground"
      labelClass="text-xs text-muted-foreground"
      tagClass="bg-muted px-1 rounded-sm"
    />
  </View>
));
