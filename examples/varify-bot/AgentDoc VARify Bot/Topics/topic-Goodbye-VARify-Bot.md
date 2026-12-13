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

## Topic: Goodbye

| Property       | Value                                                                                                                                                                                                                                                                                 |
| -------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Name           | Goodbye                                                                                                                                                                                                                                                                               |
| Type           | Topic                                                                                                                                                                                                                                                                                 |
| Topic Kind     | AdaptiveDialog                                                                                                                                                                                                                                                                        |
| Description    | This topic triggers when the user says goodbye. By default, it does not end the conversation. If you would like to end the conversation when the user says goodbye, you can add an "End of Conversation" action to this topic, or redirect to the "End of Conversation" system topic. |
| Start Behavior | CancelOtherTopics                                                                                                                                                                                                                                                                     |

### Trigger

| Property     | Value              |
| ------------ | ------------------ |
| Trigger Type | By agent           |
| Trigger Kind | OnRecognizedIntent |

#### Trigger Phrases

- Bye
- Bye for now
- Bye now
- Good bye
- No thank you. Goodbye.
- See you later

### Variables

| Variable              | Scope | Usage             |
| --------------------- | ----- | ----------------- |
| Topic.EndConversation | Topic | Question response |

### Actions

| Step | Action                                   | Details                                  |
| ---- | ---------------------------------------- | ---------------------------------------- |
| 1    | Question                                 | Response Variable: Topic.EndConversation |
| 2    | ConditionGroup                           |                                          |
|      |   *→ If: =Topic.EndConversation = true*  |                                          |
| 2.1  |     BeginDialog                          | Target Topic: EndofConversation          |
|      |   *→ If: =Topic.EndConversation = false* |                                          |
| 2.2  |     SendActivity                         | Message: Go ahead. I'm listening.        |

### Topic Flow

[![Topic Flow Diagram](Goodbye-detailed.svg)](Goodbye-detailed.svg)
