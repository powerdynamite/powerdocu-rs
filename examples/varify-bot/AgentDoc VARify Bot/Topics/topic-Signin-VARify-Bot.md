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

## Topic: Sign in 

| Property    | Value                                                                                              |
| ----------- | -------------------------------------------------------------------------------------------------- |
| Name        | Sign in                                                                                            |
| Type        | Topic                                                                                              |
| Topic Kind  | AdaptiveDialog                                                                                     |
| Description | This system topic triggers when the agent needs to sign in the user or require the user to sign in |

### Trigger

| Property     | Value      |
| ------------ | ---------- |
| Trigger Type | On Sign In |
| Trigger Kind | OnSignIn   |

### Actions

| Step | Action                                                       | Details                                                           |
| ---- | ------------------------------------------------------------ | ----------------------------------------------------------------- |
| 1    | ConditionGroup                                               |                                                                   |
|      |   *→ If: =System.SignInReason = SignInReason.SignInRequired* |                                                                   |
| 1.1  |     SendActivity                                             | Message: Hello! To be able to help you, I'll need you to sign in. |
| 2    | OAuthInput                                                   |                                                                   |

### Topic Flow

[![Topic Flow Diagram](Signin-detailed.svg)](Signin-detailed.svg)
