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

## Topic: Fallback

| Property    | Value                                                                                    |
| ----------- | ---------------------------------------------------------------------------------------- |
| Name        | Fallback                                                                                 |
| Type        | Topic                                                                                    |
| Topic Kind  | AdaptiveDialog                                                                           |
| Description | This system topic triggers when the user's utterance does not match any existing topics. |

### Trigger

| Property     | Value           |
| ------------ | --------------- |
| Trigger Type | Unknown topic   |
| Trigger Kind | OnUnknownIntent |

### Actions

| Step | Action                              | Details                                                                         |
| ---- | ----------------------------------- | ------------------------------------------------------------------------------- |
| 1    | ConditionGroup                      |                                                                                 |
|      |   *→ If: =System.FallbackCount < 3* |                                                                                 |
| 1.1  |     SendActivity                    | Message: I'm sorry, I'm not sure how to help with that. Can you try rephrasing? |

### Topic Flow

[![Topic Flow Diagram](Fallback-detailed.svg)](Fallback-detailed.svg)
