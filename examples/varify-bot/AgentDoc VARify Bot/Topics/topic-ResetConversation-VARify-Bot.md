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

## Topic: Reset Conversation

| Property       | Value                                         |
| -------------- | --------------------------------------------- |
| Name           | Reset Conversation                            |
| Type           | Topic                                         |
| Topic Kind     | AdaptiveDialog                                |
| Start Behavior | UseLatestPublishedContentAndCancelOtherTopics |

### Trigger

| Property     | Value            |
| ------------ | ---------------- |
| Trigger Type | Redirect         |
| Trigger Kind | OnSystemRedirect |

### Actions

| Step | Action            | Details                            |
| ---- | ----------------- | ---------------------------------- |
| 1    | SendActivity      | Message: What can I help you with? |
| 2    | ClearAllVariables |                                    |
| 3    | CancelAllDialogs  |                                    |

### Topic Flow

[![Topic Flow Diagram](ResetConversation-detailed.svg)](ResetConversation-detailed.svg)
