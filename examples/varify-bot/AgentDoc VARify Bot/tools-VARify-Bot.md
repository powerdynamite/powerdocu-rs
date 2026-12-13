# Agent - VARify Bot

| Property                   | Value                                                                               |
| -------------------------- | ----------------------------------------------------------------------------------- |
| Agent Name                 | VARify Bot                                                                          |
| Agent Logo                 | ![Agent Logo](agentlogo-VARify-Bot.png)                                             |
| Documentation generated at | Sunday, December 13, 2026 9:03 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |

- [Solution](../solution-VARify.md)
- [Overview](index-VARify-Bot.md)
- [Knowledge](knowledge-VARify-Bot.md)
- [Tools](tools-VARify-Bot.md)
- [Entities](entities-VARify-Bot.md)
- [Variables](variables-VARify-Bot.md)
- [Agents](agents-VARify-Bot.md)
- [Topics](topics-VARify-Bot.md)
- [Channels](channels-VARify-Bot.md)
- [Settings](settings-VARify-Bot.md)

## Tools

| Name                 | Type      | Available to | Trigger  | Enabled |
| -------------------- | --------- | ------------ | -------- | ------- |
| Get fixtures         | Connector | VARify Bot   | By agent | On      |
| Get team information | Connector | VARify Bot   | By agent | On      |
| VARify\_Introduction | Flow      | VARify Bot   | By agent | On      |

### Get fixtures

#### Details

| Property             | Value                                                                                                                                |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| Name                 | Get fixtures                                                                                                                         |
| Description          | Retrieve football match fixtures. Supports fetching the last and next fixture of a specific team.<br>                                |
| Type                 | Connector                                                                                                                            |
| Available to         | VARify Bot                                                                                                                           |
| Trigger              | By agent                                                                                                                             |
| Enabled              | On                                                                                                                                   |
| Connection Reference | ba\_vaRifyBot.shared\_api-2dfootball-5fef65ead3619d20b2-5fd08fbdd201909bb3.shared-api-2dfootbal-531c3508-438e-415e-90c3-d0b7267b6cf0 |
| Operation            | getFixtures                                                                                                                          |
| Connection Mode      | Invoker                                                                                                                              |

#### Connector

![Connector Icon](connector-ba_api-2dfootball.png)

| Property       | Value                                                                         |
| -------------- | ----------------------------------------------------------------------------- |
| Display Name   | API-Football                                                                  |
| Description    | REST API for football data including live scores, fixtures, and player stats. |
| Connector Type | Custom                                                                        |
| Brand Color    | \#007ee5                                                                      |

##### OpenAPI Definition

```json
{
  "swagger": "2.0",
  "info": {
    "title": "API-Football",
    "description": "REST API for football data including live scores, fixtures, and player stats.",
    "version": "1.0.0"
  },
  "host": "v3.football.api-sports.io",
  "basePath": "/",
  "schemes": [
    "https"
  ],
  "consumes": [
    "application/json"
  ],
  "produces": [
    "application/json"
  ],
  "paths": {
    "/status": {
      "get": {
        "summary": "Check API status",
        "description": "Returns the API status and server time.",
        "operationId": "getApiStatus",
        "responses": {
          "200": {
            "description": "Successful response",
            "schema": {
              "type": "object"
            }
          }
        }
      }
    },
    "/fixtures": {
      "get": {
        "summary": "Get fixtures",
        "description": "Retrieve football match fixtures. Supports fetching the last and next fixture of a specific team.\n",
        "operationId": "getFixtures",
        "parameters": [
          {
            "name": "league",
            "in": "query",
            "required": true,
            "type": "integer"
          },
          {
            "name": "season",
            "in": "query",
            "required": true,
            "type": "integer"
          },
          {
            "name": "team",
            "in": "query",
            "required": false,
            "type": "integer",
            "description": "The ID of the team to fetch fixtures for."
          },
          {
            "name": "last",
            "in": "query",
            "required": false,
            "type": "integer",
            "description": "The number of past fixtures to retrieve (e.g., 1 for last fixture)."
          },
          {
            "name": "next",
            "in": "query",
            "required": false,
            "type": "integer",
            "description": "The number of upcoming fixtures to retrieve (e.g., 1 for next fixture)."
          }
        ],
        "responses": {
          "200": {
            "description": "Successful response",
            "schema": {
              "type": "object"
            }
          }
        }
      }
    },
    "/teams": {
      "get": {
        "summary": "Get team information",
        "description": "Retrieve details of football teams using either team name or team ID. If multiple teams are found, only the first one is returned initially. If the first team is incorrect, additional teams can be retrieved by iterating through the response.\n",
        "operationId": "getTeams",
        "parameters": [
          {
            "name": "id",
            "in": "query",
            "required": false,
            "type": "integer",
            "description": "The ID of the team."
          },
          {
            "name": "name",
            "in": "query",
            "required": false,
            "type": "string",
            "description": "The name of the team (if ID is not known)."
          }
        ],
        "responses": {
          "200": {
            "description": "Successful response",
            "schema": {
              "type": "object"
            }
          }
        }
      }
    }
  },
  "securityDefinitions": {
    "ApiKeyAuth": {
      "type": "apiKey",
      "in": "header",
      "name": "x-apisports-key"
    }
  },
  "security": [
    {
      "ApiKeyAuth": []
    }
  ]
}
```

##### Connection Parameters

```json
{
  "api_key": {
    "type": "securestring",
    "uiDefinition": {
      "displayName": "API Key",
      "description": "The API Key for this api",
      "tooltip": "Provide your API Key",
      "constraints": {
        "tabIndex": 2,
        "clearText": false,
        "required": "true"
      }
    }
  }
}
```

#### Outputs

| Output name | Type | Description |
| ----------- | ---- | ----------- |
| Response    |      |             |

#### Completion

| Property    | Value |
| ----------- | ----- |
| Output Mode | All   |

### Get team information

#### Details

| Property             | Value                                                                                                                                                                                                                                                 |
| -------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Name                 | Get team information                                                                                                                                                                                                                                  |
| Description          | Retrieve details of football teams using either team name or team ID. If multiple teams are found, only the first one is returned initially. If the first team is incorrect, additional teams can be retrieved by iterating through the response.<br> |
| Type                 | Connector                                                                                                                                                                                                                                             |
| Available to         | VARify Bot                                                                                                                                                                                                                                            |
| Trigger              | By agent                                                                                                                                                                                                                                              |
| Enabled              | On                                                                                                                                                                                                                                                    |
| Connection Reference | ba\_vaRifyBot.shared\_api-2dfootball-5fef65ead3619d20b2-5fd08fbdd201909bb3.shared-api-2dfootbal-531c3508-438e-415e-90c3-d0b7267b6cf0                                                                                                                  |
| Operation            | getTeams                                                                                                                                                                                                                                              |
| Connection Mode      | Invoker                                                                                                                                                                                                                                               |

#### Connector

![Connector Icon](connector-ba_api-2dfootball.png)

| Property       | Value                                                                         |
| -------------- | ----------------------------------------------------------------------------- |
| Display Name   | API-Football                                                                  |
| Description    | REST API for football data including live scores, fixtures, and player stats. |
| Connector Type | Custom                                                                        |
| Brand Color    | \#007ee5                                                                      |

##### OpenAPI Definition

```json
{
  "swagger": "2.0",
  "info": {
    "title": "API-Football",
    "description": "REST API for football data including live scores, fixtures, and player stats.",
    "version": "1.0.0"
  },
  "host": "v3.football.api-sports.io",
  "basePath": "/",
  "schemes": [
    "https"
  ],
  "consumes": [
    "application/json"
  ],
  "produces": [
    "application/json"
  ],
  "paths": {
    "/status": {
      "get": {
        "summary": "Check API status",
        "description": "Returns the API status and server time.",
        "operationId": "getApiStatus",
        "responses": {
          "200": {
            "description": "Successful response",
            "schema": {
              "type": "object"
            }
          }
        }
      }
    },
    "/fixtures": {
      "get": {
        "summary": "Get fixtures",
        "description": "Retrieve football match fixtures. Supports fetching the last and next fixture of a specific team.\n",
        "operationId": "getFixtures",
        "parameters": [
          {
            "name": "league",
            "in": "query",
            "required": true,
            "type": "integer"
          },
          {
            "name": "season",
            "in": "query",
            "required": true,
            "type": "integer"
          },
          {
            "name": "team",
            "in": "query",
            "required": false,
            "type": "integer",
            "description": "The ID of the team to fetch fixtures for."
          },
          {
            "name": "last",
            "in": "query",
            "required": false,
            "type": "integer",
            "description": "The number of past fixtures to retrieve (e.g., 1 for last fixture)."
          },
          {
            "name": "next",
            "in": "query",
            "required": false,
            "type": "integer",
            "description": "The number of upcoming fixtures to retrieve (e.g., 1 for next fixture)."
          }
        ],
        "responses": {
          "200": {
            "description": "Successful response",
            "schema": {
              "type": "object"
            }
          }
        }
      }
    },
    "/teams": {
      "get": {
        "summary": "Get team information",
        "description": "Retrieve details of football teams using either team name or team ID. If multiple teams are found, only the first one is returned initially. If the first team is incorrect, additional teams can be retrieved by iterating through the response.\n",
        "operationId": "getTeams",
        "parameters": [
          {
            "name": "id",
            "in": "query",
            "required": false,
            "type": "integer",
            "description": "The ID of the team."
          },
          {
            "name": "name",
            "in": "query",
            "required": false,
            "type": "string",
            "description": "The name of the team (if ID is not known)."
          }
        ],
        "responses": {
          "200": {
            "description": "Successful response",
            "schema": {
              "type": "object"
            }
          }
        }
      }
    }
  },
  "securityDefinitions": {
    "ApiKeyAuth": {
      "type": "apiKey",
      "in": "header",
      "name": "x-apisports-key"
    }
  },
  "security": [
    {
      "ApiKeyAuth": []
    }
  ]
}
```

##### Connection Parameters

```json
{
  "api_key": {
    "type": "securestring",
    "uiDefinition": {
      "displayName": "API Key",
      "description": "The API Key for this api",
      "tooltip": "Provide your API Key",
      "constraints": {
        "tabIndex": 2,
        "clearText": false,
        "required": "true"
      }
    }
  }
}
```

#### Inputs

| Input name | Fill using               | Type | Description                                |
| ---------- | ------------------------ | ---- | ------------------------------------------ |
| name       | Dynamically fill with AI |      | The name of the team (if ID is not known). |

#### Outputs

| Output name | Type | Description |
| ----------- | ---- | ----------- |
| Response    |      |             |

#### Completion

| Property    | Value |
| ----------- | ----- |
| Output Mode | All   |

### VARify\_Introduction

#### Details

| Property     | Value                                                                                                 |
| ------------ | ----------------------------------------------------------------------------------------------------- |
| Name         | VARify\_Introduction                                                                                  |
| Type         | Flow                                                                                                  |
| Available to | VARify Bot                                                                                            |
| Trigger      | By agent                                                                                              |
| Enabled      | On                                                                                                    |
| Flow ID      | [0e0dd588-ba10-f011-9989-6045bd0e2fc6](../FlowDoc%20VARify_Introduction/index-VARify_Introduction.md) |
| Agent Flow   | [VARify\_Introduction](../FlowDoc%20VARify_Introduction/index-VARify_Introduction.md)                 |

#### Outputs

| Output name | Type | Description |
| ----------- | ---- | ----------- |
| varresponse |      |             |

#### Completion

| Property    | Value |
| ----------- | ----- |
| Output Mode | All   |
