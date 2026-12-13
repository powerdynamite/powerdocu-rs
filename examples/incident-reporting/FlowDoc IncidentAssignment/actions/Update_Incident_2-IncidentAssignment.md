# Flow Documentation - IncidentAssignment

| Flow Name                  | IncidentAssignment                                                                  |
| -------------------------- | ----------------------------------------------------------------------------------- |
| Flow Name                  | IncidentAssignment                                                                  |
| Flow ID                    | 6E5A9197-E359-EE11-BE6F-000D3A45ED19                                                |
| Flow Type                  | Cloud Flow                                                                          |
| Documentation generated at | Sunday, December 13, 2026 8:27 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |
| Number of Variables        | 0                                                                                   |
| Number of Actions          | 7                                                                                   |

- [Solution](../../solution-IncidentReporting.md)
- [Overview](../index-IncidentAssignment.md)
- [Connection References](../connections-IncidentAssignment.md)
- [Variables](../variables-IncidentAssignment.md)
- [Triggers & Actions](../triggersactions-IncidentAssignment.md)

## Update\_Incident\_2

| Property   | Value                                                                                 |
| ---------- | ------------------------------------------------------------------------------------- |
| Name       | Update\_Incident\_2                                                                   |
| Type       | OpenApiConnection                                                                     |
| Connection | [Microsoft Dataverse](https://docs.microsoft.com/connectors/commondataserviceforapps) |

### Inputs

| Property       | Value                                                                                                                                                                                                                                                                                                   |
| -------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| metadata       | <table><tr><td>operationMetadataId</td><td><code>a7e63f82-a578-4569-a6fb-9eec3bf6e8a5</code></td></tr></table>                                                                                                                                                                                          |
| host           | <table><tr><td>connectionName</td><td><code>shared_commondataserviceforapps</code></td></tr><tr><td>operationId</td><td><code>UpdateRecord</code></td></tr><tr><td>apiId</td><td><code>/providers/Microsoft.PowerApps/apis/shared_commondataserviceforapps</code></td></tr></table>                     |
| parameters     | <table><tr><td>entityName</td><td><code>csa_csincidents</code></td></tr><tr><td>recordId</td><td><code>@triggerOutputs()?[&#39;body/activityid&#39;]</code></td></tr><tr><td>item/ownerid_csa_csincident@odata.bind</td><td><code>/teams(c2f9d560-e459-ee11-be6f-000d3a45ed19)</code></td></tr></table> |
| authentication | <code>@parameters(&#39;$authentication&#39;)</code>                                                                                                                                                                                                                                                     |
