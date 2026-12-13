# Flow Documentation - VARify\_Introduction

| Flow Name                  | VARify\_Introduction                                                                |
| -------------------------- | ----------------------------------------------------------------------------------- |
| Flow Name                  | VARify\_Introduction                                                                |
| Flow ID                    | 0E0DD588-BA10-F011-9989-6045BD0E2FC6                                                |
| Flow Type                  | Cloud Flow                                                                          |
| Documentation generated at | Sunday, December 13, 2026 9:03 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |
| Number of Variables        | 1                                                                                   |
| Number of Actions          | 10                                                                                  |

- [Solution](../../solution-VARify.md)
- [Overview](../index-VARify_Introduction.md)
- [Connection References](../connections-VARify_Introduction.md)
- [Variables](../variables-VARify_Introduction.md)
- [Triggers & Actions](../triggersactions-VARify_Introduction.md)

## Check\_if\_user\_has\_favourite\_team\_set

| Property   | Value                                                                                 |
| ---------- | ------------------------------------------------------------------------------------- |
| Name       | Check\_if\_user\_has\_favourite\_team\_set                                            |
| Type       | OpenApiConnection                                                                     |
| Connection | [Microsoft Dataverse](https://docs.microsoft.com/connectors/commondataserviceforapps) |

### Inputs

| Property       | Value                                                                                                                                                                                                                                                                              |
| -------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| metadata       | <table><tr><td>operationMetadataId</td><td><code>18280508-2fb6-4bad-8ef3-05dfa6648b28</code></td></tr></table>                                                                                                                                                                     |
| parameters     | <table><tr><td>entityName</td><td><code>ba_favouriteteams</code></td></tr><tr><td>$filter</td><td><code>ba_user eq &#39;@{triggerBody()[&#39;text_1&#39;]}&#39;</code></td></tr><tr><td>$top</td><td><code>1</code></td></tr></table>                                              |
| host           | <table><tr><td>connectionName</td><td><code>shared_commondataserviceforapps</code></td></tr><tr><td>operationId</td><td><code>ListRecords</code></td></tr><tr><td>apiId</td><td><code>/providers/Microsoft.PowerApps/apis/shared_commondataserviceforapps</code></td></tr></table> |
| authentication | <code>@parameters(&#39;$authentication&#39;)</code>                                                                                                                                                                                                                                |

### Next Action(s) Conditions

| Next Action                                                 |
| ----------------------------------------------------------- |
| [Condition \[Succeeded\]](Condition-VARify_Introduction.md) |
