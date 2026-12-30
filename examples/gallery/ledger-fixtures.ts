import type { LedgerColumn, LedgerFigure } from "fin-ui";
import { t } from "./language";

/** Written text as a model hands it over after reading the web: units inside the cells, notes of uneven length. The companies are invented. */
export const FUNDING: LedgerFigure[] = [
  { label: t("Effective federal funds rate (12/22)", "聯邦資金有效利率（12/22）"), value: "4.14%", note: t("▲0.5pp 2025-12-22: 3.64%", "▲0.5pp 2025-12-22：3.64%") },
  { label: t("US 10-year Treasury yield (12/24)", "美國 10 年期公債殖利率（12/24）"), value: "5.04%", note: t("▲0.85pp 2026-01-02: 4.19%", "▲0.85pp 2026-01-02：4.19%") },
  { label: t("Investment-grade spread, OAS (12/23)", "投資等級債利差 OAS（12/23）"), value: "0.96%", note: t("▲0.17pp 2025-12-24: 0.79%", "▲0.17pp 2025-12-24：0.79%") },
  { label: t("High-yield spread, OAS (12/23)", "高收益債利差 OAS（12/23）"), value: "3.55%", note: t("▲0.71pp 2025-12-24: 2.84%", "▲0.71pp 2025-12-24：2.84%") },
];

export const RATES: string[][] = [
  [t("Fed target range (12/9: up 25 bp, 12–0 vote)", "Fed 目標區間（12/9 升息 1 碼，12 比 0）"), "4.00%–4.25%"],
  [t("Fed officials' median rate, end of 2027", "Fed 官員 2027 年底利率中位數"), t("4.6% (4.1% in September); central tendency 4.6%–4.9%", "4.6%（9 月時為 4.1%）；中央趨勢 4.6%–4.9%")],
  [t("Fed officials' median, end of 2028 / 2029", "Fed 官員 2028 / 2029 年底中位數"), "4.1% / 3.6%"],
  [t("Market-implied chance of a January hike", "市場隱含：1 月升息機率"), t("About 85% (FedWatch, 12/23–25, second-hand)", "約 85%（FedWatch，12/23–25，二手轉述）")],
  [t("2-year yield", "2 年期殖利率"), t("4.85%, about 0.71 points above the effective rate", "4.85%，高於有效利率約 0.71 個百分點")],
  [t("Spread, CCC and below", "CCC 級以下利差"), t("13.32%, 8.75% a year ago (stress in the tail)", "13.32%，一年前 8.75%（尾端壓力）")],
  [t("Investment-grade AI bond spread", "投資等級 AI 債利差"), ""],
];

export const COMPANY_COLUMNS: LedgerColumn[] = [
  { label: t("Company", "公司") },
  { label: t("Period", "期間") },
  { label: t("Free cash flow", "自由現金流"), align: "end" },
  { label: t("Debt / cash", "負債 / 現金") },
  { label: t("2027 clues", "2027 線索") },
];

export const COMPANIES: string[][] = [
  ["Yunfan Chips", t("Quarter to 10/25", "截至 10/25 單季"), t("+$43.8B", "+$438 億"), t("Long-term debt $32.4B", "長債 $324 億"), t("Receivables $81.0B, $38.5B in January", "應收帳款 $810 億，1 月時為 $385 億")],
  ["Lanhai Memory", t("Quarter to 12/3", "截至 12/3 單季"), t("+$36.5B (adjusted)", "+$365 億（調整後）"), t("Cash and investments about $119B", "現金與投資約 $1,190 億"), t("Plus $13.7B of customer deposits", "另收客戶訂金 $137 億")],
  ["Starbridge *", t("Q3", "第 3 季"), t("Not available", "未取得"), t("Net cash KRW 98.7T", "淨現金 98.7 兆韓元"), t("Long contracts cover over half of 2027–28 output", "長約涵蓋 2027–28 過半產出")],
  ["Beichen Foundry *", t("Q3", "第 3 季"), t("+NT$476.6B", "+NT$4,766 億"), t("Cash and securities about NT$4T", "現金與證券約 NT$4 兆"), t("2026 capex $60–64B; 2027 not announced", "2026 capex $600–640 億；2027 未公布")],
  ["Qingshi Server *", t("FY26 (to June)", "FY26（至 6 月）"), t("Operating cash flow about −$6.8B", "營業現金流約 −$68 億"), t("Raised $5.6B in June", "6 月籌資 $56 億"), t("One customer is 44% of revenue", "單一客戶占營收 44%")],
  ["Hanhai Search", t("Q3", "第 3 季"), t("−$9.1B", "−$91 億"), t("Long-term debt $125.1B, $21.6B a year ago", "長債 $1,251 億，一年前 $216 億"), t("2027 capex to “increase significantly”", "2027 capex「顯著增加」")],
  ["Yuanhang DB", t("Half year to 11/30", "截至 11/30 半年"), t("−$29.8B", "−$298 億"), t("Borrowings $134.9B; cash $33.9B", "借款 $1,349 億；現金 $339 億"), t("Free cash flow about −$5B in the second half", "下半財年自由現金流約 −$50 億")],
  ["Tianji Compute", t("First 9 months", "前 9 個月"), t("About −$17.9B", "約 −$179 億"), t("Debt principal $47.5B; cash $4.1B", "債務本金 $475 億；現金 $41 億"), t("$11.0B of principal due in 2027", "2027 到期本金 $110 億")],
];
