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

## Topic: Thank you

| Property    | Value                                             |
| ----------- | ------------------------------------------------- |
| Name        | Thank you                                         |
| Type        | Topic                                             |
| Topic Kind  | AdaptiveDialog                                    |
| Description | This topic triggers when the user says thank you. |

### Trigger

| Property     | Value              |
| ------------ | ------------------ |
| Trigger Type | By agent           |
| Trigger Kind | OnRecognizedIntent |

#### Trigger Phrases

- thanks
- thank you
- thanks so much
- ty

### Actions

| Step | Action       | Details                  |
| ---- | ------------ | ------------------------ |
| 1    | SendActivity | Message: You're welcome. |

### Topic Flow

[![Topic Flow Diagram](ThankYou-detailed.svg)](ThankYou-detailed.svg)
