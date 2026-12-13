# Flow Documentation - IncidentAssignment

| Flow Name                  | IncidentAssignment                                                                  |
| -------------------------- | ----------------------------------------------------------------------------------- |
| Flow Name                  | IncidentAssignment                                                                  |
| Flow ID                    | 6E5A9197-E359-EE11-BE6F-000D3A45ED19                                                |
| Flow Type                  | Cloud Flow                                                                          |
| Documentation generated at | Sunday, December 13, 2026 7:23 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.4.0) |
| Number of Variables        | 0                                                                                   |
| Number of Actions          | 7                                                                                   |

- [Solution](../../solution-IncidentReporting.md)
- [Overview](../index-IncidentAssignment.md)
- [Connection References](../connections-IncidentAssignment.md)
- [Variables](../variables-IncidentAssignment.md)
- [Triggers & Actions](../triggersactions-IncidentAssignment.md)

## Switch

| Property   | Value                                                        |
| ---------- | ------------------------------------------------------------ |
| Name       | Switch                                                       |
| Type       | Switch                                                       |
| Expression | <code>@triggerOutputs()?[&#39;body/csa_severity&#39;]</code> |

### Inputs

| Property | Value                                                                                                          |
| -------- | -------------------------------------------------------------------------------------------------------------- |
| metadata | <table><tr><td>operationMetadataId</td><td><code>8dabc048-d2a0-410c-b9c9-68bd18779534</code></td></tr></table> |

### Switch Actions

| Case Values | Action                                                                 |
| ----------- | ---------------------------------------------------------------------- |
| 770250000   | [Update\_Incident](Update_Incident-IncidentAssignment.md)              |
| 770250000   | [Send\_an\_email\_(V2)](Send_an_email_(V2)-IncidentAssignment.md)      |
| 770250001   | [Update\_Incident\_2](Update_Incident_2-IncidentAssignment.md)         |
| 770250001   | [Send\_an\_email\_(V2)\_2](Send_an_email_(V2)_2-IncidentAssignment.md) |
| 770250002   | [Update\_Incident\_3](Update_Incident_3-IncidentAssignment.md)         |
| 770250002   | [Send\_an\_email\_(V2)\_3](Send_an_email_(V2)_3-IncidentAssignment.md) |
