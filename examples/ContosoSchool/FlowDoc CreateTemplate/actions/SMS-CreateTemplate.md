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

## SMS

| Property | Value   |
| -------- | ------- |
| Name     | SMS     |
| Type     | Compose |

### Inputs

| Property | Value                                                                                                                                 |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| metadata | <table><tr><td>operationMetadataId</td><td><code>7e1bee4a-23e8-48de-858c-7f6a83c5aa24</code></td></tr></table>                        |
| Value    | Pretend you are a school principal. Generate an sms message to send the parents. Maximum 160 characters. The message should be about: |

### Next Action(s) Conditions

| Next Action                                                                      |
| -------------------------------------------------------------------------------- |
| [Create\_Completion\_SMS \[Succeeded\]](Create_Completion_SMS-CreateTemplate.md) |
