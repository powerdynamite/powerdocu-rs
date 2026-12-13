# Agent - VARify Bot

| Property                   | Value                                                                               |
| -------------------------- | ----------------------------------------------------------------------------------- |
| Agent Name                 | VARify Bot                                                                          |
| Agent Logo                 | ![Agent Logo](agentlogo-VARify-Bot.png)                                             |
| Documentation generated at | Sunday, December 13, 2026 9:03 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |

- [Solution](../../solution-VARify.md)
- [Overview](../index-VARify-Bot.md)
- [Knowledge](../knowledge-VARify-Bot.md)
- [Tools](../tools-VARify-Bot.md)
- [Entities](../entities-VARify-Bot.md)
- [Variables](../variables-VARify-Bot.md)
- [Agents](../agents-VARify-Bot.md)
- [Topics](../topics-VARify-Bot.md)
- [Channels](../channels-VARify-Bot.md)
- [Settings](../settings-VARify-Bot.md)

## Topic: On Error

| Property    | Value                                                                                                                                  |
| ----------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| Name        | On Error                                                                                                                               |
| Type        | Topic                                                                                                                                  |
| Topic Kind  | AdaptiveDialog                                                                                                                         |
| Description | This system topic triggers when the agent encounters an error. When using the test chat pane, the full error description is displayed. |

### Trigger

| Property     | Value    |
| ------------ | -------- |
| Trigger Type | On Error |
| Trigger Kind | OnError  |

### Variables

| Variable               | Scope | Usage                                           |
| ---------------------- | ----- | ----------------------------------------------- |
| init:Topic.CurrentTime | Topic | SetVariable (setVariable\_timestamp) \[Step 1\] |

### Actions

| Step | Action                                           | Details                                                                                                                                                           |
| ---- | ------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1    | SetVariable                                      | Variable: init:Topic.CurrentTime, Value: =Text(Now(), DateTimeFormat.UTC)                                                                                         |
| 2    | ConditionGroup                                   |                                                                                                                                                                   |
|      |   *→ If: =System.Conversation.InTestMode = true* |                                                                                                                                                                   |
| 2.1  |     SendActivity                                 | Message: Error Message: {System.Error.Message}<br>Error Code: {System.Error.Code}<br>Conversation Id: {System.Conversation.Id}<br>Time (UTC): {Topic.CurrentTime} |
| 3    | LogCustomTelemetryEvent                          |                                                                                                                                                                   |
| 4    | CancelAllDialogs                                 |                                                                                                                                                                   |

### Topic Flow

[![Topic Flow Diagram](OnError-detailed.svg)](OnError-detailed.svg)
