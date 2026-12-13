# Flow Documentation - CreateTemplate

| Flow Name                  | CreateTemplate                                                                      |
| -------------------------- | ----------------------------------------------------------------------------------- |
| Flow Name                  | CreateTemplate                                                                      |
| Flow ID                    | FA603440-CAB6-ED11-83FE-000D3A9C5D17                                                |
| Flow Type                  | Cloud Flow                                                                          |
| Documentation generated at | Sunday, December 13, 2026 7:01 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.2.0) |
| Number of Variables        | 2                                                                                   |
| Number of Actions          | 21                                                                                  |

- [Solution](../../solution-ContosoSchool.md)
- [Overview](../index-CreateTemplate.md)
- [Connection References](../connections-CreateTemplate.md)
- [Variables](../variables-CreateTemplate.md)
- [Triggers & Actions](../triggersactions-CreateTemplate.md)

## Set\_variable\_Email\_Both

| Property | Value                      |
| -------- | -------------------------- |
| Name     | Set\_variable\_Email\_Both |
| Type     | SetVariable                |

### Inputs

| Property | Value                                                                                                           |
| -------- | --------------------------------------------------------------------------------------------------------------- |
| name     | <code>EmailText</code>                                                                                          |
| value    | <code>@outputs(&#39;Create_Completion_Email_Both&#39;)?[&#39;body/responsev2/predictionOutput/text&#39;]</code> |
