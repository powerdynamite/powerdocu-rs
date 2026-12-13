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

## Topic: Favourite Team

| Property          | Value                                             |
| ----------------- | ------------------------------------------------- |
| Name              | Favourite Team                                    |
| Type              | Topic                                             |
| Topic Kind        | AdaptiveDialog                                    |
| Model Description | Topic to check if user has saved a favourite team |

### Trigger

| Property     | Value              |
| ------------ | ------------------ |
| Trigger Type | By agent           |
| Trigger Kind | OnRecognizedIntent |

### Variables

| Variable                       | Scope | Usage                                                |
| ------------------------------ | ----- | ---------------------------------------------------- |
| init:Topic.varSetFavouriteTeam | Topic | Question response                                    |
| Topic.varResponse              | Topic | Output binding (invokeFlowAction\_p96yAd) \[Step 1\] |

### Actions

| Step  | Action                                                                                                 | Details                                                                                                                                                        |
| ----- | ------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1     | InvokeFlowAction                                                                                       | Input: text_1: =System.User.DisplayName, Output: varresponse: Topic.varResponse                                                                                |
| 2     | SendActivity                                                                                           | Message: I can see that your favourite team is {Topic.varResponse}.<br><br>I can provide you with team information and details of their last and next fixture. |
| 3     | ConditionGroup                                                                                         |                                                                                                                                                                |
|       |   *→ If: =Topic.varResponse = "I can see that you have not yet selected a favourite team."*            |                                                                                                                                                                |
| 3.1   |     Question                                                                                           | Response Variable: init:Topic.varSetFavouriteTeam                                                                                                              |
| 3.2   |     ConditionGroup                                                                                     |                                                                                                                                                                |
|       |       *→ If: =Topic.varSetFavouriteTeam = 'ba_vaRifyBot.topic.FavouriteTeam.main.question_1G5Gnl'.Yes* |                                                                                                                                                                |
| 3.2.1 |         BeginDialog                                                                                    | Target Topic: SetFavouriteTeam                                                                                                                                 |
| 3.3   |     EndDialog                                                                                          |                                                                                                                                                                |

### Topic Flow

[![Topic Flow Diagram](FavouriteTeam-detailed.svg)](FavouriteTeam-detailed.svg)
