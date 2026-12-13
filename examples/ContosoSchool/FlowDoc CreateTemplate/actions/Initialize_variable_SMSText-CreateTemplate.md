# Flow Documentation - CreateTemplate

| Flow Name                  | CreateTemplate                                                                      |
| -------------------------- | ----------------------------------------------------------------------------------- |
| Flow Name                  | CreateTemplate                                                                      |
| Flow ID                    | FA603440-CAB6-ED11-83FE-000D3A9C5D17                                                |
| Flow Type                  | Cloud Flow                                                                          |
| Documentation generated at | Sunday, December 13, 2026 7:23 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.4.0) |
| Number of Variables        | 2                                                                                   |
| Number of Actions          | 21                                                                                  |

- [Solution](../../solution-ContosoSchool.md)
- [Overview](../index-CreateTemplate.md)
- [Connection References](../connections-CreateTemplate.md)
- [Variables](../variables-CreateTemplate.md)
- [Triggers & Actions](../triggersactions-CreateTemplate.md)

## Initialize\_variable\_SMSText

| Property | Value                         |
| -------- | ----------------------------- |
| Name     | Initialize\_variable\_SMSText |
| Type     | InitializeVariable            |

### Inputs

| Property  | Value                                                                                                                |
| --------- | -------------------------------------------------------------------------------------------------------------------- |
| metadata  | <table><tr><td>operationMetadataId</td><td><code>bb35f1db-4032-4374-ad26-1e24daf3ed59</code></td></tr></table>       |
| variables | <table><tr><td>name</td><td><code>SMSText</code></td></tr><tr><td>type</td><td><code>string</code></td></tr></table> |

### Next Action(s) Conditions

| Next Action                                                                 |
| --------------------------------------------------------------------------- |
| [Compose\_Description \[Succeeded\]](Compose_Description-CreateTemplate.md) |
