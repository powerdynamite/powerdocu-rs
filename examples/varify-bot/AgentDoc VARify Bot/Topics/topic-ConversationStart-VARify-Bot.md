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

## Topic: Conversation Start

| Property    | Value                                                                                                                                                                                         |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Name        | Conversation Start                                                                                                                                                                            |
| Type        | Topic                                                                                                                                                                                         |
| Topic Kind  | AdaptiveDialog                                                                                                                                                                                |
| Description | This system topic triggers when the agent receives an Activity indicating the beginning of a new conversation. If you do not want the agent to initiate the conversation, disable this topic. |

### Trigger

| Property     | Value                 |
| ------------ | --------------------- |
| Trigger Type | On Conversation Start |
| Trigger Kind | OnConversationStart   |

### Actions

| Step | Action       | Details                                                                                                                                                                             |
| ---- | ------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1    | SendActivity | Message: [ Hello {System.User.DisplayName}, <br><br>I'm {System.Bot.Name}, a virtual assistant.<br><br>I can provide information related to footbal teams, leagues, and fixtures. ] |
| 2    | BeginDialog  | Target Topic: FavouriteTeam                                                                                                                                                         |

### Topic Flow

[![Topic Flow Diagram](ConversationStart-detailed.svg)](ConversationStart-detailed.svg)
