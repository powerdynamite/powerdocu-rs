# Flow Documentation - Sendnotifications

| Flow Name                  | Sendnotifications                                                                   |
| -------------------------- | ----------------------------------------------------------------------------------- |
| Flow Name                  | Sendnotifications                                                                   |
| Flow ID                    | D39D3846-CAB6-ED11-83FE-000D3A9C5D17                                                |
| Flow Type                  | Cloud Flow                                                                          |
| Documentation generated at | Sunday, December 13, 2026 7:23 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.4.0) |
| Number of Variables        | 0                                                                                   |
| Number of Actions          | 6                                                                                   |

- [Solution](../../solution-ContosoSchool.md)
- [Overview](../index-Sendnotifications.md)
- [Connection References](../connections-Sendnotifications.md)
- [Variables](../variables-Sendnotifications.md)
- [Triggers & Actions](../triggersactions-Sendnotifications.md)

## Send\_SMS

| Property   | Value                                                                                                   |
| ---------- | ------------------------------------------------------------------------------------------------------- |
| Name       | Send\_SMS                                                                                               |
| Type       | OpenApiConnection                                                                                       |
| Connection | [Azure Communication Services SMS](https://docs.microsoft.com/connectors/azurecommunicationservicessms) |

### Inputs

| Property       | Value                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| -------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| metadata       | <table><tr><td>operationMetadataId</td><td><code>decf6e2e-fe64-4074-8af8-27fbb6e75385</code></td></tr></table>                                                                                                                                                                                                                                                                                                                                                                             |
| host           | <table><tr><td>connectionName</td><td><code>shared_azurecommunicationservicessms</code></td></tr><tr><td>operationId</td><td><code>SendSMSv2</code></td></tr><tr><td>apiId</td><td><code>/providers/Microsoft.PowerApps/apis/shared_azurecommunicationservicessms</code></td></tr></table>                                                                                                                                                                                                 |
| parameters     | <table><tr><td>body/from</td><td><code>@parameters(&#39;Azure Communication Services Phone Number (acs_AzureCommunicationServicesPhoneNumber)&#39;)</code></td></tr><tr><td>body/smsRecipients</td><td><table><tr><td>to</td><td><code>@triggerBody()[&#39;text_2&#39;]</code></td></tr></table></td></tr><tr><td>body/message</td><td><code>@triggerBody()[&#39;text_4&#39;]</code></td></tr><tr><td>body/smsSendOptions/enableDeliveryReport</td><td><code>True</code></td></tr></table> |
| authentication | <code>@parameters(&#39;$authentication&#39;)</code>                                                                                                                                                                                                                                                                                                                                                                                                                                        |
