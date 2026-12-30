import type { LedgerColumn, LedgerFigure } from "fin-ui";

/** Written text as a model hands it over after reading the web: units inside the cells, notes of uneven length. The companies are invented. */
export const FUNDING: LedgerFigure[] = [
  { label: "聯邦資金有效利率（12/22）", value: "4.14%", note: "▲0.5pp 2025-12-22：3.64%" },
  { label: "美國 10 年期公債殖利率（12/24）", value: "5.04%", note: "▲0.85pp 2026-01-02：4.19%" },
  { label: "投資等級債利差 OAS（12/23）", value: "0.96%", note: "▲0.17pp 2025-12-24：0.79%" },
  { label: "高收益債利差 OAS（12/23）", value: "3.55%", note: "▲0.71pp 2025-12-24：2.84%" },
];

export const RATES: string[][] = [
  ["Fed 目標區間（12/9 升息 1 碼，12 比 0）", "4.00%–4.25%"],
  ["Fed 官員 2027 年底利率中位數", "4.6%（9 月時為 4.1%）；中央趨勢 4.6%–4.9%"],
  ["Fed 官員 2028 / 2029 年底中位數", "4.1% / 3.6%"],
  ["市場隱含：1 月升息機率", "約 85%（FedWatch，12/23–25，二手轉述）"],
  ["2 年期殖利率", "4.85%，高於有效利率約 0.71 個百分點"],
  ["CCC 級以下利差", "13.32%，一年前 8.75%（尾端壓力）"],
  ["投資等級 AI 債利差", ""],
];

export const COMPANY_COLUMNS: LedgerColumn[] = [
  { label: "公司" },
  { label: "期間" },
  { label: "自由現金流", align: "end" },
  { label: "負債 / 現金" },
  { label: "2027 線索" },
];

export const COMPANIES: string[][] = [
  ["Yunfan Chips", "截至 10/25 單季", "+$438 億", "長債 $324 億", "應收帳款 $810 億，1 月時為 $385 億"],
  ["Lanhai Memory", "截至 12/3 單季", "+$365 億（調整後）", "現金與投資約 $1,190 億", "另收客戶訂金 $137 億"],
  ["Starbridge *", "第 3 季", "未取得", "淨現金 98.7 兆韓元", "長約涵蓋 2027–28 過半產出"],
  ["Beichen Foundry *", "第 3 季", "+NT$4,766 億", "現金與證券約 NT$4 兆", "2026 capex $600–640 億；2027 未公布"],
  ["Qingshi Server *", "FY26（至 6 月）", "營業現金流約 −$68 億", "6 月籌資 $56 億", "單一客戶占營收 44%"],
  ["Hanhai Search", "第 3 季", "−$91 億", "長債 $1,251 億，一年前 $216 億", "2027 capex「顯著增加」"],
  ["Yuanhang DB", "截至 11/30 半年", "−$298 億", "借款 $1,349 億；現金 $339 億", "下半財年自由現金流約 −$50 億"],
  ["Tianji Compute", "前 9 個月", "約 −$179 億", "債務本金 $475 億；現金 $41 億", "2027 到期本金 $110 億"],
];
