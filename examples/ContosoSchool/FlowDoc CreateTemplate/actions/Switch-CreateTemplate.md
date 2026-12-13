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

## Switch

| Property   | Value                                         |
| ---------- | --------------------------------------------- |
| Name       | Switch                                        |
| Type       | Switch                                        |
| Expression | <code>@triggerBody()[&#39;text_1&#39;]</code> |

### Inputs

| Property | Value                                                                                                          |
| -------- | -------------------------------------------------------------------------------------------------------------- |
| metadata | <table><tr><td>operationMetadataId</td><td><code>5f5d99cd-e491-4907-8cb1-e35267929b1f</code></td></tr></table> |

### Switch Actions

| Case Values | Action                                     |
| ----------- | ------------------------------------------ |
| Email       | [ScopeEmail](ScopeEmail-CreateTemplate.md) |
| SMS         | [ScopeSMS](ScopeSMS-CreateTemplate.md)     |
| default     | [ScopeBoth](ScopeBoth-CreateTemplate.md)   |

### Next Action(s) Conditions

| Next Action                                                   |
| ------------------------------------------------------------- |
| [Compose\_GUID \[Succeeded\]](Compose_GUID-CreateTemplate.md) |
