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

## Topic: Start Over

| Property   | Value          |
| ---------- | -------------- |
| Name       | Start Over     |
| Type       | Topic          |
| Topic Kind | AdaptiveDialog |

### Trigger

| Property     | Value              |
| ------------ | ------------------ |
| Trigger Type | By agent           |
| Trigger Kind | OnRecognizedIntent |

#### Trigger Phrases

- let's begin again
- start over
- start again
- restart

### Variables

| Variable           | Scope | Usage             |
| ------------------ | ----- | ----------------- |
| init:Topic.Confirm | Topic | Question response |

### Actions

| Step | Action                          | Details                               |
| ---- | ------------------------------- | ------------------------------------- |
| 1    | Question                        | Response Variable: init:Topic.Confirm |
| 2    | ConditionGroup                  |                                       |
|      |   *→ If: =Topic.Confirm = true* |                                       |
| 2.1  |     BeginDialog                 | Target Topic: ResetConversation       |

### Topic Flow

[![Topic Flow Diagram](StartOver-detailed.svg)](StartOver-detailed.svg)
