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

## SMS\_Both

| Property | Value     |
| -------- | --------- |
| Name     | SMS\_Both |
| Type     | Compose   |

### Inputs

| Property | Value                                                                                                                                 |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| Value    | Pretend you are a school principal. Generate an sms message to send the parents. Maximum 160 characters. The message should be about: |

### Next Action(s) Conditions

| Next Action                                                                                 |
| ------------------------------------------------------------------------------------------- |
| [Create\_Completion\_SMS\_Both \[Succeeded\]](Create_Completion_SMS_Both-CreateTemplate.md) |
