import { mount, Scroll, Text, View } from "nsh";
import type { Locale } from "fin-ui";
import { EconomicCalendar } from "fin-ui";
import { researchFixtures } from "./research-fixtures";
import "./palette";

/** The economic calendar. Change `locale` to see the others. */
const locale = "zh-Hans" as Locale;
const { calendar } = researchFixtures(locale === "en" ? "en" : "zh");

function Calendar() {
  return (
    <Scroll class="flex-1 bg-background">
      <View class="m-6 gap-3 rounded-xl border border-border bg-card p-4">
        <Text class="text-sm font-semibold text-card-foreground">财经日历</Text>
        <EconomicCalendar snapshot={calendar} locale={locale} />
      </View>
    </Scroll>
  );
}

mount(Calendar);
