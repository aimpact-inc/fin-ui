// Sample web-sourced snapshots, one per view: invented companies, pages and quotes.
export const WEB_FIXTURES: Record<string, any> = {
  "statement": {
    "statementChart": {
      "asOf": "2025-12-31",
      "subject": {
        "code": "HBLH",
        "name": "Harbour Lighthouse Holdings"
      },
      "currency": "CNY",
      "unit": "hundred_million",
      "reportKind": "income_statement",
      "metrics": [
        {
          "id": "revenue",
          "label": "Revenue",
          "kind": "amount"
        },
        {
          "id": "operating_profit",
          "label": "Operating profit",
          "kind": "amount"
        },
        {
          "id": "parent_net_income",
          "label": "Net income to parent",
          "kind": "amount"
        }
      ],
      "periods": [
        {
          "periodEnd": "2025-12-31",
          "periodType": "FY",
          "metrics": {
            "revenue": 7518,
            "operating_profit": -412.5,
            "parent_net_income": 2246
          }
        },
        {
          "periodEnd": "2024-12-31",
          "periodType": "FY",
          "metrics": {
            "revenue": 6602.57,
            "operating_profit": 2080.99,
            "parent_net_income": null
          }
        }
      ]
    },
    "figures": {
      "/statementChart/periods/0/metrics/revenue": {
        "row": "Revenue",
        "digits": "751.8",
        "sign": "positive",
        "scale": {
          "value": "billion",
          "cite": "q2"
        },
        "cite": "q2"
      },
      "/statementChart/periods/0/metrics/operating_profit": {
        "row": "Loss from operations after impairment",
        "digits": "41,250",
        "sign": "negative",
        "scale": {
          "value": "million",
          "cite": "q6"
        },
        "cite": "q4"
      },
      "/statementChart/periods/0/metrics/parent_net_income": {
        "row": "Profit attributable to equity holders of the Company",
        "digits": "224,600",
        "sign": "positive",
        "scale": {
          "value": "million",
          "cite": "q6"
        },
        "cite": "q5"
      },
      "/statementChart/periods/1/metrics/revenue": {
        "row": "Revenue",
        "digits": "660,257",
        "sign": "positive",
        "scale": {
          "value": "million",
          "cite": "q6"
        },
        "cite": "q3"
      },
      "/statementChart/periods/1/metrics/operating_profit": {
        "row": "Profit from operations",
        "digits": "208,099",
        "sign": "positive",
        "scale": {
          "value": "million",
          "cite": "q6"
        },
        "cite": "q7"
      }
    },
    "citations": {
      "/statementChart/asOf": [
        "q1"
      ],
      "/statementChart/currency": [
        "q6"
      ],
      "/statementChart/periods/0/periodEnd": [
        "q1"
      ],
      "/statementChart/periods/1/periodEnd": [
        "q8"
      ]
    },
    "quotes": [
      {
        "id": "q1",
        "sourceId": "s1",
        "text": "Year ended 31 December 2025"
      },
      {
        "id": "q2",
        "sourceId": "s1",
        "text": "Revenue of CNY751.8 billion, up 14%"
      },
      {
        "id": "q3",
        "sourceId": "s1",
        "text": "Revenue 751,766 660,257"
      },
      {
        "id": "q4",
        "sourceId": "s1",
        "text": "Loss from operations after impairment (41,250)"
      },
      {
        "id": "q5",
        "sourceId": "s1",
        "text": "Profit attributable to equity holders of the Company 224,600"
      },
      {
        "id": "q6",
        "sourceId": "s1",
        "text": "(Expressed in CNY millions)"
      },
      {
        "id": "q7",
        "sourceId": "s1",
        "text": "Profit from operations 208,099"
      },
      {
        "id": "q8",
        "sourceId": "s1",
        "text": "Year ended 31 December 2024"
      }
    ],
    "sources": [
      {
        "id": "s1",
        "url": "https://www.hkexnews.hk/listedco/listconews/sehk/2026/0318/annual-results.pdf",
        "site": "HKEXnews",
        "title": "Annual results for the year ended 31 December 2025",
        "publishedAt": "2026-03-18",
        "capturedAt": "2026-12-27T08:15:00Z",
        "textHash": "3f1b7a2c3f1b7a2c3f1b7a2c3f1b7a2c3f1b7a2c3f1b7a2c3f1b7a2c3f1b7a2c"
      }
    ]
  },
  "kpi": {
    "kpiStrip": {
      "asOf": "2025-12-31",
      "subject": {
        "code": "HBLH",
        "name": "Harbour Lighthouse Holdings"
      },
      "currency": "CNY",
      "unit": "hundred_million",
      "items": [
        {
          "id": "revenue",
          "label": "Revenue",
          "kind": "amount",
          "value": 7518,
          "change": {
            "value": 14,
            "unit": "percent",
            "vs": "FY2024"
          }
        },
        {
          "id": "dps",
          "label": "Dividend per share",
          "kind": "per_share",
          "value": 0.3247
        },
        {
          "id": "payout",
          "label": "Payout ratio",
          "kind": "percent",
          "value": null
        }
      ]
    },
    "figures": {
      "/kpiStrip/items/0/value": {
        "row": "Revenue",
        "digits": "751.8",
        "sign": "positive",
        "scale": {
          "value": "billion",
          "cite": "q2"
        },
        "cite": "q2"
      },
      "/kpiStrip/items/0/change/value": {
        "row": "Revenue",
        "digits": "14",
        "sign": "positive",
        "scale": {
          "value": "one",
          "cite": "q2"
        },
        "cite": "q2"
      },
      "/kpiStrip/items/1/value": {
        "row": "末期股息",
        "digits": "32.47",
        "sign": "positive",
        "scale": {
          "value": "hundredth",
          "cite": "q3"
        },
        "cite": "q3"
      }
    },
    "citations": {
      "/kpiStrip/asOf": [
        "q1"
      ],
      "/kpiStrip/currency": [
        "q4"
      ]
    },
    "quotes": [
      {
        "id": "q1",
        "sourceId": "s1",
        "text": "Year ended 31 December 2025"
      },
      {
        "id": "q2",
        "sourceId": "s1",
        "text": "Revenue of CNY751.8 billion, up 14%"
      },
      {
        "id": "q3",
        "sourceId": "s2",
        "text": "末期股息每股人民幣32.47分"
      },
      {
        "id": "q4",
        "sourceId": "s1",
        "text": "(Expressed in CNY millions)"
      }
    ],
    "sources": [
      {
        "id": "s1",
        "url": "https://www.hkexnews.hk/listedco/listconews/sehk/2026/0318/annual-results.pdf",
        "site": "HKEXnews",
        "title": "Annual results for the year ended 31 December 2025",
        "publishedAt": "2026-03-18",
        "capturedAt": "2026-12-27T08:15:00Z",
        "textHash": "3f1b7a2c3f1b7a2c3f1b7a2c3f1b7a2c3f1b7a2c3f1b7a2c3f1b7a2c3f1b7a2c"
      },
      {
        "id": "s2",
        "url": "https://news.example.com/markets/harbour-lighthouse-2025",
        "site": "Example Finance",
        "title": "Harbour Lighthouse lifts payout",
        "publishedAt": null,
        "capturedAt": "2026-12-28T01:40:12Z",
        "textHash": "c2a7b1f3c2a7b1f3c2a7b1f3c2a7b1f3c2a7b1f3c2a7b1f3c2a7b1f3c2a7b1f3"
      }
    ]
  },
  "table": {
    "metricTable": {
      "asOf": "2025-12-31",
      "unit": "million",
      "metrics": [
        {
          "id": "revenue",
          "label": "Revenue",
          "kind": "amount"
        },
        {
          "id": "roe",
          "label": "Return on equity",
          "kind": "percent"
        }
      ],
      "companies": [
        {
          "code": "HBLH",
          "name": "Harbour Lighthouse Holdings",
          "currency": "CNY"
        },
        {
          "code": "KWNE",
          "name": "Kowloon Neon",
          "currency": "HKD"
        }
      ],
      "cells": {
        "revenue": {
          "HBLH": {
            "value": 751800,
            "asOf": "2025-12-31"
          },
          "KWNE": {
            "value": 22650,
            "asOf": "2025-06-30"
          }
        },
        "roe": {
          "HBLH": {
            "value": 21.4,
            "asOf": "2025-12-31"
          },
          "KWNE": null
        }
      }
    },
    "figures": {
      "/metricTable/cells/revenue/HBLH/value": {
        "row": "Revenue",
        "digits": "751.8",
        "sign": "positive",
        "scale": {
          "value": "billion",
          "cite": "q2"
        },
        "cite": "q2"
      },
      "/metricTable/cells/revenue/KWNE/value": {
        "row": "Turnover",
        "digits": "22.65",
        "sign": "positive",
        "scale": {
          "value": "billion",
          "cite": "q3"
        },
        "cite": "q3"
      },
      "/metricTable/cells/roe/HBLH/value": {
        "row": "ROE",
        "digits": "21.4",
        "sign": "positive",
        "scale": {
          "value": "one",
          "cite": "q5"
        },
        "cite": "q5"
      }
    },
    "citations": {
      "/metricTable/asOf": [
        "q1"
      ],
      "/metricTable/companies/0/currency": [
        "q4"
      ],
      "/metricTable/companies/1/currency": [
        "q3"
      ],
      "/metricTable/cells/revenue/HBLH/asOf": [
        "q1"
      ],
      "/metricTable/cells/revenue/KWNE/asOf": [
        "q3"
      ],
      "/metricTable/cells/roe/HBLH/asOf": [
        "q1"
      ]
    },
    "quotes": [
      {
        "id": "q1",
        "sourceId": "s1",
        "text": "Year ended 31 December 2025"
      },
      {
        "id": "q2",
        "sourceId": "s1",
        "text": "Revenue of CNY751.8 billion, up 14%"
      },
      {
        "id": "q3",
        "sourceId": "s2",
        "text": "Turnover for the year to 30 June 2025 was HK$22.65 billion"
      },
      {
        "id": "q4",
        "sourceId": "s1",
        "text": "(Expressed in CNY millions)"
      },
      {
        "id": "q5",
        "sourceId": "s1",
        "text": "ROE 21.4%"
      }
    ],
    "sources": [
      {
        "id": "s1",
        "url": "https://www.hkexnews.hk/listedco/listconews/sehk/2026/0318/annual-results.pdf",
        "site": "HKEXnews",
        "title": "Annual results for the year ended 31 December 2025",
        "publishedAt": "2026-03-18",
        "capturedAt": "2026-12-27T08:15:00Z",
        "textHash": "3f1b7a2c3f1b7a2c3f1b7a2c3f1b7a2c3f1b7a2c3f1b7a2c3f1b7a2c3f1b7a2c"
      },
      {
        "id": "s2",
        "url": "https://news.example.com/markets/harbour-lighthouse-2025",
        "site": "Example Finance",
        "title": "Harbour Lighthouse lifts payout",
        "publishedAt": null,
        "capturedAt": "2026-12-28T01:40:12Z",
        "textHash": "c2a7b1f3c2a7b1f3c2a7b1f3c2a7b1f3c2a7b1f3c2a7b1f3c2a7b1f3c2a7b1f3"
      }
    ]
  },
  "peers": {
    "peerComparison": {
      "asOf": "2025-12-31",
      "subject": "HBLH",
      "metrics": [
        {
          "id": "roe",
          "label": "Return on equity",
          "kind": "percent"
        },
        {
          "id": "eps",
          "label": "Earnings per share",
          "kind": "per_share"
        }
      ],
      "companies": [
        {
          "code": "HBLH",
          "name": "Harbour Lighthouse Holdings",
          "currency": "HKD"
        },
        {
          "code": "KWNE",
          "name": "Kowloon Neon",
          "currency": "HKD"
        }
      ],
      "values": {
        "roe": {
          "HBLH": 21.4,
          "KWNE": 9.8
        },
        "eps": {
          "HBLH": 2.31,
          "KWNE": null
        }
      }
    },
    "figures": {
      "/peerComparison/values/roe/HBLH": {
        "row": "ROE",
        "digits": "21.4",
        "sign": "positive",
        "scale": {
          "value": "one",
          "cite": "q5"
        },
        "cite": "q5"
      },
      "/peerComparison/values/roe/KWNE": {
        "row": "Return on equity",
        "digits": "9.8",
        "sign": "positive",
        "scale": {
          "value": "one",
          "cite": "q6"
        },
        "cite": "q6"
      },
      "/peerComparison/values/eps/HBLH": {
        "row": "Basic earnings per share",
        "digits": "231",
        "sign": "positive",
        "scale": {
          "value": "hundredth",
          "cite": "q7"
        },
        "cite": "q7"
      }
    },
    "citations": {
      "/peerComparison/asOf": [
        "q1",
        "q8"
      ],
      "/peerComparison/companies/0/currency": [
        "q7"
      ],
      "/peerComparison/companies/1/currency": [
        "q6"
      ]
    },
    "quotes": [
      {
        "id": "q1",
        "sourceId": "s1",
        "text": "Year ended 31 December 2025"
      },
      {
        "id": "q5",
        "sourceId": "s1",
        "text": "ROE 21.4%"
      },
      {
        "id": "q6",
        "sourceId": "s2",
        "text": "Return on equity 9.8% (figures in HK$)"
      },
      {
        "id": "q7",
        "sourceId": "s1",
        "text": "Basic earnings per share 231 HK cents"
      },
      {
        "id": "q8",
        "sourceId": "s2",
        "text": "for the year to 31 December 2025"
      }
    ],
    "sources": [
      {
        "id": "s1",
        "url": "https://www.hkexnews.hk/listedco/listconews/sehk/2026/0318/annual-results.pdf",
        "site": "HKEXnews",
        "title": "Annual results for the year ended 31 December 2025",
        "publishedAt": "2026-03-18",
        "capturedAt": "2026-12-27T08:15:00Z",
        "textHash": "3f1b7a2c3f1b7a2c3f1b7a2c3f1b7a2c3f1b7a2c3f1b7a2c3f1b7a2c3f1b7a2c"
      },
      {
        "id": "s2",
        "url": "https://news.example.com/markets/harbour-lighthouse-2025",
        "site": "Example Finance",
        "title": "Harbour Lighthouse lifts payout",
        "publishedAt": null,
        "capturedAt": "2026-12-28T01:40:12Z",
        "textHash": "c2a7b1f3c2a7b1f3c2a7b1f3c2a7b1f3c2a7b1f3c2a7b1f3c2a7b1f3c2a7b1f3"
      }
    ]
  }
};
