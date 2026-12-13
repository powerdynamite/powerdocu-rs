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

## Topic: Greeting

| Property    | Value                                                   |
| ----------- | ------------------------------------------------------- |
| Name        | Greeting                                                |
| Type        | Topic                                                   |
| Topic Kind  | AdaptiveDialog                                          |
| Description | This topic is triggered when the user greets the agent. |

### Trigger

| Property     | Value              |
| ------------ | ------------------ |
| Trigger Type | By agent           |
| Trigger Kind | OnRecognizedIntent |

#### Trigger Phrases

- Good afternoon
- Good morning
- Hello
- Hey
- Hi

### Actions

| Step | Action           | Details                                       |
| ---- | ---------------- | --------------------------------------------- |
| 1    | SendActivity     | Message: [ Hello, how can I help you today? ] |
| 2    | CancelAllDialogs |                                               |

### Topic Flow

[![Topic Flow Diagram](Greeting-detailed.svg)](Greeting-detailed.svg)
