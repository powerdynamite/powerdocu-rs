# Flow Documentation - CreateTemplate

| Flow Name                  | CreateTemplate                                                                      |
| -------------------------- | ----------------------------------------------------------------------------------- |
| Flow Name                  | CreateTemplate                                                                      |
| Flow ID                    | FA603440-CAB6-ED11-83FE-000D3A9C5D17                                                |
| Flow Type                  | Cloud Flow                                                                          |
| Documentation generated at | Sunday, December 13, 2026 9:03 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |
| Number of Variables        | 2                                                                                   |
| Number of Actions          | 21                                                                                  |

- [Solution](../../solution-ContosoSchool.md)
- [Overview](../index-CreateTemplate.md)
- [Connection References](../connections-CreateTemplate.md)
- [Variables](../variables-CreateTemplate.md)
- [Triggers & Actions](../triggersactions-CreateTemplate.md)

## Initialize\_variable\_EmailText

| Property | Value                           |
| -------- | ------------------------------- |
| Name     | Initialize\_variable\_EmailText |
| Type     | InitializeVariable              |

### Inputs

| Property  | Value                                                                                                                  |
| --------- | ---------------------------------------------------------------------------------------------------------------------- |
| metadata  | <table><tr><td>operationMetadataId</td><td><code>7a4fb6e5-0860-405b-8102-1f0b07d805dd</code></td></tr></table>         |
| variables | <table><tr><td>name</td><td><code>EmailText</code></td></tr><tr><td>type</td><td><code>string</code></td></tr></table> |

### Next Action(s) Conditions

| Next Action                                                                                  |
| -------------------------------------------------------------------------------------------- |
| [Initialize\_variable\_SMSText \[Succeeded\]](Initialize_variable_SMSText-CreateTemplate.md) |
