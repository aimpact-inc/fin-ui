# fin-ui

[English](README.md) | 简体中文

面向 [Native Shell (NSH)](https://github.com/longbridge/nsh) 应用的金融组件，在桌面和移动端由 Rust 绘制和驱动。fin-ui 覆盖四类金融工作：

- **投研**：K 线图、财务报表、估值带，数字按分析师的阅读习惯格式化。
- **资产管理**：资产配置、持仓、收益、回撤和归因。
- **量化**：回测报告、收益统计、风险指标、因子暴露、相关性和分布视图。
- **固定收益**：债券行情、报价簿、信用利差热力图、到期分布、收益率曲线、信用事件，以及基于纯 Rust `core::bonds` 计算的价格/收益率计算器。

`src/core` 是不依赖 NSH 的纯 Rust，所有计算都用 `cargo test` 测试。`base`、`charts` 和 `cards` 是建在它之上的 NSH 组件。

组件文档和预览见 [AiphaBee 的 fin-ui 页](https://aiphabee.com/zh-cn/developer/fin-ui)。AiphaBee 是港股研究工具，由它维护这个库。

## Gallery

[在线 Gallery](https://aimpact-inc.github.io/nsh-gallery/#fin) 在浏览器里运行的就是组件本身，由本仓库的 `main` 编译成 WebAssembly。页头的按钮切换中文和英文，页面跟随系统的浅色或深色主题。数字都是示例数据。

| 页面 | 内容 | 源码 |
| --- | --- | --- |
| [K 线工作台](https://aimpact-inc.github.io/nsh-gallery/#fin/workbench) | K 线图，带指标、画线、对比、自选、盘口和逐笔成交 | [`Workbench.tsx`](examples/gallery/Workbench.tsx) |
| [投研](https://aimpact-inc.github.io/nsh-gallery/#fin/research) | 行情头、分时图、估值带、同行对比、资金流向、分红和新闻 | [`Research.tsx`](examples/gallery/Research.tsx) |
| [资产管理](https://aimpact-inc.github.io/nsh-gallery/#fin/portfolio) | 资产配置、持仓、收益、贡献、再平衡、风险和收益率曲线 | [`Portfolio.tsx`](examples/gallery/Portfolio.tsx) |
| [回测](https://aimpact-inc.github.io/nsh-gallery/#fin/backtest) | 策略的核心指标、权益、回撤和平仓交易 | [`Backtest.tsx`](examples/gallery/Backtest.tsx) |
| [期权](https://aimpact-inc.github.io/nsh-gallery/#fin/options) | 期权链、希腊值、波动率微笑、持仓量、Gamma 敞口和策略盈亏 | [`Options.tsx`](examples/gallery/Options.tsx) |
| [窝轮牛熊证](https://aimpact-inc.github.io/nsh-gallery/#fin/warrants) | 窝轮和牛熊证的行情、排序、回报、收回价分布和发行商波动率 | [`Warrants.tsx`](examples/gallery/Warrants.tsx) |
| [债券](https://aimpact-inc.github.io/nsh-gallery/#fin/bonds) | 债券行情、报价簿、价格/收益率计算器、曲线、信用热力图和新债 | [`Bonds.tsx`](examples/gallery/Bonds.tsx) |
| [财经日历](https://aimpact-inc.github.io/nsh-gallery/#fin/calendar) | 按天列出的数据公布、利率决议和讲话 | [`Calendar.tsx`](examples/gallery/Calendar.tsx) |
| [表格](https://aimpact-inc.github.io/nsh-gallery/#fin/ledger) | 不带卡片的文字表格和重点数字 | [`Ledger.tsx`](examples/gallery/Ledger.tsx) |
| [更多组件](https://aimpact-inc.github.io/nsh-gallery/#fin/all) | 金融 catalog 的图表和卡片、加密货币、雷达图、桑基图和图表配色 | [`App.tsx`](examples/gallery/App.tsx) |

要作为原生应用运行，克隆本仓库并安装 `nsh` CLI 0.12：

```sh
nsh run examples/gallery                 # 更多组件，可切换图表配色
nsh run examples/gallery/Workbench.tsx   # 其他页面用文件名指定
```

`KLine.tsx`（全屏 K 线图，带模拟行情）和 `WebSourced.tsx`（网页来源的数字）只能这样运行。设备语言是中文时页面显示中文，其他语言显示英文。组件预期的应用主题（shadcn token 名加上 `price-up` / `price-down`）在 [`nsh.json`](examples/gallery/nsh.json) 里。

### [投研](https://aimpact-inc.github.io/nsh-gallery/#fin/research)

单只股票的行情头、分时图、净利润变动拆解和市盈率估值带。

![投研：行情头、分时价格与成交量、净利润瀑布图和市盈率估值带](docs/screenshots/research.zh-CN.png)

### [资产管理](https://aimpact-inc.github.io/nsh-gallery/#fin/portfolio)

组合概览、相对基准的收益走势、相对目标的资产配置和风险体检。

![资产管理：组合概览、收益走势图、带目标的资产配置环形图和风险指标](docs/screenshots/portfolio.zh-CN.png)

### [期权](https://aimpact-inc.github.io/nsh-gallery/#fin/options)

围绕现价的 T 型期权链、希腊值和按到期日的波动率微笑。

![期权：围绕现价的认购认沽期权链、希腊值表和波动率微笑](docs/screenshots/options.zh-CN.png)

### [窝轮与牛熊证](https://aimpact-inc.github.io/nsh-gallery/#fin/warrants)

带杠杆和打和点的窝轮行情、窝轮排序列表、回报情景和牛熊证收回价分布。

![窝轮与牛熊证：窝轮行情卡、窝轮排序表、回报图和牛熊证收回价阶梯](docs/screenshots/warrants.zh-CN.png)

### [加密行情](https://aimpact-inc.github.io/nsh-gallery/#fin/all)

现货和永续合约报价、资金费率历史和跨交易所资金费率，以及带强平区间的订单簿深度。

![加密行情：BTC 和 PEPE 报价、资金费率柱状图、跨交易所资金费率热力图和深度图](docs/screenshots/crypto-market.zh-CN.png)

### [加密交易](https://aimpact-inc.github.io/nsh-gallery/#fin/all)

持仓、账户保证金、交易信号、带回撤的账户表现、多空倾向和代币供应。

![加密交易：持仓表、保证金使用率、信号列表、账户价值曲线、多空仪表和 ARB 供应](docs/screenshots/crypto-trading.zh-CN.png)

## 状态

fin-ui 0.12 发布在 crates.io，需要 NSH 0.12；NSH 0.11 的应用继续用 fin-ui 0.11。1.0 之前 API 仍可能变化，不兼容的改动见 [Releases](https://github.com/aimpact-inc/fin-ui/releases)。

## 使用

```sh
nsh add fin-ui
```

### NSH Design 基础组件

Cargo feature `nsh-design` 让 fin-ui 的通用基础组件（`Card`、`Badge` 和分段控件）改用
[NSH Design](https://github.com/aimpact-inc/nsh-design) 的样式，跟随应用的控件默认值：

```sh
nsh add fin-ui --features nsh-design
```

默认关闭，此时 crate 不依赖 NSH Design。表格、涨跌色、缺失值、日期等金融部分始终由 fin-ui 自己实现。

### gen-ui 金融 catalog

fin-ui 的 A2UI v1.0 金融 catalog（`aimpact-inc/fin-ui/finance/v1`）通过
[gen-ui](https://github.com/aimpact-inc/gen-ui) 0.10 渲染，Rust 和 TSX 应用都能注册。`fin-ui-catalog` 发布在 crates.io 和
GitHub 仓库，TSX leaf catalog（`fin-ui/catalog`）从 GitHub 仓库安装；crates.io 上的 `fin-ui` crate 只含组件，不依赖
gen-ui。`v0.5.0` 及更早的 tag 里是 gen-ui 0.2 的 catalog。

Rust 应用把 `fin-ui-catalog` crate（`catalog/rust`）注册到 `gen-ui-nsh`，不经过 JS：

```toml
fin-ui-catalog = "0.12"
gen-ui-nsh = "0.10"
```

```rust
use fin_ui_catalog::{FinanceCatalogOptions, Locale, finance_catalog, finance_catalog_definition};
use gen_ui_nsh::{CatalogRegistryHandle, gen_ui_surface};

let options = FinanceCatalogOptions { locale: Locale::ZhHans, ..Default::default() };
let registry = CatalogRegistryHandle::with_standard();
registry.with_mut(|r| r.register_native_catalog(finance_catalog_definition(), finance_catalog(options)))?;
gen_ui_surface().catalog_registry_id(Some(registry.id()))
```

`FinanceCatalogOptions` 决定语言、涨跌色约定和可以打开的事件链接来源，文案、卡片 class、`on_open_link` 和 `render_fallback`
由 surface 提供。要切换时，用新选项在另一个 registry 里注册，再把它的 ID 交给 surface。snapshot 解码失败时向 surface 返回 `Err`，由
surface 绘制 `render_fallback`（或默认失败块）并发出 `COMPONENT_ERROR` 诊断。

TSX 应用把 `fin-ui/catalog` 注册为 leaf catalog：

```tsx
import { GenUiSurface, HybridCatalogRegistry } from "nsh-gen-ui";
import { financeCatalog } from "fin-ui/catalog";

const registry = new HybridCatalogRegistry().registerLeafCatalog(financeCatalog({ strings, locale: "zh-Hans" }));
<GenUiSurface botId={botId} itemKey={itemKey} surface={surface} catalogRegistry={registry} strings={strings} />
```

选项写成读取 signal 的 getter（`get locale() { return locale(); }`）时，屏幕上的卡片会跟着切换。snapshot 解码失败的 block 显示
surface 的 `renderFallback`。事件链接经 `openLink` 打开，只限 `allowedOrigins` 里的来源。

每个 snapshot 都可以写上数据来源 `source`（"HKEX filings"），两种注册方式都会在数据日期旁边画一行“数据来源：…”（`SourceLine`）。`FigureChip` 用一行写出一个核验过的数值：它是什么、数值、带 ▲/▼ 和正负号并按读者涨跌色着色的变动、时间，没有卡片外框和标题；读屏只读一句话。直接使用时，`<FigureChip pressable onPress={…} />` 是一个按钮，按下后打开什么由应用决定。`StatementSankey` 用桑基图画出一期报表各行之间的流向，比如收入流向成本和利润：哪些行、各行的色调和连线都由 snapshot 给出，卡片自己不写死任何一行。连线不能流回来路上的行，除了流向起点，任何一行流出的金额都不能超过流入。`SectorMap` 按工具给出的排名列出各板块，画成一列热力图：每行按涨跌幅以 0 为中心着色，颜色取主题的 `heat-low` / `heat-high`，行名后写带正负号的净流入（`银行 · +12.3亿`）；缺失的数值留空，工具给出的原因列在图下。`SecuritySummary` 是证券概况，不含价格：按 catalog 的语言写名称（snapshot 带 `en`、`zhHans`、`zhHant` 三个名称，zh-HK 读 `zhHant`），再写代码、交易所、市场和货币。外框的标的行用同一个名称；应用可以用 `securityName(names, locale)` 取到它。

Host 端（catalog 定义和领域 adapter）是 npm 上的 `@aimpact-inc/fin-ui-spec`，见下文。

### 网页来源的数字

第二个 catalog `aimpact-inc/fin-ui/finance-web/v1` 用来画模型在公开网页上读到的数字。它只有一个组件 `WebSourced`，里面是 KPI 条、指标表、报表图或同行对比中的一种，用同一套代码绘制。图上方始终写着“网页来源 · 未核实”、网站、数据日期和读取日期，这个标记不能关闭。图下方可以逐个打开数字，看到网页原文、网页上的项目名、原样的数字（`32.47分 → CNY 0.3247`）和网址。

- 它不属于金融 catalog。渲染端没有声明它时，gen-ui 的 Host 会把该区块换成升级提示。Rust 应用注册 `web_sourced_catalog`，TSX 应用注册 `webSourcedCatalog`。
- 数字缺少网页原文或引文、金额缺少币种时，不会画出来。
- fin-ui 只检查证据是否齐全。引文是否真的在网页上、数字换算是否正确，由读取网页的 Host 检查。
- 只有 `allowed_origins` / `allowedOrigins` 里的来源可以点开，`*` 表示任何网页；导出时网址一律是纯文字。

`renderWebSourcedSvg` 画出供打印的图，标记、每个数字的网页原文和编号网址都在图里。`webSourcedTables` 给出数据表，每一行数字都带标记；指标表没有图，只有数据表。

## 组件说明

`RadarChart` 把一个或几个对象的多项指标画在围绕中心的辐条上，比如组合与基准的因子暴露对比：`axes` 列出辐条（至少三条，每条可写外圈对应的 `max`，默认取该辐条上的最大值），`series` 按辐条顺序给出每个对象的数值。各序列依次使用图表色；没有 `accessibilityLabel` 时，读屏会逐个读出每个序列和它的数值。

`GammaExposure` 显示期权链的 Gamma 敞口：标的每涨跌 1%，未平仓合约的 Delta（按金额计）变化多少，按行权价和到期日排成热力图。它用和 `OptionChain` 相同的 snapshot，另外给出合约乘数 `multiplier`，可选 `ratePercent` 和 `dividendYieldPercent`，Gamma 由隐含波动率算出。网格上方是净敞口、认购与认沽敞口最大的行权价（认购墙、认沽墙），以及净敞口变号的价格。认购计正、认沽计负，这是“做市商持有认购、卖出认沽”的通行假设，持仓量本身并不说明谁持有哪一边。报价缺少隐含波动率、持仓量或剩余时间的格子留空，也不计入任何数字，网格下方会写明有几格。网格只显示离现价最近的 15 个行权价，各项数字则计入全部。

`BacktestReport` 从上到下展示一次策略回测：核心指标、账户权益（对照初始资金）及其回撤，以及平仓交易（新的在前，每页十笔）。每日权益和交易由应用的回测引擎给出，其余由 fin-ui 计算：净利润、最大回撤和夏普比率（不计无风险利率，按 `periodsPerYear` 年化，股票市场填 252，全天候市场填 365）来自权益曲线，包含未平仓部位；胜率、盈利因子、平均盈利和平均亏损按平仓交易统计。点按一笔交易会通过 `onTradeSelect` 送出它的 `id`，再点一次送出 `null`；应用把它作为 `selected` 传回，曲线就会标出持仓的日子，也可以据此在 `KLine` 上定位到对应的 K 线。

`EconomicCalendar` 按天列出数据公布、利率决议和讲话，每条有重要性、公布值、预测值和前值，可以切换成只看重要的。snapshot 里的 `events` 顺序不限：卡片按 `date` 和 `time` 排序，两者都用卡片上写明的 `timeZone`，没有 `time` 的排在当天最前。`kind` 和 `unit` 决定数字的写法。已公布且有预测值的，会写明与预测相差多少；数字变大是好是坏要看是哪项数据，所以不用涨跌色。

## Ledger 表格

`LedgerTable` 和 `LedgerFigures` 把写好的文字排成好读的表格和重点数字，直接放在页面上，外面没有卡片。单元格都是字符串，所以没有经过数据工具验证的内容也能用；金融卡片仍然只接受 snapshot。

```tsx
import { LedgerFigures, LedgerTable } from "fin-ui";

<LedgerFigures items={[{ label: "10 年期公债收益率", value: "5.04%", note: "年初 4.19%" }]} />
<LedgerTable
  label="现金与负债"
  columns={[{ label: "公司" }, { label: "自由现金流", align: "end" }, { label: "说明" }]}
  rows={[["NVIDIA", "+$438 亿", "应收账款比 1 月翻了一倍"]]}
/>
```

各列按内容分配宽度，长文字换行。表格不会横向滚动：放不下时，每一行变成一个条目，单元格上下排列。表头全部留空（标签和数值成对）时不画表头行。

## 图表配色

图表按名称从应用主题读取颜色：序列和线条用 `chart-1` 到 `chart-5`，热力图填色用 `heat-low` / `heat-high`。主题里缺少这两个热力图 token 时，`Heatmap` 会显示一行提示，写明缺哪个 token，不画表格。`chartPalette(name)` 返回一组内置的七个颜色，格式是 `{ light, dark }` token 表：`starlight`（蓝色序列，热力图从蓝到星光黄，默认）、`violet_teal`、`violet_blue` 和 `slate`。每组的序列色在白色或 `#222221` 卡片上对比度都至少 4.5:1。把配色叠在应用自己的 token 上，再传给 `setTheme`；主色、底色和涨跌色仍由应用决定。

```tsx
import { setTheme } from "nsh";
import { chartPalette } from "fin-ui";
import manifest from "./nsh.json";

const { theme, light, dark } = manifest.theme.cssVars;
const colors = chartPalette("starlight");
setTheme({ cssVars: { theme, light: { ...light, ...colors.light }, dark: { ...dark, ...colors.dark } } });
```

## K 线图

`KLine` 是图表，`KLineToolbar` 是它的工具栏；[K 线工作台](https://aimpact-inc.github.io/nsh-gallery/#fin/workbench)把它们和自选、盘口、逐笔成交、agent 放在一起。

运行 `nsh run examples/gallery/KLine.tsx` 查看全屏 K 线图。在 iOS 和 Android 上，`KLine` 默认显示十字线、放大、缩小和重置按钮。直屏时工具栏在图表下方，宽屏横向布局时移至右侧。容器太小、放不下 48 点触控区时，工具栏会隐藏。传入 `tools={false}` 可关闭工具栏，桌面端传入 `tools` 可开启。`locale` 决定按钮的无障碍名称和提示语言。

点十字线查看收盘价，拖动图表查看其他交易日。锁定十字线后，缩放以它为中心。旋转屏幕会在柱间距允许的范围内保留相对缩放比例。重置会清除十字线，回到最新一段行情。安全区留白由外层视图处理。

`data` 可以在图表显示时更新。最后一根 K 线跳动、新增一根 K 线，或在前面补上一页更早的 K 线，都会保留读者当前的位置和缩放；最新一根在屏幕上时，新 K 线会自动滚入。其他数据（换标的或换周期）会重新开始。最早一根 K 线出现在屏幕上时，`onReachStart` 会带着它的 `date` 触发，`data` 每个长度只触发一次：这时加载更早一页并放在前面。画廊的 `KLine.tsx` 用模拟行情演示了这两点。

`indicators` 列出要画的指标，每项是一个 `name` 加可选的 `params`，例如 `[{ name: "ma", params: [5, 10, 20] }, { name: "boll" }, { name: "macd" }, { name: "rsi", params: [6, 14] }]`。可用名称有 `ma`、`ema`、`sma`、`boll`、`bbi`、`sar`、`avp`、`macd`、`rsi`、`kdj`、`bias`、`brar`、`cci`、`dmi`、`cr`、`psy`、`dma`、`trix`、`obv`、`vr`、`wr`、`mtm`、`emv`、`ao`、`roc`、`pvt` 和 `vol`，即 KLineChart 全部 27 个内置指标。MA、EMA、SMA、BOLL、BBI、SAR（每根 K 线一个点）和 AVP 画在主图上，VOL 在成交量窗格里加均线，其余指标按给出的顺序各占下方一个窗格（AO 画成柱状图）。计算方式和默认参数与 KLineChart 内置指标一致；K 线不带成交额，所以 AVP 用收盘价按成交量加权。参数缺失或无效时用常用默认值。设置 `indicators` 后，它会取代 `overlay`、`indicator` 和成交量均线。

`chartType` 决定主图怎么画：`candle`（默认）、`hollowCandle`（空心蜡烛）、`ohlc`（美国线）、`line`（收盘线）、`area`（面积图）或 `heikinAshi`（平均 K 线）。收盘线和面积图用 `lineClass` 的颜色，面积填充会画得较淡。平均 K 线只改变蜡烛本身：指标、最新价、图例和十字光标仍用真实价格。`priceScale` 决定价格轴的刻度：`linear`（默认）、`log`（对数，相同涨跌比例占相同高度；有价格小于或等于零时仍用线性），或 `percent`（百分比，坐标轴、最新价和十字光标标签显示相对于第一根可见 K 线收盘价的涨跌幅）。

app 或 agent 用 `fin-ui` 导出的 `applyKLineCommand(indicators, command, data)` 修改 `indicators` 列表。命令是 `{ op, name?, params?, last? }`：`list`、`add`、`update`、`remove`、`clear`，或 `compute`（在 `data` 上算出某个指标的数值，不改变图上显示的内容）。命令严格校验参数，不抛异常：返回 `{ ok, indicators, catalog?, lines?, dates?, error? }`，其中 `indicators` 是交回给图表的新列表，`error` 是 `{ code, message }`。`kLineCommandSchema()` 返回由指标目录生成的命令 JSON schema，可直接注册成 agent 的工具；`@aimpact-inc/fin-ui-spec` 里同一份文件是 `kline-command.schema.json`。

`drawings` 在价格区画线：`trendLine`、`ray`、`extendedLine`、`horizontalLine`、`horizontalRay`、`verticalLine`、`parallelChannel`、`rectangle`、`fibRetracement`、`priceRange`、`riskReward` 和 `text`。`riskReward` 用来规划一笔交易：三个点依次是进场、目标和止损，盈利区用 `upClass` 着色，亏损区用 `downClass`，并标出盈亏比（`R/R 2.00`）；目标高于进场价是做多，低于是做空。每个画线是 `{ id, kind, points, text?, color?, locked?, source? }`，点锚定在 K 线的日期上，所以平移、缩放、加载更多 K 线时都跟着 K 线走。`color` 选 `drawingClasses` 里的一项，比如 `stroke-chart-2 fill-chart-2 text-chart-2`。agent 用 `applyKLineDrawingCommand(drawings, command, data)` 修改这个列表：`list`（每个画线和它读出的数值，比如趋势线延伸到最后一根 K 线时的价格，以及所有画线类型）、`add`、`update`、`remove` 或 `clear`。它新加的画线标为 `source: "agent"`；锁定的画线只能在解锁的那次 update 里修改；`clear` 保留锁定的画线。和指标命令一样它不抛异常：返回 `{ ok, drawings, id?, readings?, kinds?, error? }`。`kLineDrawingCommandSchema()` 返回它的 JSON schema；`@aimpact-inc/fin-ui-spec` 里同一份文件是 `kline-drawing-command.schema.json`。

用户也能直接画。把 `drawingTool` 设为某种画线，点一下（或点击）放一个点，拖一下一次放两个点；工具会一直开着，直到应用把它清掉，通常在 `onDrawingComplete` 里。没有工具时，按在画线上会选中它（`onDrawingSelect`）并显示端点，拖动可以移动整条画线或某个端点，Escape 取消选中，Delete 删除；锁定的画线能选中但不能移动。每次改动都通过 `onDrawingsChange` 给出完整列表，应用保存后再传回 `drawings`，所以用户和 agent 的画线是同一个列表。

`KLineToolbar` 是工作台的工具栏：应用给的每个 `periods` 一个按钮，再加几个菜单：图表类型和价格坐标（含成交量和最高最低价开关）、按主图和副图分组的指标、按类分组的画线工具，以及“更多”（清除画线、恢复默认）。它自己不存状态：应用保存 `settings`（`{ chartType, priceScale, volume, extremes, period?, indicators? }`）和 `drawingTool`，传给 `KLine` 也传回工具栏，再根据 `onSettingsChange`、`onPeriodChange`（加载该周期的 K 线）、`onDrawingToolChange` 和 `onClearDrawings` 更新。agent 用 `applyKLineViewCommand(settings, command, periods)` 改同一份设置：`get`、`setChartType`、`setPriceScale`、`setPeriod`（必须是 `periods` 之一，否则返回 `unknownPeriod`）、`setVolume`、`setExtremes` 和 `reset`（周期保留不变）。它不抛异常：返回 `{ ok, settings, periods?, error? }`。`kLineViewCommandSchema()` 返回它的 JSON schema；`@aimpact-inc/fin-ui-spec` 里同一份文件是 `kline-view-command.schema.json`。要在下次打开时恢复设置，把它存成 JSON 放进应用自己的存储，再用 `restoreKLineSettings(saved, periods)` 读回：每个字段单独检查，图表已经不认的类型、周期或指标会回到默认值并列在 `dropped` 里，其他字段照常保留。`examples/gallery/Workbench.tsx` 把工具栏、图表和 agent 的三种命令放在一起演示。

“更多”里还有“截图”，工具栏最后是全屏按钮。NSH 截不到 canvas 画的内容，所以 `onScreenshot` 只是请应用出图，由 `renderKLineSvg(data, settings, drawings, view, options)` 画：同样的 K 线、设置和画线，画成一个自包含的 SVG，范围由 `view`（`{ session?, from?, to?, height? }`）指定，`options` 和 `renderChartSvg` 的一样。`KLine` 的 `onRangeChange` 会在读者平移、缩放时发出屏幕上最早和最新的日期，把它们作为 `from` 和 `to` 传入，就是读者眼前的这一段。应用保存这个 SVG，需要 PNG 时自己转换；agent 也可以调用它，把自己画的线给人看。`onFullscreenChange` 请求铺满窗口或退出：应用保存 `fullscreen`，传回工具栏，并把工作台排成铺满窗口，图表不会重建。桌面端还可以把窗口本身设为全屏（`nsh/desktop` 的 `toggleFullScreen`）。

图表旁边，`<KLineWatchlist items={…} selected={symbol} onSelect={…} />` 列出读者关注的代码，每行有最新价、涨跌幅（保留两位小数）和 `closes` 画的走势小图；点一行发出带代码的 `onSelect`，应用加载它的 K 线，再作为 `selected` 传回。`<KLineTradeTape trades={…} />` 显示最新成交，`trades` 按到达顺序从旧到新传入，最新的排在最上面，主动买入的价格用上涨色，主动卖出用下跌色；`rows`、`priceDecimals`、`quantityDecimals` 控制行数和小数位。再配上 `OrderBook` 盘口，就是工作台的侧栏。示例里的 Workbench 按代码分别保存画线，窗口够宽时才显示侧栏。

`compares` 在价格区叠加最多四个其他标的的折线，每项是 `{ name, data }`，`data` 只读 `date` 和 `close`（直接传应用已有的 K 线即可），颜色用 `compareClasses`，比如 `stroke-chart-3 text-chart-3`。每条线都从屏幕上第一根 K 线的收盘价出发，按该标的此后的涨跌幅走，读者平移时重新对齐，所以它回答的是“这一段谁涨得多”；图例写出各自的涨跌幅。配合 `priceScale` 的 `percent` 使用，坐标轴读到的就是这些涨跌幅。对方市场休市的日子沿用上一个收盘价，数据结束后折线也结束。`renderKLineSvg` 不画对比标的。

多图联动由应用串起来。`onRangeChange` 和 `onCrosshairChange` 告诉应用一个图表显示的日期段和十字线所在的日期；把它们作为 `linkedRange`（`{ from, to }`）和 `linkedCrosshair` 传给其他图表，它们就显示同一段时间，并把十字线放在该日期当天或之前的最后一根 K 线上，不论代码或周期是否相同。接收联动范围或十字线的图表不会再发出事件，所以双向联动不会来回回响。`KLineToolbar` 的 `layouts`（例如 `[1, 2, 4]`）会加一个选择图表数量的菜单，发出 `onLayoutChange`，并勾选 `layout`。示例里的 Workbench 可以并排两图，或排成四宫格。

另有三种标记帮读者定位 K 线。`markers` 里带 `risk: true` 的一项是风险提示（停牌、警示标记等），画成 K 线低点下方的小方块，颜色用 `riskClass`，宜用中性色。`extremes` 在屏幕上可见 K 线的最高价和最低价旁边标出价格；图宽至少 480 点时，再在价格区画一条横穿的虚线。它对应设置里的 `extremes`，工具栏和 `setExtremes` 都能开关。`adjustmentCutoff` 是复权截止的日期，图上在它之前的那根 K 和它当天（或之后第一根）K 之间画一条竖虚线，标注“复权截点”。这些参考线和标签都用 `referenceClass`。

`volumeProfile` 画出屏幕上这些 K 线在各价位的成交量：24 行横条，从价格区右缘向左画在 K 线后面，颜色用 `volumeProfileClass`。成交最多的价位（POC）颜色最深并标出价格（`POC 43.55`）；它周围合计占成交量 70% 的几行是价值区，比其余的深。平移和缩放时跟着重算。K 线本身不说明成交落在哪个价位，所以每根的成交量按最低价到最高价平均分摊：周期越短越接近实际。`renderKLineSvg` 目前不画它。

## 静态投影

`renderChartSvg(item, options)`（Rust 为 `cards::print::render_chart_svg`）把 catalog 条目的视图画成一个自包含的 SVG：颜色写字面值，没有 class 和 `id`，所有文字都转义。用在不运行 NSH、或截不到 canvas 的地方：打印文档、分享的研报页、邮件。它覆盖 17 个 catalog 组件中的 16 个：八种图表（含 `statement_sankey` 和 `sector_map`）、七种卡片（`kpi_strip`、`metric_compare`、`shareholding`、`change_list`、`event_timeline`、`valuation_sensitivity`、`security_summary`）和单行的 `figure_chip`。`metric_table` 在屏幕上本来就是表格，它的投影就是 `financeTables`，即每个组件都有的数据表。`packages/fin-ui-static` 里的 WebAssembly 模块也带上了工作台的 `renderKLineSvg`，网页和服务端不用 NSH 也能把 K 线连同指标和画线画成 SVG。snapshot 写了 `source` 时，SVG 末尾和它的每张数据表都带上同一行“数据来源：…”，和屏幕上 catalog 画在数据日期旁边的那一行一致。

卡片画全：`event_timeline` 写出所有事件，而不是屏幕上的前三条；工具留空的数值保持留空，并在下方写出原因，因为纸面上没有可以点开的提示。在 `palette` 里传入应用的 token（`foreground`、`mutedForeground`、`border`、`muted`、`chart`、`priceUp`、`priceDown`、`heatLow`、`heatHigh`）；SVG 内嵌在定义了 CSS 变量的页面里时，也可以直接传 CSS 变量。打印的 `sector_map` 把涨跌幅写在色块旁边而不是色块上，因为 SVG 无法知道半透明填色下面的页面底色。空列表（没有事件、没有异动）会抛错：这时只打印数据表的空状态文案。

`packages/fin-ui-static`（`@aimpact-inc/fin-ui-static`）把同一套投影提供给不运行 NSH 的应用：这份代码编译成的 WebAssembly 模块（没有任何导入），加一个小的加载器。详见它的 README。

## JS/TS 契约包

`packages/fin-ui-spec`（`@aimpact-inc/fin-ui-spec`）是给不运行 NSH 的 JS 和 TS 使用方的 snapshot 传输契约：每个 snapshot 的 JSON Schema、其枚举和显示 props，TypeScript 类型（`FinanceSnapshotMap`、`FinancePropsMap`、`FinanceComponent` 等），带 fin-ui 边界和跨字段规则的校验器，以及以 `FIN_UI_LIMITS` 导出的金融限制。它没有依赖。契约文件由 `src/cards/spec` 生成，过期时 `cargo test` 会失败；用下面的命令重新生成：

```sh
FIN_UI_BLESS=1 cargo test --test spec_package
```

## 许可证

Apache-2.0。见 [LICENSE](LICENSE) 和 [NOTICE](NOTICE)。
