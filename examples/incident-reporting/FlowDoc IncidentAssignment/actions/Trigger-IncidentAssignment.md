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

## Trigger

| Property  | Value                                           |
| --------- | ----------------------------------------------- |
| Name      | When\_a\_row\_is\_added,\_modified\_or\_deleted |
| Type      | OpenApiConnectionWebhook                        |
| Connector | commondataserviceforapps                        |

### Inputs Details

<table><tr><td>host</td><td><table><tr><td>connectionName</td><td><code>shared_commondataserviceforapps</code></td></tr><tr><td>operationId</td><td><code>SubscribeWebhookTrigger</code></td></tr><tr><td>apiId</td><td><code>/providers/Microsoft.PowerApps/apis/shared_commondataserviceforapps</code></td></tr></table></td></tr><tr><td>parameters</td><td><table><tr><td>subscriptionRequest/message</td><td><code>1</code></td></tr><tr><td>subscriptionRequest/entityname</td><td><code>csa_csincident</code></td></tr><tr><td>subscriptionRequest/scope</td><td><code>4</code></td></tr></table></td></tr><tr><td>authentication</td><td>@parameters('$authentication')</td></tr></table>

### Other Trigger Properties

<table><tr><td>metadata</td><td><table><tr><td>operationMetadataId</td><td><code>457f3b5d-4226-4b77-bf8b-9d1d1ef27496</code></td></tr></table></td></tr></table>
