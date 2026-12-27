/* @ts-self-types="./web-catalog.d.ts" */
// Generated from catalog/web-catalog.json: run `FIN_UI_BLESS=1 cargo test --test spec_package`.
export const WEB_SOURCED_CATALOG = {
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://github.com/aimpact-inc/fin-ui/catalog/web-catalog.json",
  "protocolVersion": "1.0",
  "title": "fin-ui web-sourced finance catalog",
  "description": "Figures a model read on public web pages, each with the words that state it. The Host checks every quote before it binds a snapshot. The drawing always says that the figures are not verified; the model writes only the title and display options.",
  "catalogId": "aimpact-inc/fin-ui/finance-web/v1",
  "components": {
    "WebSourced": {
      "type": "object",
      "description": "Headline figures, a metric table, statement lines or a peer comparison read on public web pages, marked as not verified.",
      "metadata": {
        "extensions": {
          "com_aimpact_genui": {
            "hostBound": true,
            "dataProp": "snapshot",
            "evidence": [
              "/kpiStrip/items/*/value",
              "/kpiStrip/items/*/change/value",
              "/metricTable/cells/*/*/value",
              "/statementChart/periods/*/metrics/*",
              "/peerComparison/values/*/*"
            ],
            "citable": true
          }
        }
      },
      "properties": {
        "component": {
          "const": "WebSourced"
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
          "$ref": "#/components/WebSourced"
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
