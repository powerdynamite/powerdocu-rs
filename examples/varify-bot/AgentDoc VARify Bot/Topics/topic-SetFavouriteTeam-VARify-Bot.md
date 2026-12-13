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

## Topic: Set Favourite Team

| Property   | Value              |
| ---------- | ------------------ |
| Name       | Set Favourite Team |
| Type       | Topic              |
| Topic Kind | AdaptiveDialog     |

### Trigger

| Property     | Value              |
| ------------ | ------------------ |
| Trigger Type | By agent           |
| Trigger Kind | OnRecognizedIntent |

### Variables

| Variable                    | Scope | Usage                                                |
| --------------------------- | ----- | ---------------------------------------------------- |
| init:Topic.varFavouriteTeam | Topic | Question response                                    |
| Topic.Response              | Topic | Output binding (invokeFlowAction\_15Rb3E) \[Step 2\] |

### Actions

| Step | Action           | Details                                                                                                              |
| ---- | ---------------- | -------------------------------------------------------------------------------------------------------------------- |
| 1    | Question         | Response Variable: init:Topic.varFavouriteTeam                                                                       |
| 2    | InvokeFlowAction | Input: text: =Topic.varFavouriteTeam, Input: text_1: =System.User.DisplayName, Output: response: Topic.Response      |
| 3    | SendActivity     | Message: {Topic.Response}<br><br>I can provide you with team information and details of their last and next fixture. |

### Topic Flow

[![Topic Flow Diagram](SetFavouriteTeam-detailed.svg)](SetFavouriteTeam-detailed.svg)
