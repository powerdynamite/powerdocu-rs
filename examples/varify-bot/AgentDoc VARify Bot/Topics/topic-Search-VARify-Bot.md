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

## Topic: Conversational boosting

| Property    | Value                                             |
| ----------- | ------------------------------------------------- |
| Name        | Conversational boosting                           |
| Type        | Topic                                             |
| Topic Kind  | AdaptiveDialog                                    |
| Description | Create generative answers from knowledge sources. |

### Trigger

| Property     | Value           |
| ------------ | --------------- |
| Trigger Type | Unknown topic   |
| Trigger Kind | OnUnknownIntent |

### Actions

| Step | Action                            | Details |
| ---- | --------------------------------- | ------- |
| 1    | SearchAndSummarizeContent         |         |
| 2    | ConditionGroup                    |         |
|      |   *→ If: =!IsBlank(Topic.Answer)* |         |
| 2.1  |     EndDialog                     |         |

### Topic Flow

[![Topic Flow Diagram](Search-detailed.svg)](Search-detailed.svg)
