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

## Email

| Property | Value   |
| -------- | ------- |
| Name     | Email   |
| Type     | Compose |

### Inputs

| Property | Value                                                                                                                                                                   |
| -------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| metadata | <table><tr><td>operationMetadataId</td><td><code>cf54c2ed-3641-41d6-9aba-a557580e3593</code></td></tr></table>                                                          |
| Value    | Pretend you are a school principal. Generate an email message to send the parents. The email should be formatted using HTML and prettified. The email should be about:  |

### Next Action(s) Conditions

| Next Action                                                                          |
| ------------------------------------------------------------------------------------ |
| [Create\_Completion\_Email \[Succeeded\]](Create_Completion_Email-CreateTemplate.md) |
