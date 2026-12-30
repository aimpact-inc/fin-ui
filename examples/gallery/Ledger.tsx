import { mount, Scroll, Text, View, type JSX } from "nsh";
import { LedgerFigures, LedgerTable, type Locale } from "fin-ui";
import { lang, t } from "./language";
import { COMPANIES, COMPANY_COLUMNS, FUNDING, RATES } from "./ledger-fixtures";

// The Chinese sample is in traditional characters, unlike the other pages'.
const locale: Locale = lang === "en" ? "en" : "zh-Hant";

function Section(props: { title: string; children?: JSX.Element }) {
  return (
    <View class="gap-3">
      <Text class="text-base font-semibold text-foreground">{props.title}</Text>
      {props.children}
    </View>
  );
}

function Ledger() {
  return (
    <Scroll class="flex-1 bg-card">
      <View class="gap-9 p-6">
        <Section title={t("Cost of funding now", "資金成本現況")}>
          <LedgerFigures items={FUNDING} locale={locale} />
        </Section>
        <Section title={t("Rate path and AI credit", "利率路徑與 AI 信用")}>
          <LedgerTable label={t("Rate path and AI credit", "利率路徑與 AI 信用")} columns={[{ label: "" }, { label: "", align: "end" }]} rows={RATES} locale={locale} />
        </Section>
        <Section title={t("Cash flow and debt of selected companies", "代表公司的造血與負債")}>
          <LedgerTable label={t("Cash flow and debt of selected companies", "代表公司的造血與負債")} columns={COMPANY_COLUMNS} rows={COMPANIES} locale={locale} />
        </Section>
      </View>
    </Scroll>
  );
}

mount(Ledger);
