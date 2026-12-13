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

## Compose\_1

| Property | Value      |
| -------- | ---------- |
| Name     | Compose\_1 |
| Type     | Compose    |

### Inputs

| Property | Value                                                                                                          |
| -------- | -------------------------------------------------------------------------------------------------------------- |
| metadata | <table><tr><td>operationMetadataId</td><td><code>cc198ac0-ea38-475c-a2c1-b8895d2ad53b</code></td></tr></table> |
| Value    | @variables('varFavouriteTeam')                                                                                 |

### Next Action(s) Conditions

| Next Action                                                                          |
| ------------------------------------------------------------------------------------ |
| [Respond\_to\_the\_agent \[Succeeded\]](Respond_to_the_agent-VARify_Introduction.md) |
