# Flow Documentation - CreateTemplate

| Flow Name                  | CreateTemplate                                                                      |
| -------------------------- | ----------------------------------------------------------------------------------- |
| Flow Name                  | CreateTemplate                                                                      |
| Flow ID                    | FA603440-CAB6-ED11-83FE-000D3A9C5D17                                                |
| Flow Type                  | Cloud Flow                                                                          |
| Documentation generated at | Sunday, December 13, 2026 8:27 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |
| Number of Variables        | 2                                                                                   |
| Number of Actions          | 21                                                                                  |

- [Solution](../../solution-ContosoSchool.md)
- [Overview](../index-CreateTemplate.md)
- [Connection References](../connections-CreateTemplate.md)
- [Variables](../variables-CreateTemplate.md)
- [Triggers & Actions](../triggersactions-CreateTemplate.md)

## Compose\_Description

| Property | Value                |
| -------- | -------------------- |
| Name     | Compose\_Description |
| Type     | Compose              |

### Inputs

| Property | Value                                                                                                          |
| -------- | -------------------------------------------------------------------------------------------------------------- |
| metadata | <table><tr><td>operationMetadataId</td><td><code>487c6326-317e-438d-a771-343ed45a377f</code></td></tr></table> |
| Value    | @triggerBody()\['text'\]                                                                                       |

### Next Action(s) Conditions

| Next Action                                      |
| ------------------------------------------------ |
| [Switch \[Succeeded\]](Switch-CreateTemplate.md) |
