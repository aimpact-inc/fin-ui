/* @ts-self-types="./contract.d.ts" */
// Generated from src/cards/spec by `FIN_UI_BLESS=1 cargo test --test spec_package`. Do not edit.

/** JSON Schema (2020-12) of every contract type, with fin-ui's cross-field rules as `x-fin-ui-rules`. */
export const schema = {
  "$comment": "Generated from src/cards/spec by `FIN_UI_BLESS=1 cargo test --test spec_package`. Do not edit.",
  "$defs": {
    "AdjustmentBasis": {
      "description": "How prices are adjusted for corporate actions (splits, dividends).\n\n- `unadjusted`: Prices as traded.\n- `forward`: Earlier prices adjusted to the latest share basis.\n- `backward`: Later prices adjusted to the earliest share basis.",
      "enum": [
        "unadjusted",
        "forward",
        "backward"
      ],
      "type": "string"
    },
    "AmountMetric": {
      "additionalProperties": false,
      "description": "A statement line which always measures an amount.",
      "properties": {
        "id": {
          "description": "The metric identifier.",
          "maxLength": 64,
          "minLength": 1,
          "type": "string"
        },
        "kind": {
          "$ref": "#/$defs/AmountMetricKind",
          "description": "The amount kind."
        },
        "label": {
          "description": "The data tool's display label.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        }
      },
      "required": [
        "id",
        "label",
        "kind"
      ],
      "type": "object"
    },
    "AmountMetricKind": {
      "description": "The only metric kind accepted by a statement chart.\n\n- `amount`: An amount in the snapshot's currency and unit.",
      "enum": [
        "amount"
      ],
      "type": "string"
    },
    "BookLevel": {
      "additionalProperties": false,
      "description": "A price level of an order book.",
      "properties": {
        "price": {
          "description": "Price in the quote asset.",
          "type": "number"
        },
        "quantity": {
          "description": "Size resting at the price, in the base asset.",
          "type": "number"
        }
      },
      "required": [
        "price",
        "quantity"
      ],
      "type": "object"
    },
    "ChangeKind": {
      "description": "How a precomputed change is given.\n\n- `percent`: Percent change.\n- `pp`: Percentage points (a percent metric only).\n- `abs`: The difference, in the metric's own measure.",
      "enum": [
        "percent",
        "pp",
        "abs"
      ],
      "type": "string"
    },
    "ChangeListEntry": {
      "additionalProperties": false,
      "description": "One watchlist entry with a precomputed change.",
      "properties": {
        "changePercent": {
          "anyOf": [
            {
              "type": "number"
            },
            {
              "type": "null"
            }
          ],
          "description": "Change in percent, or null."
        },
        "code": {
          "description": "Security code.",
          "maxLength": 120,
          "type": "string"
        },
        "name": {
          "description": "Security name.",
          "maxLength": 120,
          "type": "string"
        },
        "note": {
          "description": "Note from the data tool.",
          "maxLength": 240,
          "type": "string"
        },
        "series": {
          "description": "Sparkline values. The Host allows an empty series or at least two points.",
          "items": {
            "type": "number"
          },
          "maxItems": 250,
          "type": "array"
        }
      },
      "required": [
        "code",
        "name",
        "changePercent",
        "series",
        "note"
      ],
      "type": "object",
      "x-fin-ui-rules": [
        {
          "items": "series",
          "rule": "notSingle"
        }
      ]
    },
    "ChangeListProps": {
      "$ref": "#/$defs/FinanceProps",
      "description": "Display options for a change list."
    },
    "ChangeListSnapshot": {
      "additionalProperties": false,
      "description": "Changes for a watchlist.",
      "properties": {
        "asOf": {
          "description": "ISO date of the snapshot.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "items": {
          "description": "Watchlist entries, in tool order.",
          "items": {
            "$ref": "#/$defs/ChangeListEntry"
          },
          "maxItems": 50,
          "type": "array"
        },
        "source": {
          "description": "The data source's display name, as the data tool gave it (\"HKEX filings\"), when it names one.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        }
      },
      "required": [
        "asOf",
        "items"
      ],
      "type": "object"
    },
    "ChipDistributionSnapshot": {
      "additionalProperties": false,
      "description": "A security's cost-basis (chip) distribution: how its holdings spread over the prices they were bought at.\n\nfin-ui weighs each level against the levels' total, so percents that sum to slightly more or less than 100 from\nrounding read the same. It rejects levels not in strictly ascending price, a price not finite and positive, a\nnegative or non-finite percent, or levels that are all zero, and draws nothing for them. The Host bounds\n`price_digits` to `1..=17`.",
      "properties": {
        "asOf": {
          "description": "ISO date of the distribution.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "currency": {
          "description": "ISO 4217 code of the prices.",
          "pattern": "^[A-Z]{3}$",
          "type": "string"
        },
        "levels": {
          "description": "The levels, lowest price first.",
          "items": {
            "$ref": "#/$defs/ChipLevel"
          },
          "type": "array"
        },
        "price": {
          "description": "The current price, which splits the holdings into those in profit and those at a loss.",
          "type": "number"
        },
        "priceDigits": {
          "description": "Significant digits every price, the average cost included, is shown to (the market's tick precision).",
          "maximum": 17,
          "minimum": 1,
          "type": "integer"
        }
      },
      "required": [
        "asOf",
        "currency",
        "priceDigits",
        "price",
        "levels"
      ],
      "type": "object"
    },
    "ChipLevel": {
      "additionalProperties": false,
      "description": "A cost price and the share of the holdings bought at it.",
      "properties": {
        "percent": {
          "description": "The percent of the holdings at the price (`2.5` is 2.5%).",
          "type": "number"
        },
        "price": {
          "description": "The cost price, in the snapshot's currency.",
          "type": "number"
        }
      },
      "required": [
        "price",
        "percent"
      ],
      "type": "object"
    },
    "Company": {
      "additionalProperties": false,
      "description": "A company in a metric table or comparison.",
      "properties": {
        "code": {
          "description": "Company code, used as a record key.",
          "maxLength": 120,
          "type": "string"
        },
        "currency": {
          "description": "Three-letter currency code when reported.",
          "pattern": "^[A-Z]{3}$",
          "type": "string"
        },
        "name": {
          "description": "Display name.",
          "maxLength": 120,
          "type": "string"
        }
      },
      "required": [
        "code",
        "name"
      ],
      "type": "object"
    },
    "ContractKind": {
      "description": "What a pair trades as.\n\n- `spot`: The asset itself.\n- `perpetual`: A futures contract that never expires, held to the spot price by funding.\n- `future`: A futures contract that settles on its expiry.",
      "enum": [
        "spot",
        "perpetual",
        "future"
      ],
      "type": "string"
    },
    "CryptoQuoteSnapshot": {
      "additionalProperties": false,
      "description": "A pair's quote over the rolling 24-hour window a 24/7 market uses in place of a previous close.\n\nPrices are in the quote asset. The Host bounds `price_digits` to `1..=17` and `base_decimals` to `0..=100`, and\nallows the derivative fields (`mark` to `open_interest`) only on a perpetual or a future.",
      "properties": {
        "asOf": {
          "description": "UTC timestamp of the quote, `YYYY-MM-DDTHH:MM:SSZ`.",
          "format": "date-time",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}Z$",
          "type": "string"
        },
        "baseDecimals": {
          "description": "Decimal places of the base asset.",
          "maximum": 100,
          "minimum": 0,
          "type": "integer"
        },
        "baseVolume24h": {
          "description": "Traded in the last 24 hours, in the base asset.",
          "type": "number"
        },
        "fundingRatePercent": {
          "description": "Funding rate of the current interval in percent (0.01 is 0.01%), when given.",
          "type": "number"
        },
        "high24h": {
          "description": "Highest price in the last 24 hours.",
          "type": "number"
        },
        "index": {
          "description": "Index price a derivative tracks, when given.",
          "type": "number"
        },
        "last": {
          "description": "Last traded price.",
          "type": "number"
        },
        "low24h": {
          "description": "Lowest price in the last 24 hours.",
          "type": "number"
        },
        "mark": {
          "description": "Mark price of a derivative, when given.",
          "type": "number"
        },
        "nextFundingTime": {
          "description": "UTC timestamp of the next funding, `YYYY-MM-DDTHH:MM:SSZ`, when given.",
          "format": "date-time",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}Z$",
          "type": "string"
        },
        "open24h": {
          "description": "Price 24 hours before `as_of`, which the 24h change is measured from.",
          "type": "number"
        },
        "openInterest": {
          "description": "Open interest in the quote asset, when given.",
          "type": "number"
        },
        "pair": {
          "$ref": "#/$defs/Pair",
          "description": "The instrument."
        },
        "priceDigits": {
          "description": "Significant digits of every price (the venue's tick precision).",
          "maximum": 17,
          "minimum": 1,
          "type": "integer"
        },
        "quoteVolume24h": {
          "description": "Traded in the last 24 hours, in the quote asset.",
          "type": "number"
        }
      },
      "required": [
        "asOf",
        "pair",
        "priceDigits",
        "baseDecimals",
        "last",
        "open24h",
        "high24h",
        "low24h",
        "baseVolume24h",
        "quoteVolume24h"
      ],
      "type": "object",
      "x-fin-ui-rules": [
        {
          "fields": [
            "mark",
            "index",
            "fundingRatePercent",
            "nextFundingTime",
            "openInterest"
          ],
          "is": [
            "perpetual",
            "future"
          ],
          "rule": "onlyWhen",
          "when": "pair/contract"
        }
      ]
    },
    "EventLink": {
      "additionalProperties": false,
      "description": "Tool-supplied link text and address. The Host controls whether it can open.",
      "properties": {
        "label": {
          "description": "Display text.",
          "maxLength": 120,
          "type": "string"
        },
        "url": {
          "description": "Link address.",
          "maxLength": 2048,
          "type": "string"
        }
      },
      "required": [
        "label",
        "url"
      ],
      "type": "object"
    },
    "EventTimelineProps": {
      "$ref": "#/$defs/FinanceProps",
      "description": "Display options for an event timeline."
    },
    "EventTimelineSnapshot": {
      "additionalProperties": false,
      "description": "Dated corporate events. The Host requires dates in nonincreasing order.",
      "properties": {
        "asOf": {
          "description": "ISO date of the snapshot.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "events": {
          "description": "Events from newest to oldest.",
          "items": {
            "$ref": "#/$defs/FinanceEvent"
          },
          "maxItems": 50,
          "type": "array"
        },
        "source": {
          "description": "The data source's display name, as the data tool gave it (\"HKEX filings\"), when it names one.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        },
        "subject": {
          "$ref": "#/$defs/Subject",
          "description": "The security the snapshot is about, as the data tool returned it."
        }
      },
      "required": [
        "asOf",
        "subject",
        "events"
      ],
      "type": "object",
      "x-fin-ui-rules": [
        {
          "items": "events",
          "key": "date",
          "order": "descending",
          "rule": "ordered"
        }
      ]
    },
    "EventType": {
      "description": "A category of corporate action or announcement.\n\n- `dividend`: Dividend.\n- `buyback`: Share buyback.\n- `split`: Share split.\n- `consolidation`: Share consolidation.\n- `bonus`: Bonus issue.\n- `rights`: Rights issue.\n- `placing`: Placing.\n- `earnings`: Results announcement.\n- `insider`: Disclosure of interests by a director, chief executive or substantial shareholder.\n- `ipo`: Initial public offering milestone.\n- `lockup`: Lock-up expiry.\n- `announcement`: Company announcement.\n- `other`: Other event.",
      "enum": [
        "dividend",
        "buyback",
        "split",
        "consolidation",
        "bonus",
        "rights",
        "placing",
        "earnings",
        "insider",
        "ipo",
        "lockup",
        "announcement",
        "other"
      ],
      "type": "string"
    },
    "FigureChange": {
      "additionalProperties": false,
      "description": "A figure's change, as the data tool computed it.",
      "properties": {
        "kind": {
          "$ref": "#/$defs/ChangeKind",
          "description": "How the change is measured."
        },
        "value": {
          "description": "The change.",
          "type": "number"
        }
      },
      "required": [
        "value",
        "kind"
      ],
      "type": "object"
    },
    "FigureChipProps": {
      "$ref": "#/$defs/FramelessProps",
      "description": "Display options for a figure chip."
    },
    "FigureChipSnapshot": {
      "additionalProperties": false,
      "description": "One verified figure, written on a single line: what it is of, its value, its move and its time.\n\nThe Host requires a unit for an amount and a currency for an amount or a per-share figure. Only a percent figure\ncan have a percentage-point change.",
      "properties": {
        "asOf": {
          "description": "ISO date or UTC timestamp of the figure.",
          "format": "date-or-date-time",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}(T\\d{2}:\\d{2}:\\d{2}Z)?$",
          "type": "string"
        },
        "change": {
          "$ref": "#/$defs/FigureChange",
          "description": "How the figure changed, when reported."
        },
        "currency": {
          "description": "Three-letter currency code when supplied.",
          "pattern": "^[A-Z]{3}$",
          "type": "string"
        },
        "kind": {
          "$ref": "#/$defs/MetricKind",
          "description": "The kind of figure."
        },
        "label": {
          "description": "What the figure is of, as the data tool wrote it.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        },
        "source": {
          "description": "The data source's display name, as the data tool gave it (\"HKEX filings\"), when it names one.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        },
        "subject": {
          "$ref": "#/$defs/Subject",
          "description": "The security the figure is about, when it is about one, as the data tool returned it."
        },
        "unit": {
          "$ref": "#/$defs/Unit",
          "description": "Unit of an amount, when supplied."
        },
        "value": {
          "description": "The figure.",
          "type": "number"
        }
      },
      "required": [
        "asOf",
        "label",
        "value",
        "kind"
      ],
      "type": "object",
      "x-fin-ui-rules": [
        {
          "kinds": "kind",
          "rule": "scale"
        },
        {
          "is": "pp",
          "must": "percent",
          "rule": "requires",
          "then": "kind",
          "when": "change/kind"
        }
      ]
    },
    "FinanceComponent": {
      "description": "The finance widget component identifiers.",
      "enum": [
        "metric_compare",
        "statement_chart",
        "price_chart",
        "price_trend",
        "relative_trend",
        "financial_trend",
        "shareholding",
        "peer_comparison",
        "metric_table",
        "event_timeline",
        "change_list",
        "kpi_strip",
        "valuation_sensitivity",
        "figure_chip",
        "security_summary",
        "statement_sankey",
        "sector_map"
      ],
      "type": "string"
    },
    "FinanceEvent": {
      "additionalProperties": false,
      "description": "A single dated corporate event.",
      "properties": {
        "date": {
          "description": "ISO date of the event.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "link": {
          "$ref": "#/$defs/EventLink",
          "description": "A related link, when provided."
        },
        "terms": {
          "description": "Event terms, when provided.",
          "maxLength": 240,
          "type": "string"
        },
        "title": {
          "description": "Event title from the data tool.",
          "maxLength": 120,
          "type": "string"
        },
        "type": {
          "$ref": "#/$defs/EventType",
          "description": "Event category."
        }
      },
      "required": [
        "date",
        "type",
        "title"
      ],
      "type": "object"
    },
    "FinanceProps": {
      "additionalProperties": false,
      "description": "Display options shared by finance cards.",
      "properties": {
        "layout": {
          "$ref": "#/$defs/WidgetLayout",
          "description": "Requested layout."
        },
        "size": {
          "$ref": "#/$defs/WidgetSize",
          "description": "Requested size."
        },
        "title": {
          "description": "Card title.",
          "minLength": 1,
          "type": "string"
        }
      },
      "required": [],
      "type": "object"
    },
    "FinancialPeriod": {
      "additionalProperties": false,
      "description": "Financial figures for a reporting period, in ones of the currency.",
      "properties": {
        "parentNetIncome": {
          "anyOf": [
            {
              "type": "number"
            },
            {
              "type": "null"
            }
          ],
          "description": "Net income attributable to the parent, or null."
        },
        "periodEnd": {
          "description": "ISO period-end date.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "revenue": {
          "anyOf": [
            {
              "type": "number"
            },
            {
              "type": "null"
            }
          ],
          "description": "Revenue, or null."
        }
      },
      "required": [
        "periodEnd",
        "revenue",
        "parentNetIncome"
      ],
      "type": "object"
    },
    "FinancialTrendProps": {
      "$ref": "#/$defs/FinanceProps",
      "description": "Display options for a financial trend."
    },
    "FinancialTrendSnapshot": {
      "additionalProperties": false,
      "description": "A set of dated financial figures. The Host requires nondecreasing period-end dates.",
      "properties": {
        "asOf": {
          "description": "ISO date of the snapshot.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "currency": {
          "description": "Three-letter currency code.",
          "pattern": "^[A-Z]{3}$",
          "type": "string"
        },
        "periods": {
          "description": "Financial reporting periods.",
          "items": {
            "$ref": "#/$defs/FinancialPeriod"
          },
          "maxItems": 250,
          "minItems": 1,
          "type": "array"
        },
        "source": {
          "description": "The data source's display name, as the data tool gave it (\"HKEX filings\"), when it names one.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        },
        "subject": {
          "$ref": "#/$defs/Subject",
          "description": "The security the snapshot is about, as the data tool returned it."
        }
      },
      "required": [
        "asOf",
        "subject",
        "currency",
        "periods"
      ],
      "type": "object",
      "x-fin-ui-rules": [
        {
          "items": "periods",
          "key": "periodEnd",
          "order": "ascending",
          "rule": "ordered"
        }
      ]
    },
    "FlowTone": {
      "description": "How a node stands out.\n\n- `neutral`: Gray: costs, the ordinary stages.\n- `accent`: The app's accent: what the reader should follow, such as profit.",
      "enum": [
        "neutral",
        "accent"
      ],
      "type": "string"
    },
    "FramelessProps": {
      "additionalProperties": false,
      "description": "Display options for a frameless view: none, since it has no title or frame of its own.",
      "properties": {},
      "required": [],
      "type": "object"
    },
    "FundingMatrixRow": {
      "additionalProperties": false,
      "description": "One asset's current funding on each venue.",
      "properties": {
        "asset": {
          "description": "The asset, such as `BTC`.",
          "type": "string"
        },
        "rates": {
          "description": "One entry per venue, in the order of the snapshot's `venues`; null where the venue lists no perpetual of the\nasset.",
          "items": {
            "anyOf": [
              {
                "$ref": "#/$defs/VenueRate"
              },
              {
                "type": "null"
              }
            ]
          },
          "type": "array"
        }
      },
      "required": [
        "asset",
        "rates"
      ],
      "type": "object"
    },
    "FundingMatrixSnapshot": {
      "additionalProperties": false,
      "description": "Current funding of several assets across venues, for comparing the carry of one asset between venues.\n\nRates are per each venue's own settlement interval, as the venue quotes them. The Host requires every row to\nhave one entry per venue.",
      "properties": {
        "asOf": {
          "description": "UTC timestamp of the snapshot, `YYYY-MM-DDTHH:MM:SSZ`.",
          "format": "date-time",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}Z$",
          "type": "string"
        },
        "rows": {
          "description": "The assets, top to bottom.",
          "items": {
            "$ref": "#/$defs/FundingMatrixRow"
          },
          "type": "array"
        },
        "venues": {
          "description": "The venues, left to right.",
          "items": {
            "type": "string"
          },
          "type": "array"
        }
      },
      "required": [
        "asOf",
        "venues",
        "rows"
      ],
      "type": "object",
      "x-fin-ui-rules": [
        {
          "each": "venue",
          "items": "rows/*/rates",
          "rule": "aligned",
          "with": "venues"
        }
      ]
    },
    "FundingPoint": {
      "additionalProperties": false,
      "description": "A settled funding.",
      "properties": {
        "ratePercent": {
          "description": "The settled rate in percent (0.01 is 0.01%).",
          "type": "number"
        },
        "time": {
          "description": "UTC timestamp of the settlement, `YYYY-MM-DDTHH:MM:SSZ`.",
          "format": "date-time",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}Z$",
          "type": "string"
        }
      },
      "required": [
        "time",
        "ratePercent"
      ],
      "type": "object"
    },
    "FundingSnapshot": {
      "additionalProperties": false,
      "description": "A perpetual's funding: the settled history, the rate of the interval now accruing, and when it settles.\n\nRates are in percent per interval, as [`super::CryptoQuoteSnapshot`]'s `funding_rate_percent`. The Host bounds\n`interval_hours` to `1..=8` and requires `history` in strictly ascending time.",
      "properties": {
        "asOf": {
          "description": "UTC timestamp of the snapshot, `YYYY-MM-DDTHH:MM:SSZ`.",
          "format": "date-time",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}Z$",
          "type": "string"
        },
        "currentRatePercent": {
          "description": "The rate of the interval now accruing, which settles at `next_funding_time`.",
          "type": "number"
        },
        "history": {
          "description": "Settled rates, oldest first.",
          "items": {
            "$ref": "#/$defs/FundingPoint"
          },
          "type": "array"
        },
        "intervalHours": {
          "description": "Hours between settlements on this venue.",
          "maximum": 8,
          "minimum": 1,
          "type": "integer"
        },
        "nextFundingTime": {
          "description": "UTC timestamp of the next settlement, `YYYY-MM-DDTHH:MM:SSZ`.",
          "format": "date-time",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}Z$",
          "type": "string"
        },
        "predictedRatePercent": {
          "description": "The venue's estimate of the interval after it, when given.",
          "type": "number"
        }
      },
      "required": [
        "asOf",
        "intervalHours",
        "currentRatePercent",
        "nextFundingTime",
        "history"
      ],
      "type": "object",
      "x-fin-ui-rules": [
        {
          "items": "history",
          "key": "time",
          "order": "strictlyAscending",
          "rule": "ordered"
        }
      ]
    },
    "KLineMarker": {
      "additionalProperties": false,
      "description": "A dated note on a K-line chart: a corporate action (ex-dividend, split, lock-up expiry), a signal or a risk note.\n\nIt sits on the bar its date falls on and draws nothing when no bar matches. With `signal` it is a signal: an\narrow under a long bar's low or over a short bar's high. With `risk` it is a risk note (a trading halt, a\nwarning flag, a delisting notice): a neutral square under the bar's low. Otherwise it is an event: a dot over\nthe bar.\n\nA token unlock maps to a lock-up expiry: the next one is the first entry of a `TokenSupplySnapshot`'s `unlocks`\ndated after its `asOf`, as `{ date: unlock.date, event: \"lockup\", label }`; Rust callers get it from\n`fin_ui::cards::data::unlock_marker`.",
      "properties": {
        "date": {
          "description": "The bar's date: `YYYY-MM-DD`, or for a continuous session a UTC timestamp (`2026-12-04T08:00:00Z`) or a date,\nwhich is the first bar of that UTC day.",
          "format": "date-or-date-time",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}(T\\d{2}:\\d{2}:\\d{2}Z)?$",
          "type": "string"
        },
        "event": {
          "$ref": "#/$defs/EventType",
          "description": "The corporate action, for an event; `other` when missing."
        },
        "label": {
          "description": "Short text beside the marker, in the app's language (`Div 0.85`, `Split 4:1`).",
          "type": "string"
        },
        "risk": {
          "description": "`true` makes the marker a risk note, drawn in the chart's `riskClass`; a `signal` wins over it.",
          "type": "boolean"
        },
        "signal": {
          "$ref": "#/$defs/SignalSide",
          "description": "The side a signal points to; makes the marker a signal."
        }
      },
      "required": [
        "date"
      ],
      "type": "object"
    },
    "Kpi": {
      "additionalProperties": false,
      "description": "One headline figure.",
      "properties": {
        "change": {
          "$ref": "#/$defs/KpiChange",
          "description": "How the figure changed, when reported."
        },
        "id": {
          "description": "Identifier unique in the snapshot.",
          "maxLength": 64,
          "minLength": 1,
          "type": "string"
        },
        "kind": {
          "$ref": "#/$defs/MetricKind",
          "description": "The kind of figure."
        },
        "label": {
          "description": "The label as the data tool wrote it.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        },
        "value": {
          "anyOf": [
            {
              "type": "number"
            },
            {
              "type": "null"
            }
          ],
          "description": "The figure, or null."
        }
      },
      "required": [
        "id",
        "label",
        "kind",
        "value"
      ],
      "type": "object",
      "x-fin-ui-rules": [
        {
          "is": "pp",
          "must": "percent",
          "rule": "requires",
          "then": "kind",
          "when": "change/unit"
        }
      ]
    },
    "KpiChange": {
      "additionalProperties": false,
      "description": "A KPI's change, as the data tool computed it.",
      "properties": {
        "unit": {
          "$ref": "#/$defs/ChangeKind",
          "description": "How the change is measured."
        },
        "value": {
          "anyOf": [
            {
              "type": "number"
            },
            {
              "type": "null"
            }
          ],
          "description": "The change, or null."
        },
        "vs": {
          "description": "What the change compares with, such as \"Q3 2026\" or \"consensus\".",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        }
      },
      "required": [
        "value",
        "unit"
      ],
      "type": "object"
    },
    "KpiSnapshot": {
      "additionalProperties": false,
      "description": "Headline figures of one subject.\n\nThe Host requires unique IDs, a unit for amounts, and a currency for amounts\nand per-share figures. Only percent KPIs can have a percentage-point change.",
      "properties": {
        "asOf": {
          "description": "ISO date of the snapshot.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "currency": {
          "description": "Three-letter currency code when supplied.",
          "pattern": "^[A-Z]{3}$",
          "type": "string"
        },
        "items": {
          "description": "Headline figures, in the tool's order.",
          "items": {
            "$ref": "#/$defs/Kpi"
          },
          "maxItems": 6,
          "minItems": 2,
          "type": "array"
        },
        "missingReasons": {
          "$ref": "#/$defs/MissingReasons",
          "description": "Why some null figures are missing, when the tool says."
        },
        "source": {
          "description": "The data source's display name, as the data tool gave it (\"HKEX filings\"), when it names one.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        },
        "subject": {
          "$ref": "#/$defs/Subject",
          "description": "The security the snapshot is about, as the data tool returned it."
        },
        "unit": {
          "$ref": "#/$defs/Unit",
          "description": "Unit of amount figures, when supplied."
        }
      },
      "required": [
        "asOf",
        "subject",
        "items"
      ],
      "type": "object",
      "x-fin-ui-rules": [
        {
          "items": "items",
          "key": [
            "id"
          ],
          "rule": "unique"
        },
        {
          "kinds": "items/*/kind",
          "rule": "scale"
        },
        {
          "record": "missingReasons",
          "rule": "nullPointers"
        }
      ]
    },
    "KpiStripProps": {
      "$ref": "#/$defs/FinanceProps",
      "description": "Display options for a KPI strip."
    },
    "LiquidationLevel": {
      "additionalProperties": false,
      "description": "A price range where positions are estimated to be liquidated.",
      "properties": {
        "high": {
          "description": "Upper price bound, above `low`.",
          "type": "number"
        },
        "low": {
          "description": "Lower price bound, in the quote asset.",
          "type": "number"
        },
        "size": {
          "description": "Estimated size liquidated inside the range, in `sizeAsset`.",
          "type": "number"
        }
      },
      "required": [
        "low",
        "high",
        "size"
      ],
      "type": "object"
    },
    "LiquidationLevels": {
      "additionalProperties": false,
      "description": "Estimated liquidation levels of one instrument, drawn as price bands over a chart.\n\nSizes are estimates, written shortened in the locale's scales (`12.5M USDT`). A level with bounds not finite and\nascending, or a size not finite and non-negative, makes the components draw no band.",
      "properties": {
        "asOf": {
          "description": "UTC timestamp of the estimate, `YYYY-MM-DDTHH:MM:SSZ`.",
          "format": "date-time",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}Z$",
          "type": "string"
        },
        "levels": {
          "description": "The ranges, in tool order.",
          "items": {
            "$ref": "#/$defs/LiquidationLevel"
          },
          "type": "array"
        },
        "sizeAsset": {
          "description": "Code of the asset the sizes count, such as `USDT` for notional or `BTC` for contracts in the base asset.",
          "type": "string"
        }
      },
      "required": [
        "asOf",
        "sizeAsset",
        "levels"
      ],
      "type": "object"
    },
    "Locale": {
      "description": "The language of a card's figures and words. `en`, `zh-Hans` and `zh-Hant` match `RoleLocale` in byok-sdk.\n\n- `en`: English: K / M / B scales.\n- `zh-Hans`: Simplified Chinese: 万 / 亿 scales, and a rise is red by default.\n- `zh-Hant`: Traditional Chinese: 萬 / 億 / 萬億 scales.\n- `zh-HK`: Traditional Chinese in Hong Kong market terms (開市, 股東應佔溢利): the zh-Hant scales.",
      "enum": [
        "en",
        "zh-Hans",
        "zh-Hant",
        "zh-HK"
      ],
      "type": "string"
    },
    "MarginSummarySnapshot": {
      "additionalProperties": false,
      "description": "A derivatives account's margin state, in its settlement asset.",
      "properties": {
        "asOf": {
          "description": "ISO date of the snapshot.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "availableBalance": {
          "description": "Balance available to open positions or withdraw.",
          "type": "number"
        },
        "equity": {
          "description": "Account equity, unrealized PNL included.",
          "type": "number"
        },
        "maintenanceMargin": {
          "description": "Maintenance margin required by open positions.",
          "type": "number"
        },
        "marginUsagePercent": {
          "description": "Margin usage in percent (`42.5` is 42.5%), as the venue defines it.",
          "type": "number"
        },
        "settleAsset": {
          "description": "Symbol of the asset amounts settle in, such as `USDC`.",
          "type": "string"
        },
        "settleDecimals": {
          "description": "Decimal places settlement amounts are shown to, 0 to 100.",
          "maximum": 100,
          "minimum": 0,
          "type": "integer"
        },
        "unrealizedPnl": {
          "description": "Unrealized profit or loss across positions, signed.",
          "type": "number"
        }
      },
      "required": [
        "asOf",
        "settleAsset",
        "settleDecimals",
        "equity",
        "unrealizedPnl",
        "maintenanceMargin",
        "availableBalance",
        "marginUsagePercent"
      ],
      "type": "object"
    },
    "Metric": {
      "additionalProperties": false,
      "description": "A declared metric, with an ID used in snapshot records.",
      "properties": {
        "id": {
          "description": "The metric identifier.",
          "maxLength": 64,
          "minLength": 1,
          "type": "string"
        },
        "kind": {
          "$ref": "#/$defs/MetricKind",
          "description": "The measure of the figures."
        },
        "label": {
          "description": "The data tool's display label.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        }
      },
      "required": [
        "id",
        "label",
        "kind"
      ],
      "type": "object"
    },
    "MetricCompareProps": {
      "additionalProperties": false,
      "description": "Display options for a metric comparison. The Host requires unique metric IDs.",
      "properties": {
        "layout": {
          "$ref": "#/$defs/WidgetLayout",
          "description": "Requested layout."
        },
        "metrics": {
          "description": "Selected metric IDs, in display order.",
          "items": {
            "maxLength": 64,
            "minLength": 1,
            "type": "string"
          },
          "maxItems": 3,
          "minItems": 2,
          "type": "array"
        },
        "size": {
          "$ref": "#/$defs/WidgetSize",
          "description": "Requested size."
        },
        "title": {
          "description": "Card title.",
          "minLength": 1,
          "type": "string"
        }
      },
      "required": [
        "metrics"
      ],
      "type": "object",
      "x-fin-ui-rules": [
        {
          "items": "metrics",
          "key": [],
          "rule": "unique"
        }
      ]
    },
    "MetricCompareSnapshot": {
      "additionalProperties": false,
      "description": "A comparison of two reporting periods.\n\nThe Host requires unique metric IDs and exactly those keys in `values`.\nIf there is no previous period, every previous value must be null.\nOtherwise, the current and previous date/type pairs must differ.",
      "properties": {
        "asOf": {
          "description": "ISO date of the snapshot.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "currency": {
          "description": "Three-letter currency code.",
          "pattern": "^[A-Z]{3}$",
          "type": "string"
        },
        "current": {
          "$ref": "#/$defs/Period",
          "description": "Current reporting period."
        },
        "metrics": {
          "description": "Metrics declared by the data tool.",
          "items": {
            "$ref": "#/$defs/Metric"
          },
          "type": "array"
        },
        "missingReasons": {
          "$ref": "#/$defs/MissingReasons",
          "description": "Why some null figures are missing, when the tool says."
        },
        "previous": {
          "anyOf": [
            {
              "$ref": "#/$defs/Period"
            },
            {
              "type": "null"
            }
          ],
          "description": "Previous reporting period, or null."
        },
        "reportKind": {
          "$ref": "#/$defs/ReportKind",
          "description": "Report supplying the metrics."
        },
        "source": {
          "description": "The data source's display name, as the data tool gave it (\"HKEX filings\"), when it names one.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        },
        "subject": {
          "$ref": "#/$defs/Subject",
          "description": "The security the snapshot is about, as the data tool returned it."
        },
        "unit": {
          "$ref": "#/$defs/Unit",
          "description": "Unit of amount metrics."
        },
        "values": {
          "additionalProperties": {
            "$ref": "#/$defs/MetricCompareValues"
          },
          "description": "Comparison values keyed by metric ID.",
          "propertyNames": {
            "maxLength": 64,
            "minLength": 1
          },
          "type": "object"
        }
      },
      "required": [
        "asOf",
        "subject",
        "currency",
        "unit",
        "reportKind",
        "current",
        "previous",
        "metrics",
        "values"
      ],
      "type": "object",
      "x-fin-ui-rules": [
        {
          "items": "metrics",
          "key": [
            "id"
          ],
          "rule": "unique"
        },
        {
          "ids": "metrics/*/id",
          "record": "values",
          "rule": "exactKeys"
        },
        {
          "rule": "nullWithout",
          "then": "values/*/previous",
          "when": "previous"
        },
        {
          "key": [
            "periodEnd",
            "periodType"
          ],
          "members": [
            "current",
            "previous"
          ],
          "rule": "distinct"
        },
        {
          "record": "missingReasons",
          "rule": "nullPointers"
        }
      ]
    },
    "MetricCompareValues": {
      "additionalProperties": false,
      "description": "The pair of figures compared for a metric.",
      "properties": {
        "current": {
          "anyOf": [
            {
              "type": "number"
            },
            {
              "type": "null"
            }
          ],
          "description": "Current figure, or null."
        },
        "previous": {
          "anyOf": [
            {
              "type": "number"
            },
            {
              "type": "null"
            }
          ],
          "description": "Previous figure, or null."
        }
      },
      "required": [
        "current",
        "previous"
      ],
      "type": "object"
    },
    "MetricKind": {
      "description": "What a figure measures, which decides how it is written.\n\n- `amount`: Money, in the snapshot's unit.\n- `per_share`: Per share: a price, EPS.\n- `percent`: A percentage: 1.23 is 1.23%.\n- `ratio`: A ratio or multiple: P/E.\n- `count`: A count: shares, holders.\n- `days`: Days: DSO.",
      "enum": [
        "amount",
        "per_share",
        "percent",
        "ratio",
        "count",
        "days"
      ],
      "type": "string"
    },
    "MetricTableCell": {
      "additionalProperties": false,
      "description": "A reported figure and its own date.",
      "properties": {
        "asOf": {
          "description": "ISO date of this figure.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "value": {
          "description": "The reported figure.",
          "type": "number"
        }
      },
      "required": [
        "value",
        "asOf"
      ],
      "type": "object"
    },
    "MetricTableProps": {
      "$ref": "#/$defs/FinanceProps",
      "description": "Display options for a metric table."
    },
    "MetricTableSnapshot": {
      "additionalProperties": false,
      "description": "A table of figures by metric and company.\n\nThe Host requires unique metric IDs and company codes, exactly those IDs\nin the cells record, and exactly those codes in each row. Amount metrics\nrequire a unit. Amount and per-share metrics require a currency for each\ncompany, which may differ between companies.",
      "properties": {
        "asOf": {
          "description": "ISO date of the snapshot.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "cells": {
          "additionalProperties": {
            "additionalProperties": {
              "anyOf": [
                {
                  "$ref": "#/$defs/MetricTableCell"
                },
                {
                  "type": "null"
                }
              ]
            },
            "type": "object"
          },
          "description": "Dated figures or explicit nulls keyed by metric ID and company code.",
          "propertyNames": {
            "maxLength": 64,
            "minLength": 1
          },
          "type": "object"
        },
        "companies": {
          "description": "Companies, in column order.",
          "items": {
            "$ref": "#/$defs/Company"
          },
          "maxItems": 7,
          "minItems": 1,
          "type": "array"
        },
        "metrics": {
          "description": "Metrics, in row order.",
          "items": {
            "$ref": "#/$defs/Metric"
          },
          "maxItems": 50,
          "minItems": 1,
          "type": "array"
        },
        "missingReasons": {
          "$ref": "#/$defs/MissingReasons",
          "description": "Why some null cells are missing, when the tool says."
        },
        "source": {
          "description": "The data source's display name, as the data tool gave it (\"HKEX filings\"), when it names one.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        },
        "unit": {
          "$ref": "#/$defs/Unit",
          "description": "Unit of amount metrics, when supplied."
        }
      },
      "required": [
        "asOf",
        "metrics",
        "companies",
        "cells"
      ],
      "type": "object",
      "x-fin-ui-rules": [
        {
          "items": "metrics",
          "key": [
            "id"
          ],
          "rule": "unique"
        },
        {
          "items": "companies",
          "key": [
            "code"
          ],
          "rule": "unique"
        },
        {
          "ids": "metrics/*/id",
          "record": "cells",
          "rule": "exactKeys"
        },
        {
          "ids": "companies/*/code",
          "record": "cells/*",
          "rule": "exactKeys"
        },
        {
          "rule": "companyScale",
          "singleCurrency": false
        },
        {
          "record": "missingReasons",
          "rule": "nullPointers"
        }
      ]
    },
    "MissingReason": {
      "description": "Why a figure is missing. The figure itself stays null and shows blank.\n\n- `not_disclosed`: The company has not disclosed it.\n- `pending`: It is due in an announcement not yet made.\n- `under_review`: It is withheld while under review.",
      "enum": [
        "not_disclosed",
        "pending",
        "under_review"
      ],
      "type": "string"
    },
    "MissingReasons": {
      "additionalProperties": {
        "$ref": "#/$defs/MissingReason"
      },
      "description": "Why some null figures of a snapshot are missing, keyed by the RFC 6901 pointer from the snapshot to the null\nfigure (`/cells/revenue/0700.HK`, `/items/2/value`, `/values/1/3`). One map serves every snapshot shape, keyed or\npositional. The Host requires each key to resolve to a null figure.",
      "type": "object"
    },
    "OpenPosition": {
      "additionalProperties": false,
      "description": "An open derivatives position, as the venue reports it. Amounts (value, PNL, margin, funding) are in the\nsnapshot's settlement asset.",
      "properties": {
        "baseAsset": {
          "description": "Symbol of the asset the size counts, such as `BTC`.",
          "type": "string"
        },
        "entryPrice": {
          "description": "Average entry price.",
          "type": "number"
        },
        "funding": {
          "description": "Funding accrued since the position opened, signed: positive received, negative paid. When reported.",
          "type": "number"
        },
        "liquidationPrice": {
          "description": "Liquidation price, when the venue reports one.",
          "type": "number"
        },
        "margin": {
          "description": "Margin held for the position, when reported.",
          "type": "number"
        },
        "markPrice": {
          "description": "Mark price.",
          "type": "number"
        },
        "market": {
          "description": "Market label, such as `BTC-PERP`.",
          "type": "string"
        },
        "positionValue": {
          "description": "Notional value at the mark price.",
          "type": "number"
        },
        "priceSigDigits": {
          "description": "Significant digits the prices are shown to, 1 to 17.",
          "maximum": 17,
          "minimum": 1,
          "type": "integer"
        },
        "roePercent": {
          "description": "Return on the position's margin in percent (`5.2` is 5.2%), as the venue computes it, when reported.",
          "type": "number"
        },
        "side": {
          "$ref": "#/$defs/PositionSide",
          "description": "Long or short. The only carrier of direction: `size` is a magnitude."
        },
        "size": {
          "description": "Size in the base asset, a magnitude (>= 0).",
          "minimum": 0,
          "type": "number"
        },
        "sizeDecimals": {
          "description": "Decimal places the size is shown to, 0 to 100.",
          "maximum": 100,
          "minimum": 0,
          "type": "integer"
        },
        "unrealizedPnl": {
          "description": "Unrealized profit or loss, signed.",
          "type": "number"
        }
      },
      "required": [
        "market",
        "side",
        "baseAsset",
        "size",
        "sizeDecimals",
        "priceSigDigits",
        "positionValue",
        "entryPrice",
        "markPrice",
        "unrealizedPnl"
      ],
      "type": "object"
    },
    "OrderBookSnapshot": {
      "additionalProperties": false,
      "description": "An order book at one moment: the snapshot a depth chart and an order book list both read.\n\nPrices are in the quote asset and sizes in the base asset. The Host bounds `price_digits` to `1..=17` and\n`base_decimals` and `quote_decimals` to `0..=100`. The components reject a book whose levels are not finite and\npositive, are out of order, or cross, and draw nothing for it.",
      "properties": {
        "asOf": {
          "description": "UTC timestamp of the book, `YYYY-MM-DDTHH:MM:SSZ`.",
          "format": "date-time",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}Z$",
          "type": "string"
        },
        "asks": {
          "description": "Sell orders, best (lowest price) first, each price above the one before.",
          "items": {
            "$ref": "#/$defs/BookLevel"
          },
          "type": "array"
        },
        "baseDecimals": {
          "description": "Decimal places of the base asset.",
          "maximum": 100,
          "minimum": 0,
          "type": "integer"
        },
        "bids": {
          "description": "Buy orders, best (highest price) first, each price below the one before.",
          "items": {
            "$ref": "#/$defs/BookLevel"
          },
          "type": "array"
        },
        "pair": {
          "$ref": "#/$defs/Pair",
          "description": "The instrument."
        },
        "priceDigits": {
          "description": "Significant digits of every price (the venue's tick precision).",
          "maximum": 17,
          "minimum": 1,
          "type": "integer"
        },
        "quoteDecimals": {
          "description": "Decimal places of the quote asset.",
          "maximum": 100,
          "minimum": 0,
          "type": "integer"
        }
      },
      "required": [
        "asOf",
        "pair",
        "priceDigits",
        "baseDecimals",
        "quoteDecimals",
        "bids",
        "asks"
      ],
      "type": "object"
    },
    "Pair": {
      "additionalProperties": false,
      "description": "A trading pair on a venue: BTC/USDT perpetual on one exchange is another instrument than BTC/USD spot on another.",
      "properties": {
        "base": {
          "description": "Base asset code, such as `BTC`.",
          "type": "string"
        },
        "contract": {
          "$ref": "#/$defs/ContractKind",
          "description": "What the pair trades as."
        },
        "expiry": {
          "description": "ISO date a future settles, when the tool states it. The Host allows it only on a `future`.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "quote": {
          "description": "Quote asset code: any asset (`USDT`, `BTC`), not only an ISO 4217 currency.",
          "type": "string"
        },
        "venue": {
          "description": "Exchange or venue name.",
          "type": "string"
        }
      },
      "required": [
        "base",
        "quote",
        "venue",
        "contract"
      ],
      "type": "object",
      "x-fin-ui-rules": [
        {
          "fields": [
            "expiry"
          ],
          "is": [
            "future"
          ],
          "rule": "onlyWhen",
          "when": "contract"
        }
      ]
    },
    "PeerComparisonProps": {
      "$ref": "#/$defs/FinanceProps",
      "description": "Display options for a peer comparison."
    },
    "PeerComparisonSnapshot": {
      "additionalProperties": false,
      "description": "A peer comparison across one or more metrics.\n\nThe Host requires unique metric IDs and company codes, exactly those IDs\nin the values record, and exactly those codes in each row. The subject must\nbe a declared company. Amount metrics require a unit. Amount and per-share\nmetrics require every company to have the same currency.",
      "properties": {
        "asOf": {
          "description": "ISO date of the snapshot.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "companies": {
          "description": "Companies, in display order.",
          "items": {
            "$ref": "#/$defs/Company"
          },
          "maxItems": 5,
          "minItems": 1,
          "type": "array"
        },
        "metrics": {
          "description": "Metrics, in display order.",
          "items": {
            "$ref": "#/$defs/Metric"
          },
          "maxItems": 3,
          "minItems": 1,
          "type": "array"
        },
        "source": {
          "description": "The data source's display name, as the data tool gave it (\"HKEX filings\"), when it names one.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        },
        "subject": {
          "description": "Code of the company being compared with its peers.",
          "maxLength": 120,
          "type": "string"
        },
        "unit": {
          "$ref": "#/$defs/Unit",
          "description": "Unit of amount metrics, when supplied."
        },
        "values": {
          "additionalProperties": {
            "additionalProperties": {
              "anyOf": [
                {
                  "type": "number"
                },
                {
                  "type": "null"
                }
              ]
            },
            "type": "object"
          },
          "description": "Figures or explicit nulls keyed by metric ID and company code.",
          "propertyNames": {
            "maxLength": 64,
            "minLength": 1
          },
          "type": "object"
        }
      },
      "required": [
        "asOf",
        "subject",
        "metrics",
        "companies",
        "values"
      ],
      "type": "object",
      "x-fin-ui-rules": [
        {
          "items": "metrics",
          "key": [
            "id"
          ],
          "rule": "unique"
        },
        {
          "items": "companies",
          "key": [
            "code"
          ],
          "rule": "unique"
        },
        {
          "ids": "metrics/*/id",
          "record": "values",
          "rule": "exactKeys"
        },
        {
          "ids": "companies/*/code",
          "record": "values/*",
          "rule": "exactKeys"
        },
        {
          "rule": "companyScale",
          "singleCurrency": true
        },
        {
          "of": "companies/*/code",
          "rule": "memberOf",
          "value": "subject"
        }
      ]
    },
    "PerformanceMetric": {
      "description": "The curve a performance chart draws.\n\n- `account_value`: Account value.\n- `pnl`: Cumulative profit or loss.",
      "enum": [
        "account_value",
        "pnl"
      ],
      "type": "string"
    },
    "PerformancePeriod": {
      "description": "The trailing window a performance chart shows.\n\n- `7d`: The last 7 days.\n- `30d`: The last 30 days.\n- `90d`: The last 90 days.\n- `all`: Every point.",
      "enum": [
        "7d",
        "30d",
        "90d",
        "all"
      ],
      "type": "string"
    },
    "PerformancePoint": {
      "additionalProperties": false,
      "description": "One day's close of a derivatives account.",
      "properties": {
        "accountValue": {
          "description": "Account value, positive.",
          "exclusiveMinimum": 0,
          "type": "number"
        },
        "date": {
          "description": "ISO date (`YYYY-MM-DD`): one point per day.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "pnl": {
          "description": "Cumulative profit or loss since the series start, signed.",
          "type": "number"
        }
      },
      "required": [
        "date",
        "accountValue",
        "pnl"
      ],
      "type": "object"
    },
    "PerformanceSnapshot": {
      "additionalProperties": false,
      "description": "A derivatives account's daily value and PNL. The Host requires strictly ascending dates.",
      "properties": {
        "asOf": {
          "description": "ISO date of the snapshot.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "points": {
          "description": "Daily points, oldest first.",
          "items": {
            "$ref": "#/$defs/PerformancePoint"
          },
          "type": "array"
        },
        "settleAsset": {
          "description": "Symbol of the asset amounts settle in, such as `USDC`.",
          "type": "string"
        },
        "settleDecimals": {
          "description": "Decimal places settlement amounts are shown to, 0 to 100.",
          "maximum": 100,
          "minimum": 0,
          "type": "integer"
        }
      },
      "required": [
        "asOf",
        "settleAsset",
        "settleDecimals",
        "points"
      ],
      "type": "object",
      "x-fin-ui-rules": [
        {
          "items": "points",
          "key": "date",
          "order": "strictlyAscending",
          "rule": "ordered"
        }
      ]
    },
    "Period": {
      "additionalProperties": false,
      "description": "A fiscal reporting period.",
      "properties": {
        "periodEnd": {
          "description": "ISO period-end date.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "periodType": {
          "$ref": "#/$defs/PeriodType",
          "description": "Fiscal span."
        }
      },
      "required": [
        "periodEnd",
        "periodType"
      ],
      "type": "object"
    },
    "PeriodType": {
      "description": "The fiscal span covered by a reporting period.\n\n- `FY`: Full fiscal year.\n- `H1`: First half of the fiscal year.\n- `Q1`: First fiscal quarter.\n- `Q2`: Second fiscal quarter.\n- `Q3`: Third fiscal quarter.\n- `Q4`: Fourth fiscal quarter.\n- `9M`: First nine months of the fiscal year.\n- `TTM`: Trailing twelve months.",
      "enum": [
        "FY",
        "H1",
        "Q1",
        "Q2",
        "Q3",
        "Q4",
        "9M",
        "TTM"
      ],
      "type": "string"
    },
    "PositionSide": {
      "description": "Which way a position faces.\n\n- `long`: Gains when the price rises.\n- `short`: Gains when the price falls.",
      "enum": [
        "long",
        "short"
      ],
      "type": "string"
    },
    "PositionSnapshot": {
      "additionalProperties": false,
      "description": "Open positions of one account.",
      "properties": {
        "asOf": {
          "description": "ISO date of the snapshot.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "positions": {
          "description": "Positions, in tool order.",
          "items": {
            "$ref": "#/$defs/OpenPosition"
          },
          "type": "array"
        },
        "settleAsset": {
          "description": "Symbol of the asset amounts settle in, such as `USDC`.",
          "type": "string"
        },
        "settleDecimals": {
          "description": "Decimal places settlement amounts are shown to, 0 to 100.",
          "maximum": 100,
          "minimum": 0,
          "type": "integer"
        }
      },
      "required": [
        "asOf",
        "settleAsset",
        "settleDecimals",
        "positions"
      ],
      "type": "object"
    },
    "PriceBar": {
      "additionalProperties": false,
      "description": "One daily bar and its traded volume.",
      "properties": {
        "close": {
          "description": "Closing price.",
          "type": "number"
        },
        "date": {
          "description": "ISO trading date.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "high": {
          "anyOf": [
            {
              "type": "number"
            },
            {
              "type": "null"
            }
          ],
          "description": "High price, or null."
        },
        "low": {
          "anyOf": [
            {
              "type": "number"
            },
            {
              "type": "null"
            }
          ],
          "description": "Low price, or null."
        },
        "open": {
          "anyOf": [
            {
              "type": "number"
            },
            {
              "type": "null"
            }
          ],
          "description": "Opening price, or null."
        },
        "volume": {
          "anyOf": [
            {
              "maximum": 9007199254740991,
              "minimum": 0,
              "type": "integer"
            },
            {
              "type": "null"
            }
          ],
          "description": "Number of shares traded, or null."
        }
      },
      "required": [
        "date",
        "open",
        "high",
        "low",
        "close",
        "volume"
      ],
      "type": "object"
    },
    "PriceChartProps": {
      "$ref": "#/$defs/FinanceProps",
      "description": "Display options for a price chart."
    },
    "PriceChartSnapshot": {
      "additionalProperties": false,
      "description": "A series of closing prices. The Host requires strictly ascending dates.",
      "properties": {
        "adjustmentBasis": {
          "$ref": "#/$defs/AdjustmentBasis",
          "description": "How the prices are adjusted for corporate actions, when the tool states it."
        },
        "asOf": {
          "description": "ISO date of the snapshot.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "currency": {
          "description": "Three-letter currency code.",
          "pattern": "^[A-Z]{3}$",
          "type": "string"
        },
        "points": {
          "description": "Dated closing prices.",
          "items": {
            "items": false,
            "maxItems": 2,
            "minItems": 2,
            "prefixItems": [
              {
                "format": "date",
                "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
                "type": "string"
              },
              {
                "type": "number"
              }
            ],
            "type": "array"
          },
          "maxItems": 250,
          "minItems": 2,
          "type": "array"
        },
        "source": {
          "description": "The data source's display name, as the data tool gave it (\"HKEX filings\"), when it names one.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        },
        "subject": {
          "$ref": "#/$defs/Subject",
          "description": "The security the snapshot is about, as the data tool returned it."
        }
      },
      "required": [
        "asOf",
        "subject",
        "currency",
        "points"
      ],
      "type": "object",
      "x-fin-ui-rules": [
        {
          "items": "points",
          "key": "0",
          "order": "strictlyAscending",
          "rule": "ordered"
        }
      ]
    },
    "PriceIndicator": {
      "description": "The lower indicator pane under the volume.\n\n- `none`: No lower indicator pane.\n- `macd`: MACD with parameters 12, 26, and 9.\n- `rsi`: RSI over 6, 12, and 24 bars.\n- `kdj`: KDJ with parameters 9, 3, and 3.",
      "enum": [
        "none",
        "macd",
        "rsi",
        "kdj"
      ],
      "type": "string"
    },
    "PriceOverlay": {
      "description": "The overlay drawn over the candles.\n\n- `ma`: Moving averages over 5, 10, 20, and 60 bars.\n- `ema`: Exponential moving averages over 6, 12, and 20 bars.\n- `boll`: Bollinger bands with parameters 20 and 2.\n- `none`: No overlay.",
      "enum": [
        "ma",
        "ema",
        "boll",
        "none"
      ],
      "type": "string"
    },
    "PricePoint": {
      "description": "A dated closing price, encoded as the JS tuple `[date, price]`.",
      "items": false,
      "maxItems": 2,
      "minItems": 2,
      "prefixItems": [
        {
          "type": "string"
        },
        {
          "type": "number"
        }
      ],
      "type": "array"
    },
    "PriceTrendProps": {
      "additionalProperties": false,
      "description": "Display options for a price trend.",
      "properties": {
        "indicator": {
          "$ref": "#/$defs/PriceIndicator",
          "description": "Lower indicator. The renderer defaults to no lower indicator."
        },
        "layout": {
          "$ref": "#/$defs/WidgetLayout",
          "description": "Requested layout."
        },
        "overlay": {
          "$ref": "#/$defs/PriceOverlay",
          "description": "Candle overlay. The renderer defaults to moving averages."
        },
        "size": {
          "$ref": "#/$defs/WidgetSize",
          "description": "Requested size."
        },
        "title": {
          "description": "Card title.",
          "minLength": 1,
          "type": "string"
        }
      },
      "required": [],
      "type": "object"
    },
    "PriceTrendSnapshot": {
      "additionalProperties": false,
      "description": "OHLCV data. The Host requires strictly ascending bar dates.",
      "properties": {
        "adjustmentBasis": {
          "$ref": "#/$defs/AdjustmentBasis",
          "description": "How the prices are adjusted for corporate actions, when the tool states it."
        },
        "asOf": {
          "description": "ISO date of the snapshot.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "bars": {
          "description": "Dated bars. Indicators derive from these bars.",
          "items": {
            "$ref": "#/$defs/PriceBar"
          },
          "maxItems": 250,
          "minItems": 1,
          "type": "array"
        },
        "currency": {
          "description": "Three-letter currency code.",
          "pattern": "^[A-Z]{3}$",
          "type": "string"
        },
        "source": {
          "description": "The data source's display name, as the data tool gave it (\"HKEX filings\"), when it names one.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        },
        "subject": {
          "$ref": "#/$defs/Subject",
          "description": "The security the snapshot is about, as the data tool returned it."
        }
      },
      "required": [
        "asOf",
        "subject",
        "currency",
        "bars"
      ],
      "type": "object",
      "x-fin-ui-rules": [
        {
          "items": "bars",
          "key": "date",
          "order": "strictlyAscending",
          "rule": "ordered"
        }
      ]
    },
    "RegimeAsset": {
      "additionalProperties": false,
      "description": "One asset's move and positioning.",
      "properties": {
        "code": {
          "description": "Display code (`BTC`).",
          "type": "string"
        },
        "openInterest": {
          "description": "Open interest, at least 0, in one unit across the assets.",
          "minimum": 0,
          "type": "number"
        },
        "openInterestChangePercent": {
          "description": "Open-interest change in percent.",
          "type": "number"
        },
        "priceChangePercent": {
          "description": "Price change in percent.",
          "type": "number"
        }
      },
      "required": [
        "code",
        "priceChangePercent",
        "openInterestChangePercent",
        "openInterest"
      ],
      "type": "object"
    },
    "RegimeSnapshot": {
      "additionalProperties": false,
      "description": "Assets by price change and open-interest change over one window.",
      "properties": {
        "asOf": {
          "description": "ISO date or UTC timestamp of the snapshot.",
          "format": "date-or-date-time",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}(T\\d{2}:\\d{2}:\\d{2}Z)?$",
          "type": "string"
        },
        "assets": {
          "description": "Assets, in app order.",
          "items": {
            "$ref": "#/$defs/RegimeAsset"
          },
          "type": "array"
        }
      },
      "required": [
        "asOf",
        "assets"
      ],
      "type": "object"
    },
    "RelativeSeries": {
      "additionalProperties": false,
      "description": "One series of levels in a relative comparison.",
      "properties": {
        "name": {
          "description": "Display name.",
          "maxLength": 120,
          "type": "string"
        },
        "role": {
          "$ref": "#/$defs/RelativeSeriesRole",
          "description": "Role in the comparison."
        },
        "values": {
          "description": "A level or null for each date.",
          "items": {
            "anyOf": [
              {
                "type": "number"
              },
              {
                "type": "null"
              }
            ]
          },
          "maxItems": 250,
          "type": "array"
        }
      },
      "required": [
        "name",
        "role",
        "values"
      ],
      "type": "object"
    },
    "RelativeSeriesRole": {
      "description": "How a series participates in a relative comparison.\n\n- `subject`: A security being compared.\n- `benchmark`: A benchmark used for comparison.",
      "enum": [
        "subject",
        "benchmark"
      ],
      "type": "string"
    },
    "RelativeTrendProps": {
      "$ref": "#/$defs/FinanceProps",
      "description": "Display options for a relative trend."
    },
    "RelativeTrendSnapshot": {
      "additionalProperties": false,
      "description": "Series compared from a common start date.\n\nThe Host requires strictly ascending dates, one value per date in each\nseries, and a positive first value in each series.",
      "properties": {
        "asOf": {
          "description": "ISO date of the snapshot.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "dates": {
          "description": "Common dates of the series.",
          "items": {
            "format": "date",
            "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
            "type": "string"
          },
          "maxItems": 250,
          "minItems": 2,
          "type": "array"
        },
        "series": {
          "description": "Series to compare.",
          "items": {
            "$ref": "#/$defs/RelativeSeries"
          },
          "maxItems": 6,
          "minItems": 1,
          "type": "array"
        },
        "source": {
          "description": "The data source's display name, as the data tool gave it (\"HKEX filings\"), when it names one.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        }
      },
      "required": [
        "asOf",
        "dates",
        "series"
      ],
      "type": "object",
      "x-fin-ui-rules": [
        {
          "items": "dates",
          "key": "",
          "order": "strictlyAscending",
          "rule": "ordered"
        },
        {
          "each": "date",
          "items": "series/*/values",
          "rule": "aligned",
          "with": "dates"
        },
        {
          "items": "series/*/values",
          "rule": "positiveFirst"
        }
      ]
    },
    "ReportKind": {
      "description": "The report that supplies a set of metrics.\n\n- `income_statement`: Income statement.\n- `balance_sheet`: Balance sheet.\n- `cash_flow`: Cash flow statement.\n- `ratios`: Financial ratios.",
      "enum": [
        "income_statement",
        "balance_sheet",
        "cash_flow",
        "ratios"
      ],
      "type": "string"
    },
    "Sector": {
      "additionalProperties": false,
      "description": "A sector's move and its money flow.",
      "properties": {
        "changePercent": {
          "anyOf": [
            {
              "type": "number"
            },
            {
              "type": "null"
            }
          ],
          "description": "Its price change, in percent (`1.23` is 1.23%); null when the tool has none."
        },
        "name": {
          "description": "The sector's name, unique in the map.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        },
        "netInflow": {
          "anyOf": [
            {
              "type": "number"
            },
            {
              "type": "null"
            }
          ],
          "description": "Its net money inflow in `unit` of `currency`, negative for an outflow; null when the tool has none."
        }
      },
      "required": [
        "name",
        "changePercent",
        "netInflow"
      ],
      "type": "object"
    },
    "SectorMapProps": {
      "$ref": "#/$defs/FinanceProps",
      "description": "Display options for a sector map."
    },
    "SectorMapSnapshot": {
      "additionalProperties": false,
      "description": "Sector map snapshot: sectors in the tool's rank order, each with its move and net inflow.",
      "properties": {
        "asOf": {
          "description": "ISO date, or UTC date-time for an intraday map.",
          "format": "date-or-date-time",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}(T\\d{2}:\\d{2}:\\d{2}Z)?$",
          "type": "string"
        },
        "currency": {
          "description": "Three-letter currency code of the inflows.",
          "pattern": "^[A-Z]{3}$",
          "type": "string"
        },
        "missingReasons": {
          "$ref": "#/$defs/MissingReasons",
          "description": "Why some null figures are missing, keyed by pointer (`/sectors/2/netInflow`)."
        },
        "sectors": {
          "description": "The sectors, in the tool's rank order.",
          "items": {
            "$ref": "#/$defs/Sector"
          },
          "maxItems": 50,
          "minItems": 1,
          "type": "array"
        },
        "source": {
          "description": "Who published the data, such as `HKEX filings`; drawn beside the as-of line.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        },
        "unit": {
          "$ref": "#/$defs/Unit",
          "description": "Unit of the inflows."
        }
      },
      "required": [
        "asOf",
        "currency",
        "unit",
        "sectors"
      ],
      "type": "object",
      "x-fin-ui-rules": [
        {
          "items": "sectors",
          "key": [
            "name"
          ],
          "rule": "unique"
        },
        {
          "record": "missingReasons",
          "rule": "nullPointers"
        }
      ]
    },
    "SecurityNames": {
      "additionalProperties": false,
      "description": "A security's display name in each language fin-ui writes: zh-HK reads the Traditional Chinese name.",
      "properties": {
        "en": {
          "description": "English name.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        },
        "zhHans": {
          "description": "Simplified Chinese name.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        },
        "zhHant": {
          "description": "Traditional Chinese name.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        }
      },
      "required": [
        "en",
        "zhHans",
        "zhHant"
      ],
      "type": "object"
    },
    "SecuritySummaryProps": {
      "$ref": "#/$defs/FinanceProps",
      "description": "Display options for a security summary."
    },
    "SecuritySummarySnapshot": {
      "additionalProperties": false,
      "description": "A security's profile as the data tool returned it: its names, symbol and listing. It carries no price.",
      "properties": {
        "asOf": {
          "description": "ISO date or UTC timestamp of the profile.",
          "format": "date-or-date-time",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}(T\\d{2}:\\d{2}:\\d{2}Z)?$",
          "type": "string"
        },
        "currency": {
          "description": "Three-letter code of its trading currency.",
          "pattern": "^[A-Z]{3}$",
          "type": "string"
        },
        "exchange": {
          "description": "The exchange it lists on, as the data tool names it.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        },
        "market": {
          "description": "The market or board it trades in, as the data tool names it.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        },
        "names": {
          "$ref": "#/$defs/SecurityNames",
          "description": "Display names, one per language."
        },
        "source": {
          "description": "The data source's display name, as the data tool gave it (\"HKEX filings\"), when it names one.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        },
        "symbol": {
          "description": "Security code, such as `0700.HK`.",
          "maxLength": 64,
          "minLength": 1,
          "type": "string"
        }
      },
      "required": [
        "asOf",
        "symbol",
        "names",
        "exchange",
        "market",
        "currency"
      ],
      "type": "object"
    },
    "SensitivityAxis": {
      "additionalProperties": false,
      "description": "The assumptions on one sensitivity axis. The Host requires unique values.",
      "properties": {
        "kind": {
          "$ref": "#/$defs/SensitivityAxisKind",
          "description": "Measure of its values."
        },
        "label": {
          "description": "Name of the assumption.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        },
        "values": {
          "description": "Values in display order.",
          "items": {
            "type": "number"
          },
          "maxItems": 9,
          "minItems": 2,
          "type": "array"
        }
      },
      "required": [
        "label",
        "kind",
        "values"
      ],
      "type": "object",
      "x-fin-ui-rules": [
        {
          "items": "values",
          "key": [],
          "rule": "unique"
        }
      ]
    },
    "SensitivityAxisKind": {
      "description": "The measures an assumption axis can use without a currency scale.\n\n- `per_share`: Per-share figure.\n- `percent`: Percentage.\n- `ratio`: Multiple.\n- `count`: Count.\n- `days`: Days.",
      "enum": [
        "per_share",
        "percent",
        "ratio",
        "count",
        "days"
      ],
      "type": "string"
    },
    "SensitivityBase": {
      "additionalProperties": false,
      "description": "Coordinates of the base case.",
      "properties": {
        "column": {
          "description": "Zero-based column.",
          "maximum": 9007199254740991,
          "minimum": 0,
          "type": "integer"
        },
        "row": {
          "description": "Zero-based row.",
          "maximum": 9007199254740991,
          "minimum": 0,
          "type": "integer"
        }
      },
      "required": [
        "row",
        "column"
      ],
      "type": "object"
    },
    "SensitivityMetric": {
      "additionalProperties": false,
      "description": "A sensitivity result's label and measure.",
      "properties": {
        "kind": {
          "$ref": "#/$defs/MetricKind",
          "description": "Result measure."
        },
        "label": {
          "description": "Result label.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        }
      },
      "required": [
        "label",
        "kind"
      ],
      "type": "object"
    },
    "SensitivityReference": {
      "additionalProperties": false,
      "description": "A reference figure to compare with the grid's values.",
      "properties": {
        "label": {
          "description": "Reference label, such as \"Last close\".",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        },
        "value": {
          "description": "Reference figure in the grid's measure.",
          "type": "number"
        }
      },
      "required": [
        "label",
        "value"
      ],
      "type": "object"
    },
    "Shareholder": {
      "additionalProperties": false,
      "description": "A shareholder and their disclosed holding.",
      "properties": {
        "asOf": {
          "description": "ISO date of the holder's latest filing, when it differs by holder.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "heldPercent": {
          "description": "Percentage held.",
          "type": "number"
        },
        "heldShares": {
          "description": "Number of shares held.",
          "maximum": 9007199254740991,
          "minimum": 0,
          "type": "integer"
        },
        "name": {
          "description": "Holder name.",
          "maxLength": 120,
          "type": "string"
        }
      },
      "required": [
        "name",
        "heldPercent",
        "heldShares"
      ],
      "type": "object"
    },
    "ShareholdingProps": {
      "$ref": "#/$defs/FinanceProps",
      "description": "Display options for a shareholding card."
    },
    "ShareholdingSnapshot": {
      "additionalProperties": false,
      "description": "Disclosed holdings and shareholder totals.",
      "properties": {
        "asOf": {
          "description": "ISO date of the snapshot.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "freeFloatPercent": {
          "description": "Percentage of shares in free float, when reported.",
          "type": "number"
        },
        "holders": {
          "description": "Holders included in the snapshot.",
          "items": {
            "$ref": "#/$defs/Shareholder"
          },
          "maxItems": 50,
          "type": "array"
        },
        "issuedShares": {
          "description": "Total issued shares, when reported.",
          "maximum": 9007199254740991,
          "minimum": 0,
          "type": "integer"
        },
        "otherPercent": {
          "description": "Percentage held by everyone outside `holders` (\"Other / Public\"), when the data tool reports it.",
          "type": "number"
        },
        "source": {
          "description": "The data source's display name, as the data tool gave it (\"HKEX filings\"), when it names one.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        },
        "subject": {
          "$ref": "#/$defs/Subject",
          "description": "The security the snapshot is about, as the data tool returned it."
        },
        "totalHolders": {
          "description": "Total number of holders.",
          "maximum": 9007199254740991,
          "minimum": 0,
          "type": "integer"
        }
      },
      "required": [
        "asOf",
        "subject",
        "holders",
        "totalHolders"
      ],
      "type": "object"
    },
    "SignalCategory": {
      "description": "What a signal reads.\n\n- `funding`: Perpetual funding rates.\n- `open_interest`: Open interest.\n- `liquidation`: Liquidations.\n- `technical`: A technical indicator.",
      "enum": [
        "funding",
        "open_interest",
        "liquidation",
        "technical"
      ],
      "type": "string"
    },
    "SignalEntry": {
      "additionalProperties": false,
      "description": "A fired signal, as the app defines it.",
      "properties": {
        "category": {
          "$ref": "#/$defs/SignalCategory",
          "description": "What it reads."
        },
        "direction": {
          "$ref": "#/$defs/SignalSide",
          "description": "The side it points to."
        },
        "firedAt": {
          "description": "UTC timestamp it fired at (`YYYY-MM-DDTHH:MM:SSZ`).",
          "format": "date-time",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}Z$",
          "type": "string"
        },
        "kind": {
          "$ref": "#/$defs/MetricKind",
          "description": "The measure of `value`."
        },
        "name": {
          "description": "The app's name for it.",
          "type": "string"
        },
        "strength": {
          "description": "Strength step, `1..=5`.",
          "maximum": 5,
          "minimum": 1,
          "type": "integer"
        },
        "timeframe": {
          "description": "The timeframe it is computed on, as the app writes it (`1h`, `4h`).",
          "type": "string"
        },
        "unit": {
          "$ref": "#/$defs/Unit",
          "description": "The scale of an amount `value`; `one` for every other kind."
        },
        "value": {
          "anyOf": [
            {
              "type": "number"
            },
            {
              "type": "null"
            }
          ],
          "description": "The reading that fired it, or null."
        },
        "weight": {
          "description": "The app's weight in the composite bias, at least 0.",
          "minimum": 0,
          "type": "number"
        }
      },
      "required": [
        "direction",
        "category",
        "name",
        "timeframe",
        "value",
        "kind",
        "unit",
        "strength",
        "weight",
        "firedAt"
      ],
      "type": "object"
    },
    "SignalSide": {
      "description": "Which side a signal points to.\n\n- `long`: Toward a rise.\n- `short`: Toward a fall.",
      "enum": [
        "long",
        "short"
      ],
      "type": "string"
    },
    "SignalSnapshot": {
      "additionalProperties": false,
      "description": "Fired signals. Read by both the signal list and the bias gauge, so the score is always that of the listed signals.",
      "properties": {
        "asOf": {
          "description": "UTC timestamp of the snapshot (`YYYY-MM-DDTHH:MM:SSZ`), which ages are measured from.",
          "format": "date-time",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}Z$",
          "type": "string"
        },
        "signals": {
          "description": "Signals, in app order.",
          "items": {
            "$ref": "#/$defs/SignalEntry"
          },
          "type": "array"
        }
      },
      "required": [
        "asOf",
        "signals"
      ],
      "type": "object"
    },
    "StatementChartProps": {
      "$ref": "#/$defs/FinanceProps",
      "description": "Display options for a statement chart."
    },
    "StatementChartSnapshot": {
      "additionalProperties": false,
      "description": "Statement lines for one or more reporting periods.\n\nThe Host requires unique metric IDs and date/type pairs, and every period's\nmetric record must have exactly the declared IDs.",
      "properties": {
        "asOf": {
          "description": "ISO date of the snapshot.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "currency": {
          "description": "Three-letter currency code.",
          "pattern": "^[A-Z]{3}$",
          "type": "string"
        },
        "metrics": {
          "description": "Declared statement lines.",
          "items": {
            "$ref": "#/$defs/AmountMetric"
          },
          "maxItems": 30,
          "minItems": 1,
          "type": "array"
        },
        "periods": {
          "description": "Periods and their figures.",
          "items": {
            "$ref": "#/$defs/StatementPeriod"
          },
          "maxItems": 2,
          "minItems": 1,
          "type": "array"
        },
        "reportKind": {
          "$ref": "#/$defs/StatementReportKind",
          "description": "Financial statement supplying the figures."
        },
        "source": {
          "description": "The data source's display name, as the data tool gave it (\"HKEX filings\"), when it names one.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        },
        "subject": {
          "$ref": "#/$defs/Subject",
          "description": "The security the snapshot is about, as the data tool returned it."
        },
        "unit": {
          "$ref": "#/$defs/Unit",
          "description": "Unit of the figures."
        }
      },
      "required": [
        "asOf",
        "subject",
        "currency",
        "unit",
        "reportKind",
        "metrics",
        "periods"
      ],
      "type": "object",
      "x-fin-ui-rules": [
        {
          "items": "metrics",
          "key": [
            "id"
          ],
          "rule": "unique"
        },
        {
          "ids": "metrics/*/id",
          "record": "periods/*/metrics",
          "rule": "exactKeys"
        },
        {
          "items": "periods",
          "key": [
            "periodEnd",
            "periodType"
          ],
          "rule": "unique"
        }
      ]
    },
    "StatementFlowLink": {
      "additionalProperties": false,
      "description": "An amount running from one line into another.",
      "properties": {
        "source": {
          "description": "The line it leaves.",
          "maxLength": 64,
          "minLength": 1,
          "type": "string"
        },
        "target": {
          "description": "The line it enters.",
          "maxLength": 64,
          "minLength": 1,
          "type": "string"
        },
        "value": {
          "description": "The amount, in `unit`; zero or more.",
          "minimum": 0,
          "type": "number"
        }
      },
      "required": [
        "source",
        "target",
        "value"
      ],
      "type": "object"
    },
    "StatementFlowNode": {
      "additionalProperties": false,
      "description": "A statement line in a flow.",
      "properties": {
        "id": {
          "description": "Unique among the lines; links name it.",
          "maxLength": 64,
          "minLength": 1,
          "type": "string"
        },
        "label": {
          "description": "The line's name, as the tool wrote it.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        },
        "tone": {
          "$ref": "#/$defs/FlowTone",
          "description": "How the line stands out; neutral when absent."
        }
      },
      "required": [
        "id",
        "label"
      ],
      "type": "object"
    },
    "StatementPeriod": {
      "additionalProperties": false,
      "description": "The amount metrics for one fiscal period.",
      "properties": {
        "metrics": {
          "additionalProperties": {
            "anyOf": [
              {
                "type": "number"
              },
              {
                "type": "null"
              }
            ]
          },
          "description": "Amounts or explicit nulls keyed by metric ID.",
          "propertyNames": {
            "maxLength": 64,
            "minLength": 1
          },
          "type": "object"
        },
        "periodEnd": {
          "description": "ISO period-end date.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "periodType": {
          "$ref": "#/$defs/PeriodType",
          "description": "Fiscal span."
        }
      },
      "required": [
        "periodEnd",
        "periodType",
        "metrics"
      ],
      "type": "object"
    },
    "StatementReportKind": {
      "description": "The financial statements supported by the statement chart.\n\n- `income_statement`: Income statement.\n- `balance_sheet`: Balance sheet.\n- `cash_flow`: Cash flow statement.",
      "enum": [
        "income_statement",
        "balance_sheet",
        "cash_flow"
      ],
      "type": "string"
    },
    "StatementSankeyProps": {
      "$ref": "#/$defs/FinanceProps",
      "description": "Display options for a statement sankey."
    },
    "StatementSankeySnapshot": {
      "additionalProperties": false,
      "description": "Statement sankey snapshot: one period's flows between the lines of a statement.",
      "properties": {
        "asOf": {
          "description": "ISO date of the snapshot.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "currency": {
          "description": "Three-letter currency code.",
          "pattern": "^[A-Z]{3}$",
          "type": "string"
        },
        "links": {
          "description": "The flows between them: no line flows into itself or back into a line it came from, and no line sends out\nmore than it takes in, except a line no link enters.",
          "items": {
            "$ref": "#/$defs/StatementFlowLink"
          },
          "maxItems": 50,
          "minItems": 1,
          "type": "array"
        },
        "nodes": {
          "description": "The lines.",
          "items": {
            "$ref": "#/$defs/StatementFlowNode"
          },
          "maxItems": 50,
          "minItems": 1,
          "type": "array"
        },
        "period": {
          "$ref": "#/$defs/Period",
          "description": "The period the amounts are for."
        },
        "source": {
          "description": "Who published the data, such as `HKEX filings`; drawn beside the as-of line.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        },
        "subject": {
          "$ref": "#/$defs/Subject",
          "description": "The security the snapshot is about, as the data tool returned it."
        },
        "template": {
          "$ref": "#/$defs/StatementTemplate",
          "description": "The template the lines come from."
        },
        "unit": {
          "$ref": "#/$defs/Unit",
          "description": "Unit of the amounts."
        }
      },
      "required": [
        "asOf",
        "subject",
        "currency",
        "unit",
        "template",
        "period",
        "nodes",
        "links"
      ],
      "type": "object",
      "x-fin-ui-rules": [
        {
          "items": "nodes",
          "key": [
            "id"
          ],
          "rule": "unique"
        },
        {
          "of": "nodes/*/id",
          "rule": "memberOf",
          "value": "links/*/source"
        },
        {
          "of": "nodes/*/id",
          "rule": "memberOf",
          "value": "links/*/target"
        },
        {
          "links": "links",
          "rule": "flow",
          "tolerance": 1e-9
        }
      ]
    },
    "StatementTemplate": {
      "description": "The statement template a flow's lines come from.\n\n- `non_bank`: The income statement of a company that is not a bank.",
      "enum": [
        "non_bank"
      ],
      "type": "string"
    },
    "Subject": {
      "additionalProperties": false,
      "description": "The security a single-subject snapshot is about. Cards show it, and the Host exempts its code from the number\ncheck, only from the bound snapshot: never from model-written props.",
      "properties": {
        "code": {
          "description": "Security code, such as `0700.HK`.",
          "maxLength": 64,
          "minLength": 1,
          "type": "string"
        },
        "name": {
          "description": "Display name.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        }
      },
      "required": [
        "code",
        "name"
      ],
      "type": "object"
    },
    "TokenSupplySnapshot": {
      "additionalProperties": false,
      "description": "A token's supply tiers, price and unlock schedule. Every figure is optional: a missing tier draws nothing.\n\nfin-ui rejects inconsistent tiers (circulating above total, total above max, a negative amount, more unlocking\nwithin the window than is locked) and draws nothing for them. The Host bounds `decimals` to `0..=100` and\nrequires `unlocks` in ascending date order.",
      "properties": {
        "asOf": {
          "description": "ISO date of the snapshot; the unlock window starts the day after.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "circulating": {
          "description": "Tokens in circulation, when given.",
          "type": "number"
        },
        "decimals": {
          "description": "Decimal places token amounts are shown to.",
          "maximum": 100,
          "minimum": 0,
          "type": "integer"
        },
        "max": {
          "description": "Tokens that can ever exist, when supply is capped and the tool gives it.",
          "type": "number"
        },
        "price": {
          "description": "Price per token in `quote`, when given.",
          "type": "number"
        },
        "quote": {
          "description": "Asset the price and values are in, such as `USD` or `USDT`.",
          "type": "string"
        },
        "symbol": {
          "description": "Token symbol, such as `ARB`.",
          "type": "string"
        },
        "total": {
          "description": "Tokens issued so far, circulating and locked, when given.",
          "type": "number"
        },
        "unlocks": {
          "description": "Scheduled unlocks, oldest first, when given.",
          "items": {
            "$ref": "#/$defs/TokenUnlockEntry"
          },
          "type": "array"
        }
      },
      "required": [
        "asOf",
        "symbol",
        "quote",
        "decimals"
      ],
      "type": "object",
      "x-fin-ui-rules": [
        {
          "items": "unlocks",
          "key": "date",
          "order": "ascending",
          "rule": "ordered"
        }
      ]
    },
    "TokenUnlockEntry": {
      "additionalProperties": false,
      "description": "A scheduled release of locked tokens to one recipient group: a supply event, the token counterpart of a lock-up\nexpiry ([`EventType::Lockup`](super::EventType::Lockup)).",
      "properties": {
        "amount": {
          "description": "Tokens unlocked, not negative.",
          "minimum": 0,
          "type": "number"
        },
        "date": {
          "description": "ISO date (`YYYY-MM-DD`) the tokens unlock.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "recipient": {
          "description": "Who receives them, as the data tool names the group: `Team`, `Investors`, `Ecosystem`.",
          "type": "string"
        }
      },
      "required": [
        "date",
        "recipient",
        "amount"
      ],
      "type": "object"
    },
    "Unit": {
      "description": "The scale an amount is given in.",
      "enum": [
        "one",
        "thousand",
        "ten_thousand",
        "million",
        "hundred_million",
        "trillion"
      ],
      "type": "string"
    },
    "ValuationSensitivityProps": {
      "$ref": "#/$defs/FinanceProps",
      "description": "Display options for a valuation sensitivity grid."
    },
    "ValuationSensitivitySnapshot": {
      "additionalProperties": false,
      "description": "A two-way valuation sensitivity grid.\n\nThe Host requires a unit for amounts and a currency for amounts and per-share\nfigures. The grid must have one row per row assumption and one cell per\ncolumn assumption in each row. Base coordinates must be in bounds.",
      "properties": {
        "asOf": {
          "description": "ISO date of the snapshot.",
          "format": "date",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}$",
          "type": "string"
        },
        "base": {
          "$ref": "#/$defs/SensitivityBase",
          "description": "Highlighted base coordinates, when supplied."
        },
        "columns": {
          "$ref": "#/$defs/SensitivityAxis",
          "description": "Column assumption axis."
        },
        "currency": {
          "description": "Three-letter currency code when supplied.",
          "pattern": "^[A-Z]{3}$",
          "type": "string"
        },
        "metric": {
          "$ref": "#/$defs/SensitivityMetric",
          "description": "Label and measure of the grid's results."
        },
        "missingReasons": {
          "$ref": "#/$defs/MissingReasons",
          "description": "Why some null results are missing, when the tool says."
        },
        "reference": {
          "$ref": "#/$defs/SensitivityReference",
          "description": "Reference to compare with, when supplied."
        },
        "rows": {
          "$ref": "#/$defs/SensitivityAxis",
          "description": "Row assumption axis."
        },
        "source": {
          "description": "The data source's display name, as the data tool gave it (\"HKEX filings\"), when it names one.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        },
        "subject": {
          "$ref": "#/$defs/Subject",
          "description": "The security the snapshot is about, as the data tool returned it."
        },
        "unit": {
          "$ref": "#/$defs/Unit",
          "description": "Unit of an amount result, when supplied."
        },
        "values": {
          "description": "Row-major results, with nulls for missing figures.",
          "items": {
            "items": {
              "anyOf": [
                {
                  "type": "number"
                },
                {
                  "type": "null"
                }
              ]
            },
            "maxItems": 9,
            "type": "array"
          },
          "maxItems": 9,
          "type": "array"
        }
      },
      "required": [
        "asOf",
        "subject",
        "metric",
        "rows",
        "columns",
        "values"
      ],
      "type": "object",
      "x-fin-ui-rules": [
        {
          "kinds": "metric/kind",
          "rule": "scale"
        },
        {
          "each": "row",
          "items": "values",
          "rule": "aligned",
          "with": "rows/values"
        },
        {
          "each": "column",
          "items": "values/*",
          "rule": "aligned",
          "with": "columns/values"
        },
        {
          "index": "base/row",
          "items": "rows/values",
          "rule": "indexOf"
        },
        {
          "index": "base/column",
          "items": "columns/values",
          "rule": "indexOf"
        },
        {
          "record": "missingReasons",
          "rule": "nullPointers"
        }
      ]
    },
    "VenueRate": {
      "additionalProperties": false,
      "description": "One venue's current funding of an asset.\n\nThe Host bounds `interval_hours` to `1..=8`, as [`FundingSnapshot`]'s.",
      "properties": {
        "intervalHours": {
          "description": "Hours between settlements on this venue for this asset.",
          "maximum": 8,
          "minimum": 1,
          "type": "integer"
        },
        "ratePercent": {
          "description": "The rate of the interval now accruing, in percent per interval (0.01 is 0.01%).",
          "type": "number"
        }
      },
      "required": [
        "ratePercent",
        "intervalHours"
      ],
      "type": "object"
    },
    "WebFigure": {
      "additionalProperties": false,
      "description": "How a page prints one figure of the view.",
      "properties": {
        "cite": {
          "description": "ID of the quote the digits are in.",
          "maxLength": 64,
          "minLength": 1,
          "type": "string"
        },
        "digits": {
          "description": "The digits as the page prints them, without sign or scale: `1,234.5`.",
          "maxLength": 64,
          "minLength": 1,
          "pattern": "^(\\d{1,3}(,\\d{3})+|\\d+)(\\.\\d+)?$",
          "type": "string"
        },
        "row": {
          "description": "The name of the row or figure as the page prints it.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        },
        "scale": {
          "$ref": "#/$defs/WebFigureScale",
          "description": "The scale the digits are in."
        },
        "sign": {
          "$ref": "#/$defs/WebSign",
          "description": "The figure's sign."
        }
      },
      "required": [
        "row",
        "digits",
        "sign",
        "scale",
        "cite"
      ],
      "type": "object"
    },
    "WebFigureScale": {
      "additionalProperties": false,
      "description": "A figure's scale and the quote that states it.",
      "properties": {
        "cite": {
          "description": "ID of the quote that states the scale.",
          "maxLength": 64,
          "minLength": 1,
          "type": "string"
        },
        "value": {
          "$ref": "#/$defs/WebScale",
          "description": "The scale the page prints."
        }
      },
      "required": [
        "value",
        "cite"
      ],
      "type": "object"
    },
    "WebQuote": {
      "additionalProperties": false,
      "description": "Words of a page that the Host found in the text it read.",
      "properties": {
        "id": {
          "description": "Identifier unique in the snapshot.",
          "maxLength": 64,
          "minLength": 1,
          "type": "string"
        },
        "sourceId": {
          "description": "ID of the source the words are from.",
          "maxLength": 64,
          "minLength": 1,
          "type": "string"
        },
        "text": {
          "description": "The words, as the page has them.",
          "maxLength": 200,
          "minLength": 1,
          "type": "string"
        }
      },
      "required": [
        "id",
        "sourceId",
        "text"
      ],
      "type": "object"
    },
    "WebScale": {
      "description": "The scale a page prints a figure in. Wider than [`super::Unit`]: a page also prints cents and billions.\n\n- `hundredth`: A hundredth of the currency: cents, 分.",
      "enum": [
        "hundredth",
        "one",
        "thousand",
        "ten_thousand",
        "million",
        "hundred_million",
        "billion",
        "trillion"
      ],
      "type": "string"
    },
    "WebSign": {
      "description": "Whether the page gives a figure as positive or negative. A loss in brackets is negative.",
      "enum": [
        "positive",
        "negative"
      ],
      "type": "string"
    },
    "WebSource": {
      "additionalProperties": false,
      "description": "A page the Host read.",
      "properties": {
        "capturedAt": {
          "description": "When the Host read the page. It never stands in for a data or publish date.",
          "format": "date-time",
          "pattern": "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}Z$",
          "type": "string"
        },
        "id": {
          "description": "Identifier unique in the snapshot.",
          "maxLength": 64,
          "minLength": 1,
          "type": "string"
        },
        "publishedAt": {
          "anyOf": [
            {
              "format": "date-or-date-time",
              "pattern": "^\\d{4}-\\d{2}-\\d{2}(T\\d{2}:\\d{2}:\\d{2}Z)?$",
              "type": "string"
            },
            {
              "type": "null"
            }
          ],
          "description": "When the page says it was published, or null."
        },
        "site": {
          "description": "The site's name.",
          "maxLength": 120,
          "minLength": 1,
          "type": "string"
        },
        "textHash": {
          "description": "SHA-256 of the text the Host read, in lowercase hexadecimal.",
          "pattern": "^[0-9a-f]{64}$",
          "type": "string"
        },
        "title": {
          "description": "The page's title.",
          "maxLength": 240,
          "type": "string"
        },
        "url": {
          "description": "The page's final address, as the Host recorded it.",
          "maxLength": 2048,
          "minLength": 1,
          "pattern": "^https?://[^\\s/?#@]+([/?#]\\S*)?$",
          "type": "string"
        }
      },
      "required": [
        "id",
        "url",
        "site",
        "title",
        "publishedAt",
        "capturedAt",
        "textHash"
      ],
      "type": "object"
    },
    "WebSourcedSnapshot": {
      "additionalProperties": false,
      "description": "Figures a model read on public web pages, each with the words that state it: never verified data.\n\nIt wraps exactly one fin-ui snapshot. The keys of `figures` and `citations` are RFC 6901 pointers from this object\n(`/statementChart/periods/0/metrics/revenue`). The Host checks each quote against the page and computes each\nfigure from its digits and scale before it accepts the snapshot.",
      "properties": {
        "citations": {
          "additionalProperties": {
            "items": {
              "maxLength": 64,
              "minLength": 1,
              "type": "string"
            },
            "maxItems": 200,
            "minItems": 1,
            "type": "array"
          },
          "description": "IDs of the quotes that state each data date, currency and period of the view.",
          "type": "object"
        },
        "figures": {
          "additionalProperties": {
            "$ref": "#/$defs/WebFigure"
          },
          "description": "How the page prints each figure of the view: one entry for every figure that is not null.",
          "type": "object"
        },
        "kpiStrip": {
          "$ref": "#/$defs/KpiSnapshot",
          "description": "The view, when it is a KPI strip."
        },
        "metricTable": {
          "$ref": "#/$defs/MetricTableSnapshot",
          "description": "The view, when it is a metric table."
        },
        "peerComparison": {
          "$ref": "#/$defs/PeerComparisonSnapshot",
          "description": "The view, when it is a peer comparison."
        },
        "quotes": {
          "description": "The quotes the figures and citations name.",
          "items": {
            "$ref": "#/$defs/WebQuote"
          },
          "maxItems": 200,
          "minItems": 1,
          "type": "array"
        },
        "sources": {
          "description": "The pages the quotes are from.",
          "items": {
            "$ref": "#/$defs/WebSource"
          },
          "maxItems": 20,
          "minItems": 1,
          "type": "array"
        },
        "statementChart": {
          "$ref": "#/$defs/StatementChartSnapshot",
          "description": "The view, when it is a statement chart."
        }
      },
      "required": [
        "figures",
        "citations",
        "quotes",
        "sources"
      ],
      "type": "object",
      "x-fin-ui-rules": [
        {
          "members": [
            "kpiStrip",
            "metricTable",
            "statementChart",
            "peerComparison"
          ],
          "rule": "oneOf"
        },
        {
          "paths": [
            "kpiStrip/source",
            "kpiStrip/missingReasons",
            "metricTable/source",
            "metricTable/missingReasons",
            "statementChart/source",
            "peerComparison/source"
          ],
          "rule": "absent"
        },
        {
          "paths": [
            "kpiStrip/items/*/value",
            "kpiStrip/items/*/change/value",
            "metricTable/cells/*/*/value",
            "statementChart/periods/*/metrics/*",
            "peerComparison/values/*/*"
          ],
          "record": "figures",
          "rule": "pointerKeys"
        },
        {
          "paths": [
            "kpiStrip/asOf",
            "kpiStrip/currency",
            "metricTable/asOf",
            "metricTable/companies/*/currency",
            "metricTable/cells/*/*/asOf",
            "statementChart/asOf",
            "statementChart/currency",
            "statementChart/periods/*/periodEnd",
            "peerComparison/asOf",
            "peerComparison/companies/*/currency"
          ],
          "record": "citations",
          "rule": "pointerKeys"
        },
        {
          "items": "quotes",
          "key": [
            "id"
          ],
          "rule": "unique"
        },
        {
          "items": "sources",
          "key": [
            "id"
          ],
          "rule": "unique"
        },
        {
          "of": "sources/*/id",
          "rule": "memberOf",
          "value": "quotes/*/sourceId"
        },
        {
          "of": "quotes/*/id",
          "rule": "memberOf",
          "value": "figures/*/cite"
        },
        {
          "of": "quotes/*/id",
          "rule": "memberOf",
          "value": "figures/*/scale/cite"
        },
        {
          "of": "quotes/*/id",
          "rule": "memberOf",
          "value": "citations/*/*"
        }
      ]
    },
    "WidgetLayout": {
      "description": "A requested widget layout.\n\n- `compact`: Compact.\n- `full`: Full.",
      "enum": [
        "compact",
        "full"
      ],
      "type": "string"
    },
    "WidgetSize": {
      "description": "A requested widget size.\n\n- `sm`: Small.\n- `md`: Medium.\n- `lg`: Large.",
      "enum": [
        "sm",
        "md",
        "lg"
      ],
      "type": "string"
    }
  },
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "fin-ui finance snapshot contract",
  "x-fin-ui-components": {
    "change_list": {
      "props": "ChangeListProps",
      "snapshot": "ChangeListSnapshot"
    },
    "event_timeline": {
      "props": "EventTimelineProps",
      "snapshot": "EventTimelineSnapshot"
    },
    "figure_chip": {
      "props": "FigureChipProps",
      "snapshot": "FigureChipSnapshot"
    },
    "financial_trend": {
      "props": "FinancialTrendProps",
      "snapshot": "FinancialTrendSnapshot"
    },
    "kpi_strip": {
      "props": "KpiStripProps",
      "snapshot": "KpiSnapshot"
    },
    "metric_compare": {
      "props": "MetricCompareProps",
      "snapshot": "MetricCompareSnapshot"
    },
    "metric_table": {
      "props": "MetricTableProps",
      "snapshot": "MetricTableSnapshot"
    },
    "peer_comparison": {
      "props": "PeerComparisonProps",
      "snapshot": "PeerComparisonSnapshot"
    },
    "price_chart": {
      "props": "PriceChartProps",
      "snapshot": "PriceChartSnapshot"
    },
    "price_trend": {
      "props": "PriceTrendProps",
      "snapshot": "PriceTrendSnapshot"
    },
    "relative_trend": {
      "props": "RelativeTrendProps",
      "snapshot": "RelativeTrendSnapshot"
    },
    "sector_map": {
      "props": "SectorMapProps",
      "snapshot": "SectorMapSnapshot"
    },
    "security_summary": {
      "props": "SecuritySummaryProps",
      "snapshot": "SecuritySummarySnapshot"
    },
    "shareholding": {
      "props": "ShareholdingProps",
      "snapshot": "ShareholdingSnapshot"
    },
    "statement_chart": {
      "props": "StatementChartProps",
      "snapshot": "StatementChartSnapshot"
    },
    "statement_sankey": {
      "props": "StatementSankeyProps",
      "snapshot": "StatementSankeySnapshot"
    },
    "valuation_sensitivity": {
      "props": "ValuationSensitivityProps",
      "snapshot": "ValuationSensitivitySnapshot"
    }
  }
};

/** The finance widget components, in fin-ui's order. */
export const FINANCE_COMPONENTS = Object.freeze(["metric_compare", "statement_chart", "price_chart", "price_trend", "relative_trend", "financial_trend", "shareholding", "peer_comparison", "metric_table", "event_timeline", "change_list", "kpi_strip", "valuation_sensitivity", "figure_chip", "security_summary", "statement_sankey", "sector_map"]);

/** fin-ui's finance data and rendering bounds. */
export const FIN_UI_LIMITS = Object.freeze({
  /** Maximum series points. */
  SERIES_POINTS: 250,
  /** Maximum series per chart. */
  SERIES_PER_CHART: 5,
  /** Maximum relative trend series. */
  RELATIVE_TREND_SERIES: 6,
  /** Minimum number of requested metrics in a metric comparison. */
  COMPARE_METRICS_MIN: 2,
  /** Maximum number of requested metrics in a metric comparison. */
  COMPARE_METRICS_MAX: 3,
  /** Maximum statement metrics. */
  STATEMENT_METRICS: 30,
  /** Maximum statement periods. */
  STATEMENT_PERIODS: 2,
  /** Maximum peer metrics. */
  PEER_METRICS: 3,
  /** Maximum metric table rows. */
  TABLE_ROWS: 50,
  /** Maximum metric table columns, the metric name column included. */
  TABLE_COLUMNS: 8,
  /** Maximum snapshot rows. */
  SNAPSHOT_ROWS: 50,
  /** Minimum number of KPIs. */
  KPIS_MIN: 2,
  /** Maximum number of KPIs. */
  KPIS_MAX: 6,
  /** Minimum number of values on a sensitivity axis. */
  SENSITIVITY_AXIS_MIN: 2,
  /** Maximum number of values on a sensitivity axis. */
  SENSITIVITY_AXIS_MAX: 9,
  /** Maximum web pages one web-sourced view cites. */
  WEB_SOURCES: 20,
  /** Maximum quotes of one web-sourced view. */
  WEB_QUOTES: 200,
  /** Maximum length of a quote from a web page. */
  WEB_QUOTE_CHARS: 200,
  /** Maximum label length. */
  LABEL_CHARS: 120,
  /** Maximum length of finance notes and terms. */
  FINANCE_DETAIL_CHARS: 240,
  /** Maximum identifier length. */
  IDENTIFIER_CHARS: 64,
  /** Maximum URL length. */
  URL_CHARS: 2048,
  /** Minimum significant digits of a price (a venue's tick precision). */
  PRICE_DIGITS_MIN: 1,
  /** Maximum significant digits of a price: what binary64 carries. */
  PRICE_DIGITS_MAX: 17,
  /** Maximum decimal places of an asset amount. */
  DECIMALS_MAX: 100,
  /** Minimum hours between funding settlements. */
  FUNDING_INTERVAL_HOURS_MIN: 1,
  /** Maximum hours between funding settlements. */
  FUNDING_INTERVAL_HOURS_MAX: 8,
  /** Minimum strength step of a signal. */
  SIGNAL_STRENGTH_MIN: 1,
  /** Maximum strength step of a signal. */
  SIGNAL_STRENGTH_MAX: 5,
});
