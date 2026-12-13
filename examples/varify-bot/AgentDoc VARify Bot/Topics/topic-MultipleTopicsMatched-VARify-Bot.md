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

## Topic: Multiple Topics Matched

| Property    | Value                                                                                                                                           |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| Name        | Multiple Topics Matched                                                                                                                         |
| Type        | Topic                                                                                                                                           |
| Topic Kind  | AdaptiveDialog                                                                                                                                  |
| Description | This system topic triggers when the agent matches multiple Topics with the incoming message and needs to clarify which one should be triggered. |

### Trigger

| Property     | Value          |
| ------------ | -------------- |
| Trigger Type | Selection      |
| Trigger Kind | OnSelectIntent |

### Variables

| Variable                         | Scope  | Usage                                        |
| -------------------------------- | ------ | -------------------------------------------- |
| init:Topic.IntentOptions         | Topic  | SetVariable (setVariable\_M6434i) \[Step 1\] |
| System.Recognizer.SelectedIntent | System | Question response                            |

### Actions

| Step | Action                                                          | Details                                                                     |
| ---- | --------------------------------------------------------------- | --------------------------------------------------------------------------- |
| 1    | SetVariable                                                     | Variable: init:Topic.IntentOptions, Value: =System.Recognizer.IntentOptions |
| 2    | SetTextVariable                                                 |                                                                             |
| 3    | EditTable                                                       |                                                                             |
| 4    | Question                                                        | Response Variable: System.Recognizer.SelectedIntent                         |
| 5    | ConditionGroup                                                  |                                                                             |
|      |   *→ If: =System.Recognizer.SelectedIntent.TopicId = "NoTopic"* |                                                                             |
| 5.1  |     ReplaceDialog                                               | Target Topic: Fallback                                                      |

### Topic Flow

[![Topic Flow Diagram](MultipleTopicsMatched-detailed.svg)](MultipleTopicsMatched-detailed.svg)
