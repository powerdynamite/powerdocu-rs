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

## Topic: End of Conversation

| Property       | Value                                                                                                                              |
| -------------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| Name           | End of Conversation                                                                                                                |
| Type           | Topic                                                                                                                              |
| Topic Kind     | AdaptiveDialog                                                                                                                     |
| Description    | This system topic is only triggered by a redirect action,<br>and guides the user through rating their conversation with the agent. |
| Start Behavior | CancelOtherTopics                                                                                                                  |

### Trigger

| Property     | Value            |
| ------------ | ---------------- |
| Trigger Type | Redirect         |
| Trigger Kind | OnSystemRedirect |

### Variables

| Variable                  | Scope | Usage             |
| ------------------------- | ----- | ----------------- |
| init:Topic.Continue       | Topic | Question response |
| init:Topic.SurveyResponse | Topic | Question response |
| init:Topic.TryAgain       | Topic | Question response |

### Actions

| Step  | Action                                 | Details                                      |
| ----- | -------------------------------------- | -------------------------------------------- |
| 1     | Question                               | Response Variable: init:Topic.SurveyResponse |
| 2     | ConditionGroup                         |                                              |
|       |   *→ If: =Topic.SurveyResponse = true* |                                              |
| 2.1   |     CSATQuestion                       |                                              |
| 2.2   |     SendActivity                       | Message: Thanks for your feedback.           |
| 2.3   |     Question                           | Response Variable: init:Topic.Continue       |
| 2.4   |     ConditionGroup                     |                                              |
|       |       *→ If: =Topic.Continue = true*   |                                              |
| 2.4.1 |         SendActivity                   | Message: Go ahead. I'm listening.            |

### Topic Flow

[![Topic Flow Diagram](EndofConversation-detailed.svg)](EndofConversation-detailed.svg)
