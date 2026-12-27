import { mount, Scroll, Text, View, type JSX } from "nsh";
import { LedgerFigures, LedgerTable, type Locale } from "fin-ui";
import { COMPANIES, COMPANY_COLUMNS, FUNDING, RATES } from "./ledger-fixtures";

const locale = "zh-Hant" as Locale;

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
        <Section title="資金成本現況">
          <LedgerFigures items={FUNDING} locale={locale} />
        </Section>
        <Section title="利率路徑與 AI 信用">
          <LedgerTable label="利率路徑與 AI 信用" columns={[{ label: "" }, { label: "", align: "end" }]} rows={RATES} locale={locale} />
        </Section>
        <Section title="代表公司的造血與負債">
          <LedgerTable label="代表公司的造血與負債" columns={COMPANY_COLUMNS} rows={COMPANIES} locale={locale} />
        </Section>
      </View>
    </Scroll>
  );
}

mount(Ledger);
