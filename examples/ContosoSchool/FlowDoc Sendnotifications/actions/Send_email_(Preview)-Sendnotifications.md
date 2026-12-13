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

## Send\_email\_(Preview)

| Property   | Value                                                                       |
| ---------- | --------------------------------------------------------------------------- |
| Name       | Send\_email\_(Preview)                                                      |
| Type       | OpenApiConnection                                                           |
| Connection | [Azure Communication Email](https://docs.microsoft.com/connectors/acsemail) |

### Inputs

| Property       | Value                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| -------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| metadata       | <table><tr><td>operationMetadataId</td><td><code>c99a60ad-c4c5-4b81-b7a7-09892f9917a2</code></td></tr></table>                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| host           | <table><tr><td>connectionName</td><td><code>shared_acsemail</code></td></tr><tr><td>operationId</td><td><code>SendEmail</code></td></tr><tr><td>apiId</td><td><code>/providers/Microsoft.PowerApps/apis/shared_acsemail</code></td></tr></table>                                                                                                                                                                                                                                                                                                                                                                          |
| parameters     | <table><tr><td>emailMessage/sender</td><td><code>@parameters(&#39;Azure Communication Services Email (acs_AzureCommunicationServicesEmail)&#39;)</code></td></tr><tr><td>emailMessage/recipients/to</td><td><table><tr><td>email</td><td><code>@triggerBody()[&#39;text_1&#39;]</code></td></tr></table></td></tr><tr><td>emailMessage/content/subject</td><td><code>Notification from Contoso School</code></td></tr><tr><td>emailMessage/content/html</td><td><code>&lt;p&gt;@{triggerBody()[&#39;text_5&#39;]}&lt;/p&gt;</code></td></tr><tr><td>emailMessage/importance</td><td><code>normal</code></td></tr></table> |
| authentication | <code>@parameters(&#39;$authentication&#39;)</code>                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
