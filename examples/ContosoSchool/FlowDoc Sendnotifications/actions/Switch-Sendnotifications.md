# Flow Documentation - Sendnotifications

| Flow Name                  | Sendnotifications                                                                   |
| -------------------------- | ----------------------------------------------------------------------------------- |
| Flow Name                  | Sendnotifications                                                                   |
| Flow ID                    | D39D3846-CAB6-ED11-83FE-000D3A9C5D17                                                |
| Flow Type                  | Cloud Flow                                                                          |
| Documentation generated at | Sunday, December 13, 2026 9:03 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |
| Number of Variables        | 0                                                                                   |
| Number of Actions          | 6                                                                                   |

- [Solution](../../solution-ContosoSchool.md)
- [Overview](../index-Sendnotifications.md)
- [Connection References](../connections-Sendnotifications.md)
- [Variables](../variables-Sendnotifications.md)
- [Triggers & Actions](../triggersactions-Sendnotifications.md)

## Switch

| Property   | Value                                       |
| ---------- | ------------------------------------------- |
| Name       | Switch                                      |
| Type       | Switch                                      |
| Expression | <code>@triggerBody()[&#39;text&#39;]</code> |

### Inputs

| Property | Value                                                                                                          |
| -------- | -------------------------------------------------------------------------------------------------------------- |
| metadata | <table><tr><td>operationMetadataId</td><td><code>2979a85d-549a-44d4-8ea9-1116c05c52ad</code></td></tr></table> |

### Switch Actions

| Case Values | Action                                                              |
| ----------- | ------------------------------------------------------------------- |
| SMS         | [Send\_SMS](Send_SMS-Sendnotifications.md)                          |
| Email       | [Send\_email\_(Preview)](Send_email_(Preview)-Sendnotifications.md) |
| Both        | [Send\_Email\_Both](Send_Email_Both-Sendnotifications.md)           |
| Both        | [Send\_SMS\_Both](Send_SMS_Both-Sendnotifications.md)               |

### Next Action(s) Conditions

| Next Action                                                                                            |
| ------------------------------------------------------------------------------------------------------ |
| [Respond\_to\_a\_PowerApp\_or\_flow \[Succeeded\]](Respond_to_a_PowerApp_or_flow-Sendnotifications.md) |
