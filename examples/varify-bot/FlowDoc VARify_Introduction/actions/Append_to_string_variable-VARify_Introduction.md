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

## Append\_to\_string\_variable

| Property | Value                        |
| -------- | ---------------------------- |
| Name     | Append\_to\_string\_variable |
| Type     | AppendToStringVariable       |

### Inputs

| Property | Value                                                                                                                       |
| -------- | --------------------------------------------------------------------------------------------------------------------------- |
| metadata | <table><tr><td>operationMetadataId</td><td><code>886960ce-1aeb-4ea4-987a-a7e21a4b2074</code></td></tr></table>              |
| name     | <code>varFavouriteTeam</code>                                                                                               |
| value    | <code>@first(outputs(&#39;Check_if_user_has_favourite_team_set&#39;)?[&#39;body/value&#39;])?[&#39;ba_teamname&#39;]</code> |

### Next Action(s) Conditions

| Next Action                                             |
| ------------------------------------------------------- |
| [Compose \[Succeeded\]](Compose-VARify_Introduction.md) |
