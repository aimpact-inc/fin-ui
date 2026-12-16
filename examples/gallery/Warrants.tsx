import { mount, Scroll, Text, View, type JSX } from "nsh";
import type { Locale } from "fin-ui";
import { CalledCalendar, CalledCbbc, CallLevelMap, CbbcPayoff, GearingScatter, IssuerVol, WarrantQuote, WarrantTable } from "fin-ui";
import { warrantFixtures } from "./warrants-fixtures";
import "./palette";

/** The warrant and CBBC cards and charts. Change `locale` to see the others. */
const locale = "zh-Hans" as Locale;
const d = warrantFixtures(locale === "en" ? "en" : "zh");

function Frame(props: { title: string; children?: JSX.Element }) {
  return (
    <View class="gap-3 rounded-xl border border-border bg-card p-4">
      <Text class="text-sm font-semibold text-card-foreground">{props.title}</Text>
      {props.children}
    </View>
  );
}

function Warrants() {
  return (
    <Scroll class="flex-1 bg-background">
      <View class="gap-4 p-6">
        <Frame title={d.quote.name}><WarrantQuote snapshot={d.quote} locale={locale} /></Frame>
        <Frame title="该看哪一只"><WarrantTable snapshot={d.table} locale={locale} /></Frame>
        <Frame title="牛熊证收回价堆在哪"><CallLevelMap snapshot={d.levels} locale={locale} /></Frame>
        <Frame title="回报与风险"><CbbcPayoff snapshot={d.payoff} locale={locale} /></Frame>
        <Frame title="杠杆越高，离收回越近"><GearingScatter snapshot={d.gearing} locale={locale} /></Frame>
        <Frame title="哪家发行商定价更便宜"><IssuerVol snapshot={d.issuerVol} locale={locale} /></Frame>
        <Frame title="今天被收回的牛熊证"><CalledCbbc snapshot={d.called} locale={locale} /></Frame>
        <Frame title="哪天收回最多"><CalledCalendar snapshot={d.calendar} locale={locale} /></Frame>
      </View>
    </Scroll>
  );
}

mount(Warrants);
