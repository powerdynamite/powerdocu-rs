# Agent - VARify Bot

| Property                   | Value                                                                               |
| -------------------------- | ----------------------------------------------------------------------------------- |
| Agent Name                 | VARify Bot                                                                          |
| Agent Logo                 | ![Agent Logo](agentlogo-VARify-Bot.png)                                             |
| Documentation generated at | Sunday, December 13, 2026 9:03 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |

- [Solution](../solution-VARify.md)
- [Overview](index-VARify-Bot.md)
- [Knowledge](knowledge-VARify-Bot.md)
- [Tools](tools-VARify-Bot.md)
- [Entities](entities-VARify-Bot.md)
- [Variables](variables-VARify-Bot.md)
- [Agents](agents-VARify-Bot.md)
- [Topics](topics-VARify-Bot.md)
- [Channels](channels-VARify-Bot.md)
- [Settings](settings-VARify-Bot.md)

## Topics

### Topic Data Flow

Visualization of how topics call each other via BeginDialog/ReplaceDialog, with data passed between them.

[![Topic Data Flow Diagram](topic-dataflow.svg)](topic-dataflow.svg)

 

| Source Topic                                                                | Target Topic                                                        | Call Type     | Data Passed |
| --------------------------------------------------------------------------- | ------------------------------------------------------------------- | ------------- | ----------- |
| [Conversation Start](Topics/topic-ConversationStart-VARify-Bot.md)          | [Favourite Team](Topics/topic-FavouriteTeam-VARify-Bot.md)          | BeginDialog   |             |
| [End of Conversation](Topics/topic-EndofConversation-VARify-Bot.md)         | [Escalate](Topics/topic-Escalate-VARify-Bot.md)                     | BeginDialog   |             |
| [Fallback](Topics/topic-Fallback-VARify-Bot.md)                             | [Escalate](Topics/topic-Escalate-VARify-Bot.md)                     | BeginDialog   |             |
| [Favourite Team](Topics/topic-FavouriteTeam-VARify-Bot.md)                  | [Set Favourite Team](Topics/topic-SetFavouriteTeam-VARify-Bot.md)   | BeginDialog   |             |
| [Goodbye](Topics/topic-Goodbye-VARify-Bot.md)                               | [End of Conversation](Topics/topic-EndofConversation-VARify-Bot.md) | BeginDialog   |             |
| [Multiple Topics Matched](Topics/topic-MultipleTopicsMatched-VARify-Bot.md) | [Fallback](Topics/topic-Fallback-VARify-Bot.md)                     | ReplaceDialog |             |
| [Start Over](Topics/topic-StartOver-VARify-Bot.md)                          | [Reset Conversation](Topics/topic-ResetConversation-VARify-Bot.md)  | BeginDialog   |             |

### Topic List

| Name                                                                        | Type  | Trigger                   | Kind           |
| --------------------------------------------------------------------------- | ----- | ------------------------- | -------------- |
| [Conversation Start](Topics/topic-ConversationStart-VARify-Bot.md)          | Topic | On Conversation Start     | AdaptiveDialog |
| [Conversational boosting](Topics/topic-Search-VARify-Bot.md)                | Topic | Unknown topic             | AdaptiveDialog |
| [End of Conversation](Topics/topic-EndofConversation-VARify-Bot.md)         | Topic | Redirect                  | AdaptiveDialog |
| [Escalate](Topics/topic-Escalate-VARify-Bot.md)                             | Topic | On Talk to Representative | AdaptiveDialog |
| [Fallback](Topics/topic-Fallback-VARify-Bot.md)                             | Topic | Unknown topic             | AdaptiveDialog |
| [Favourite Team](Topics/topic-FavouriteTeam-VARify-Bot.md)                  | Topic | By agent                  | AdaptiveDialog |
| [Goodbye](Topics/topic-Goodbye-VARify-Bot.md)                               | Topic | By agent                  | AdaptiveDialog |
| [Greeting](Topics/topic-Greeting-VARify-Bot.md)                             | Topic | By agent                  | AdaptiveDialog |
| [Multiple Topics Matched](Topics/topic-MultipleTopicsMatched-VARify-Bot.md) | Topic | Selection                 | AdaptiveDialog |
| [On Error](Topics/topic-OnError-VARify-Bot.md)                              | Topic | On Error                  | AdaptiveDialog |
| [Reset Conversation](Topics/topic-ResetConversation-VARify-Bot.md)          | Topic | Redirect                  | AdaptiveDialog |
| [Set Favourite Team](Topics/topic-SetFavouriteTeam-VARify-Bot.md)           | Topic | By agent                  | AdaptiveDialog |
| [Sign in ](Topics/topic-Signin-VARify-Bot.md)                               | Topic | On Sign In                | AdaptiveDialog |
| [Start Over](Topics/topic-StartOver-VARify-Bot.md)                          | Topic | By agent                  | AdaptiveDialog |
| [Thank you](Topics/topic-ThankYou-VARify-Bot.md)                            | Topic | By agent                  | AdaptiveDialog |
