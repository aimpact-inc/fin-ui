import { mount, Scroll, Text, View } from "nsh";
import { EconomicCalendar } from "fin-ui";
import { researchFixtures } from "./research-fixtures";
import { lang, locale, t } from "./language";
import "./palette";

/** The economic calendar. */
const { calendar } = researchFixtures(lang);

function Calendar() {
  return (
    <Scroll class="flex-1 bg-background">
      <View class="m-6 gap-3 rounded-xl border border-border bg-card p-4">
        <Text class="text-sm font-semibold text-card-foreground">{t("Economic calendar", "财经日历")}</Text>
        <EconomicCalendar snapshot={calendar} locale={locale} />
      </View>
    </Scroll>
  );
}

mount(Calendar);
