/* @ts-self-types="./catalog.d.ts" */
// Generated from catalog/catalog.json: run `FIN_UI_BLESS=1 cargo test --test spec_package`.
export const FINANCE_CATALOG = {
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://github.com/aimpact-inc/fin-ui/catalog/catalog.json",
  "protocolVersion": "1.0",
  "title": "fin-ui finance catalog",
  "description": "fin-ui's Host-bound finance components. Each draws a verified snapshot bound to its `snapshot` prop; the model writes only the title and display options.",
  "catalogId": "aimpact-inc/fin-ui/finance/v1",
  "components": {
    "MetricCompare": {
      "type": "object",
      "description": "Two reporting periods of selected metrics, from a verified snapshot.",
      "metadata": {
        "extensions": {
          "com_aimpact_genui": {
            "hostBound": true,
            "dataProp": "snapshot",
            "evidence": [
              "/values/*/current",
              "/values/*/previous"
            ],
            "citable": true,
            "asOf": "/asOf"
          }
        }
      },
      "properties": {
        "component": {
          "const": "MetricCompare"
        },
        "snapshot": {
          "$ref": "common_types.json#/$defs/DataBinding"
        },
        "title": {
          "type": "string",
          "minLength": 1,
          "description": "Plain card title, written by the model. It draws as model text."
        },
        "size": {
          "type": "string",
          "enum": [
            "sm",
            "md",
            "lg"
          ],
          "description": "Requested size."
        },
        "layout": {
          "type": "string",
          "enum": [
            "compact",
            "full"
          ],
          "description": "Requested layout."
        },
        "metrics": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1,
            "maxLength": 64
          },
          "minItems": 2,
          "maxItems": 3,
          "uniqueItems": true,
          "description": "Selected metric IDs, in display order. Each names a metric of the bound snapshot."
        },
        "visibleWhen": {
          "$ref": "#/$defs/VisibleWhen"
        }
      },
      "required": [
        "component",
        "snapshot",
        "metrics"
      ],
      "additionalProperties": false
    },
    "StatementChart": {
      "type": "object",
      "description": "Statement lines over reporting periods, from a verified snapshot.",
      "metadata": {
        "extensions": {
          "com_aimpact_genui": {
            "hostBound": true,
            "dataProp": "snapshot",
            "evidence": [
              "/periods/*/metrics/*"
            ],
            "citable": true,
            "asOf": "/asOf"
          }
        }
      },
      "properties": {
        "component": {
          "const": "StatementChart"
        },
        "snapshot": {
          "$ref": "common_types.json#/$defs/DataBinding"
        },
        "title": {
          "type": "string",
          "minLength": 1,
          "description": "Plain card title, written by the model. It draws as model text."
        },
        "size": {
          "type": "string",
          "enum": [
            "sm",
            "md",
            "lg"
          ],
          "description": "Requested size."
        },
        "layout": {
          "type": "string",
          "enum": [
            "compact",
            "full"
          ],
          "description": "Requested layout."
        },
        "visibleWhen": {
          "$ref": "#/$defs/VisibleWhen"
        }
      },
      "required": [
        "component",
        "snapshot"
      ],
      "additionalProperties": false
    },
    "PriceChart": {
      "type": "object",
      "description": "Closing prices over time, from a verified snapshot.",
      "metadata": {
        "extensions": {
          "com_aimpact_genui": {
            "hostBound": true,
            "dataProp": "snapshot",
            "evidence": [
              "/points/*/1"
            ],
            "citable": true,
            "asOf": "/asOf"
          }
        }
      },
      "properties": {
        "component": {
          "const": "PriceChart"
        },
        "snapshot": {
          "$ref": "common_types.json#/$defs/DataBinding"
        },
        "title": {
          "type": "string",
          "minLength": 1,
          "description": "Plain card title, written by the model. It draws as model text."
        },
        "size": {
          "type": "string",
          "enum": [
            "sm",
            "md",
            "lg"
          ],
          "description": "Requested size."
        },
        "layout": {
          "type": "string",
          "enum": [
            "compact",
            "full"
          ],
          "description": "Requested layout."
        },
        "visibleWhen": {
          "$ref": "#/$defs/VisibleWhen"
        }
      },
      "required": [
        "component",
        "snapshot"
      ],
      "additionalProperties": false
    },
    "PriceTrend": {
      "type": "object",
      "description": "Daily OHLCV bars with an overlay and an indicator fin-ui computes, from a verified snapshot.",
      "metadata": {
        "extensions": {
          "com_aimpact_genui": {
            "hostBound": true,
            "dataProp": "snapshot",
            "evidence": [
              "/bars/*/open",
              "/bars/*/high",
              "/bars/*/low",
              "/bars/*/close",
              "/bars/*/volume"
            ],
            "citable": true,
            "asOf": "/asOf"
          }
        }
      },
      "properties": {
        "component": {
          "const": "PriceTrend"
        },
        "snapshot": {
          "$ref": "common_types.json#/$defs/DataBinding"
        },
        "title": {
          "type": "string",
          "minLength": 1,
          "description": "Plain card title, written by the model. It draws as model text."
        },
        "size": {
          "type": "string",
          "enum": [
            "sm",
            "md",
            "lg"
          ],
          "description": "Requested size."
        },
        "layout": {
          "type": "string",
          "enum": [
            "compact",
            "full"
          ],
          "description": "Requested layout."
        },
        "overlay": {
          "type": "string",
          "enum": [
            "ma",
            "ema",
            "boll",
            "none"
          ],
          "description": "Candle overlay. The renderer defaults to moving averages."
        },
        "indicator": {
          "type": "string",
          "enum": [
            "none",
            "macd",
            "rsi",
            "kdj"
          ],
          "description": "Lower indicator. The renderer defaults to no lower indicator."
        },
        "visibleWhen": {
          "$ref": "#/$defs/VisibleWhen"
        }
      },
      "required": [
        "component",
        "snapshot"
      ],
      "additionalProperties": false
    },
    "RelativeTrend": {
      "type": "object",
      "description": "Series compared from a common start date, from a verified snapshot.",
      "metadata": {
        "extensions": {
          "com_aimpact_genui": {
            "hostBound": true,
            "dataProp": "snapshot",
            "evidence": [
              "/series/*/values/*"
            ],
            "citable": true,
            "asOf": "/asOf"
          }
        }
      },
      "properties": {
        "component": {
          "const": "RelativeTrend"
        },
        "snapshot": {
          "$ref": "common_types.json#/$defs/DataBinding"
        },
        "title": {
          "type": "string",
          "minLength": 1,
          "description": "Plain card title, written by the model. It draws as model text."
        },
        "size": {
          "type": "string",
          "enum": [
            "sm",
            "md",
            "lg"
          ],
          "description": "Requested size."
        },
        "layout": {
          "type": "string",
          "enum": [
            "compact",
            "full"
          ],
          "description": "Requested layout."
        },
        "visibleWhen": {
          "$ref": "#/$defs/VisibleWhen"
        }
      },
      "required": [
        "component",
        "snapshot"
      ],
      "additionalProperties": false
    },
    "FinancialTrend": {
      "type": "object",
      "description": "Revenue and net income over reporting periods, from a verified snapshot.",
      "metadata": {
        "extensions": {
          "com_aimpact_genui": {
            "hostBound": true,
            "dataProp": "snapshot",
            "evidence": [
              "/periods/*/revenue",
              "/periods/*/parentNetIncome"
            ],
            "citable": true,
            "asOf": "/asOf"
          }
        }
      },
      "properties": {
        "component": {
          "const": "FinancialTrend"
        },
        "snapshot": {
          "$ref": "common_types.json#/$defs/DataBinding"
        },
        "title": {
          "type": "string",
          "minLength": 1,
          "description": "Plain card title, written by the model. It draws as model text."
        },
        "size": {
          "type": "string",
          "enum": [
            "sm",
            "md",
            "lg"
          ],
          "description": "Requested size."
        },
        "layout": {
          "type": "string",
          "enum": [
            "compact",
            "full"
          ],
          "description": "Requested layout."
        },
        "visibleWhen": {
          "$ref": "#/$defs/VisibleWhen"
        }
      },
      "required": [
        "component",
        "snapshot"
      ],
      "additionalProperties": false
    },
    "Shareholding": {
      "type": "object",
      "description": "Disclosed holders and shareholder totals, from a verified snapshot.",
      "metadata": {
        "extensions": {
          "com_aimpact_genui": {
            "hostBound": true,
            "dataProp": "snapshot",
            "evidence": [
              "/holders/*/heldPercent",
              "/holders/*/heldShares",
              "/totalHolders",
              "/freeFloatPercent",
              "/issuedShares",
              "/otherPercent"
            ],
            "citable": true,
            "asOf": "/asOf"
          }
        }
      },
      "properties": {
        "component": {
          "const": "Shareholding"
        },
        "snapshot": {
          "$ref": "common_types.json#/$defs/DataBinding"
        },
        "title": {
          "type": "string",
          "minLength": 1,
          "description": "Plain card title, written by the model. It draws as model text."
        },
        "size": {
          "type": "string",
          "enum": [
            "sm",
            "md",
            "lg"
          ],
          "description": "Requested size."
        },
        "layout": {
          "type": "string",
          "enum": [
            "compact",
            "full"
          ],
          "description": "Requested layout."
        },
        "visibleWhen": {
          "$ref": "#/$defs/VisibleWhen"
        }
      },
      "required": [
        "component",
        "snapshot"
      ],
      "additionalProperties": false
    },
    "PeerComparison": {
      "type": "object",
      "description": "A company compared with its peers on one or more metrics, from a verified snapshot.",
      "metadata": {
        "extensions": {
          "com_aimpact_genui": {
            "hostBound": true,
            "dataProp": "snapshot",
            "evidence": [
              "/values/*/*"
            ],
            "citable": true,
            "asOf": "/asOf"
          }
        }
      },
      "properties": {
        "component": {
          "const": "PeerComparison"
        },
        "snapshot": {
          "$ref": "common_types.json#/$defs/DataBinding"
        },
        "title": {
          "type": "string",
          "minLength": 1,
          "description": "Plain card title, written by the model. It draws as model text."
        },
        "size": {
          "type": "string",
          "enum": [
            "sm",
            "md",
            "lg"
          ],
          "description": "Requested size."
        },
        "layout": {
          "type": "string",
          "enum": [
            "compact",
            "full"
          ],
          "description": "Requested layout."
        },
        "visibleWhen": {
          "$ref": "#/$defs/VisibleWhen"
        }
      },
      "required": [
        "component",
        "snapshot"
      ],
      "additionalProperties": false
    },
    "MetricTable": {
      "type": "object",
      "description": "Dated figures by metric and company, from a verified snapshot.",
      "metadata": {
        "extensions": {
          "com_aimpact_genui": {
            "hostBound": true,
            "dataProp": "snapshot",
            "evidence": [
              "/cells/*/*/value"
            ],
            "citable": true,
            "asOf": "/asOf"
          }
        }
      },
      "properties": {
        "component": {
          "const": "MetricTable"
        },
        "snapshot": {
          "$ref": "common_types.json#/$defs/DataBinding"
        },
        "title": {
          "type": "string",
          "minLength": 1,
          "description": "Plain card title, written by the model. It draws as model text."
        },
        "size": {
          "type": "string",
          "enum": [
            "sm",
            "md",
            "lg"
          ],
          "description": "Requested size."
        },
        "layout": {
          "type": "string",
          "enum": [
            "compact",
            "full"
          ],
          "description": "Requested layout."
        },
        "visibleWhen": {
          "$ref": "#/$defs/VisibleWhen"
        }
      },
      "required": [
        "component",
        "snapshot"
      ],
      "additionalProperties": false
    },
    "EventTimeline": {
      "type": "object",
      "description": "Dated corporate events, newest first, from a verified snapshot.",
      "metadata": {
        "extensions": {
          "com_aimpact_genui": {
            "hostBound": true,
            "dataProp": "snapshot",
            "evidence": [
              "/events/*/title",
              "/events/*/terms"
            ],
            "citable": true,
            "asOf": "/asOf"
          }
        }
      },
      "properties": {
        "component": {
          "const": "EventTimeline"
        },
        "snapshot": {
          "$ref": "common_types.json#/$defs/DataBinding"
        },
        "title": {
          "type": "string",
          "minLength": 1,
          "description": "Plain card title, written by the model. It draws as model text."
        },
        "size": {
          "type": "string",
          "enum": [
            "sm",
            "md",
            "lg"
          ],
          "description": "Requested size."
        },
        "layout": {
          "type": "string",
          "enum": [
            "compact",
            "full"
          ],
          "description": "Requested layout."
        },
        "visibleWhen": {
          "$ref": "#/$defs/VisibleWhen"
        }
      },
      "required": [
        "component",
        "snapshot"
      ],
      "additionalProperties": false
    },
    "ChangeList": {
      "type": "object",
      "description": "Watchlist changes with sparklines, from a verified snapshot.",
      "metadata": {
        "extensions": {
          "com_aimpact_genui": {
            "hostBound": true,
            "dataProp": "snapshot",
            "evidence": [
              "/items/*/changePercent",
              "/items/*/series/*"
            ],
            "citable": true,
            "asOf": "/asOf"
          }
        }
      },
      "properties": {
        "component": {
          "const": "ChangeList"
        },
        "snapshot": {
          "$ref": "common_types.json#/$defs/DataBinding"
        },
        "title": {
          "type": "string",
          "minLength": 1,
          "description": "Plain card title, written by the model. It draws as model text."
        },
        "size": {
          "type": "string",
          "enum": [
            "sm",
            "md",
            "lg"
          ],
          "description": "Requested size."
        },
        "layout": {
          "type": "string",
          "enum": [
            "compact",
            "full"
          ],
          "description": "Requested layout."
        },
        "visibleWhen": {
          "$ref": "#/$defs/VisibleWhen"
        }
      },
      "required": [
        "component",
        "snapshot"
      ],
      "additionalProperties": false
    },
    "KpiStrip": {
      "type": "object",
      "description": "Headline figures with their changes, from a verified snapshot.",
      "metadata": {
        "extensions": {
          "com_aimpact_genui": {
            "hostBound": true,
            "dataProp": "snapshot",
            "evidence": [
              "/items/*/value",
              "/items/*/change/value"
            ],
            "citable": true,
            "asOf": "/asOf"
          }
        }
      },
      "properties": {
        "component": {
          "const": "KpiStrip"
        },
        "snapshot": {
          "$ref": "common_types.json#/$defs/DataBinding"
        },
        "title": {
          "type": "string",
          "minLength": 1,
          "description": "Plain card title, written by the model. It draws as model text."
        },
        "size": {
          "type": "string",
          "enum": [
            "sm",
            "md",
            "lg"
          ],
          "description": "Requested size."
        },
        "layout": {
          "type": "string",
          "enum": [
            "compact",
            "full"
          ],
          "description": "Requested layout."
        },
        "visibleWhen": {
          "$ref": "#/$defs/VisibleWhen"
        }
      },
      "required": [
        "component",
        "snapshot"
      ],
      "additionalProperties": false
    },
    "ValuationSensitivity": {
      "type": "object",
      "description": "A two-way valuation sensitivity grid, from a verified snapshot.",
      "metadata": {
        "extensions": {
          "com_aimpact_genui": {
            "hostBound": true,
            "dataProp": "snapshot",
            "evidence": [
              "/values/*/*",
              "/rows/values/*",
              "/columns/values/*",
              "/reference/value"
            ],
            "citable": true,
            "asOf": "/asOf"
          }
        }
      },
      "properties": {
        "component": {
          "const": "ValuationSensitivity"
        },
        "snapshot": {
          "$ref": "common_types.json#/$defs/DataBinding"
        },
        "title": {
          "type": "string",
          "minLength": 1,
          "description": "Plain card title, written by the model. It draws as model text."
        },
        "size": {
          "type": "string",
          "enum": [
            "sm",
            "md",
            "lg"
          ],
          "description": "Requested size."
        },
        "layout": {
          "type": "string",
          "enum": [
            "compact",
            "full"
          ],
          "description": "Requested layout."
        },
        "visibleWhen": {
          "$ref": "#/$defs/VisibleWhen"
        }
      },
      "required": [
        "component",
        "snapshot"
      ],
      "additionalProperties": false
    },
    "FigureChip": {
      "type": "object",
      "description": "One verified figure on one line: what it is of, its value, its move and its time, from a verified snapshot. It has no card frame or title.",
      "metadata": {
        "extensions": {
          "com_aimpact_genui": {
            "hostBound": true,
            "dataProp": "snapshot",
            "evidence": [
              "/value",
              "/change/value"
            ],
            "citable": true,
            "asOf": "/asOf"
          }
        }
      },
      "properties": {
        "component": {
          "const": "FigureChip"
        },
        "snapshot": {
          "$ref": "common_types.json#/$defs/DataBinding"
        },
        "visibleWhen": {
          "$ref": "#/$defs/VisibleWhen"
        }
      },
      "required": [
        "component",
        "snapshot"
      ],
      "additionalProperties": false
    },
    "SecuritySummary": {
      "type": "object",
      "description": "A security's profile: its name in the reader's language, symbol, exchange, market and currency, from a verified snapshot. It carries no price or other figure.",
      "metadata": {
        "extensions": {
          "com_aimpact_genui": {
            "hostBound": true,
            "dataProp": "snapshot",
            "evidence": [],
            "citable": true,
            "asOf": "/asOf"
          }
        }
      },
      "properties": {
        "component": {
          "const": "SecuritySummary"
        },
        "snapshot": {
          "$ref": "common_types.json#/$defs/DataBinding"
        },
        "title": {
          "type": "string",
          "minLength": 1,
          "description": "Plain card title, written by the model. It draws as model text."
        },
        "size": {
          "type": "string",
          "enum": [
            "sm",
            "md",
            "lg"
          ],
          "description": "Requested size."
        },
        "layout": {
          "type": "string",
          "enum": [
            "compact",
            "full"
          ],
          "description": "Requested layout."
        },
        "visibleWhen": {
          "$ref": "#/$defs/VisibleWhen"
        }
      },
      "required": [
        "component",
        "snapshot"
      ],
      "additionalProperties": false
    },
    "StatementSankey": {
      "type": "object",
      "description": "One period's flows between the lines of a statement, such as revenue into costs and profit, from a verified snapshot.",
      "metadata": {
        "extensions": {
          "com_aimpact_genui": {
            "hostBound": true,
            "dataProp": "snapshot",
            "evidence": [
              "/links/*/value"
            ],
            "citable": true,
            "asOf": "/asOf"
          }
        }
      },
      "properties": {
        "component": {
          "const": "StatementSankey"
        },
        "snapshot": {
          "$ref": "common_types.json#/$defs/DataBinding"
        },
        "title": {
          "type": "string",
          "minLength": 1,
          "description": "Plain card title, written by the model. It draws as model text."
        },
        "size": {
          "type": "string",
          "enum": [
            "sm",
            "md",
            "lg"
          ],
          "description": "Requested size."
        },
        "layout": {
          "type": "string",
          "enum": [
            "compact",
            "full"
          ],
          "description": "Requested layout."
        },
        "visibleWhen": {
          "$ref": "#/$defs/VisibleWhen"
        }
      },
      "required": [
        "component",
        "snapshot"
      ],
      "additionalProperties": false
    },
    "SectorMap": {
      "type": "object",
      "description": "Sectors in rank order, each shaded by its price change and labelled with its net inflow, from a verified snapshot.",
      "metadata": {
        "extensions": {
          "com_aimpact_genui": {
            "hostBound": true,
            "dataProp": "snapshot",
            "evidence": [
              "/sectors/*/changePercent",
              "/sectors/*/netInflow"
            ],
            "citable": true,
            "asOf": "/asOf"
          }
        }
      },
      "properties": {
        "component": {
          "const": "SectorMap"
        },
        "snapshot": {
          "$ref": "common_types.json#/$defs/DataBinding"
        },
        "title": {
          "type": "string",
          "minLength": 1,
          "description": "Plain card title, written by the model. It draws as model text."
        },
        "size": {
          "type": "string",
          "enum": [
            "sm",
            "md",
            "lg"
          ],
          "description": "Requested size."
        },
        "layout": {
          "type": "string",
          "enum": [
            "compact",
            "full"
          ],
          "description": "Requested layout."
        },
        "visibleWhen": {
          "$ref": "#/$defs/VisibleWhen"
        }
      },
      "required": [
        "component",
        "snapshot"
      ],
      "additionalProperties": false
    }
  },
  "functions": {},
  "$defs": {
    "anyComponent": {
      "oneOf": [
        {
          "$ref": "#/components/MetricCompare"
        },
        {
          "$ref": "#/components/StatementChart"
        },
        {
          "$ref": "#/components/PriceChart"
        },
        {
          "$ref": "#/components/PriceTrend"
        },
        {
          "$ref": "#/components/RelativeTrend"
        },
        {
          "$ref": "#/components/FinancialTrend"
        },
        {
          "$ref": "#/components/Shareholding"
        },
        {
          "$ref": "#/components/PeerComparison"
        },
        {
          "$ref": "#/components/MetricTable"
        },
        {
          "$ref": "#/components/EventTimeline"
        },
        {
          "$ref": "#/components/ChangeList"
        },
        {
          "$ref": "#/components/KpiStrip"
        },
        {
          "$ref": "#/components/ValuationSensitivity"
        },
        {
          "$ref": "#/components/FigureChip"
        },
        {
          "$ref": "#/components/SecuritySummary"
        },
        {
          "$ref": "#/components/StatementSankey"
        },
        {
          "$ref": "#/components/SectorMap"
        }
      ],
      "discriminator": {
        "propertyName": "component"
      }
    },
    "anyFunction": {
      "not": {}
    },
    "VisibleWhen": {
      "type": "object",
      "description": "Shows the component only while the FilterBar whose filterId equals `filter` has one of the values in `in`. Copy this schema byte-for-byte into a catalog's $defs.VisibleWhen.",
      "properties": {
        "filter": {
          "type": "string",
          "minLength": 1
        },
        "in": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1
          },
          "minItems": 1
        }
      },
      "required": [
        "filter",
        "in"
      ],
      "additionalProperties": false
    }
  }
};
