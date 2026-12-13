# Flow Documentation - VARify\_Introduction

| Flow Name                  | VARify\_Introduction                                                                |
| -------------------------- | ----------------------------------------------------------------------------------- |
| Flow Name                  | VARify\_Introduction                                                                |
| Flow ID                    | 0E0DD588-BA10-F011-9989-6045BD0E2FC6                                                |
| Flow Type                  | Cloud Flow                                                                          |
| Documentation generated at | Sunday, December 13, 2026 9:03 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |
| Number of Variables        | 1                                                                                   |
| Number of Actions          | 10                                                                                  |

- [Solution](../../solution-VARify.md)
- [Overview](../index-VARify_Introduction.md)
- [Connection References](../connections-VARify_Introduction.md)
- [Variables](../variables-VARify_Introduction.md)
- [Triggers & Actions](../triggersactions-VARify_Introduction.md)

## Condition

| Property   | Value                                                                                                                               |
| ---------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| Name       | Condition                                                                                                                           |
| Type       | If                                                                                                                                  |
| Expression | <table><tr><td>greater</td><td>@length(outputs('Check_if_user_has_favourite_team_set')?['body/value'])<br/>0<br/></td></tr></table> |

### Inputs

| Property | Value                                                                                                          |
| -------- | -------------------------------------------------------------------------------------------------------------- |
| metadata | <table><tr><td>operationMetadataId</td><td><code>0c353d6a-885a-49af-b502-75f74d2fb823</code></td></tr></table> |

### Subactions

| Action                                                                           |
| -------------------------------------------------------------------------------- |
| [Respond\_to\_the\_agent](Respond_to_the_agent-VARify_Introduction.md)           |
| [Append\_to\_string\_variable](Append_to_string_variable-VARify_Introduction.md) |
| [Compose](Compose-VARify_Introduction.md)                                        |
| [Compose\_1](Compose_1-VARify_Introduction.md)                                   |

### Elseactions

| Elseactions                                                       |
| ----------------------------------------------------------------- |
| [Compose\_2](Compose_2-VARify_Introduction.md)                    |
| [Respond\_to\_Copilot](Respond_to_Copilot-VARify_Introduction.md) |
