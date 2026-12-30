import { mount, Scroll, Text, View, type JSX } from "nsh";
import { CalledCalendar, CalledCbbc, CallLevelMap, CbbcPayoff, GearingScatter, IssuerVol, WarrantQuote, WarrantTable } from "fin-ui";
import { warrantFixtures } from "./warrants-fixtures";
import { lang, locale, t } from "./language";
import "./palette";

/** The warrant and CBBC cards and charts. */
const d = warrantFixtures(lang);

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
        <Frame title={t("Which one to look at", "该看哪一只")}><WarrantTable snapshot={d.table} locale={locale} /></Frame>
        <Frame title={t("Where CBBC call levels cluster", "牛熊证收回价堆在哪")}><CallLevelMap snapshot={d.levels} locale={locale} /></Frame>
        <Frame title={t("Return and risk", "回报与风险")}><CbbcPayoff snapshot={d.payoff} locale={locale} /></Frame>
        <Frame title={t("More gearing, closer to the call", "杠杆越高，离收回越近")}><GearingScatter snapshot={d.gearing} locale={locale} /></Frame>
        <Frame title={t("Which issuer prices lower", "哪家发行商定价更便宜")}><IssuerVol snapshot={d.issuerVol} locale={locale} /></Frame>
        <Frame title={t("CBBCs called today", "今天被收回的牛熊证")}><CalledCbbc snapshot={d.called} locale={locale} /></Frame>
        <Frame title={t("Busiest days for calls", "哪天收回最多")}><CalledCalendar snapshot={d.calendar} locale={locale} /></Frame>
      </View>
    </Scroll>
  );
}

mount(Warrants);
