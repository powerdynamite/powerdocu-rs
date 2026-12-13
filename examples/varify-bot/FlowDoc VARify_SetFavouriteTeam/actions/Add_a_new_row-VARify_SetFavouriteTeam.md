# Flow Documentation - VARify\_SetFavouriteTeam

| Flow Name                  | VARify\_SetFavouriteTeam                                                            |
| -------------------------- | ----------------------------------------------------------------------------------- |
| Flow Name                  | VARify\_SetFavouriteTeam                                                            |
| Flow ID                    | B320508C-D212-F011-998A-6045BD0E2FC6                                                |
| Flow Type                  | Cloud Flow                                                                          |
| Documentation generated at | Sunday, December 13, 2026 9:03 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |
| Number of Variables        | 0                                                                                   |
| Number of Actions          | 4                                                                                   |

- [Solution](../../solution-VARify.md)
- [Overview](../index-VARify_SetFavouriteTeam.md)
- [Connection References](../connections-VARify_SetFavouriteTeam.md)
- [Variables](../variables-VARify_SetFavouriteTeam.md)
- [Triggers & Actions](../triggersactions-VARify_SetFavouriteTeam.md)

## Add\_a\_new\_row

| Property   | Value                                                                                 |
| ---------- | ------------------------------------------------------------------------------------- |
| Name       | Add\_a\_new\_row                                                                      |
| Type       | OpenApiConnection                                                                     |
| Connection | [Microsoft Dataverse](https://docs.microsoft.com/connectors/commondataserviceforapps) |

### Inputs

| Property       | Value                                                                                                                                                                                                                                                                               |
| -------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| metadata       | <table><tr><td>operationMetadataId</td><td><code>5dcacaff-c312-4f99-b810-cdab3fe54b65</code></td></tr></table>                                                                                                                                                                      |
| host           | <table><tr><td>connectionName</td><td><code>shared_commondataserviceforapps</code></td></tr><tr><td>operationId</td><td><code>CreateRecord</code></td></tr><tr><td>apiId</td><td><code>/providers/Microsoft.PowerApps/apis/shared_commondataserviceforapps</code></td></tr></table> |
| parameters     | <table><tr><td>entityName</td><td><code>ba_favouriteteams</code></td></tr><tr><td>item/ba_teamname</td><td><code>@triggerBody()[&#39;text&#39;]</code></td></tr><tr><td>item/ba_user</td><td><code>@triggerBody()[&#39;text_1&#39;]</code></td></tr></table>                        |
| authentication | <code>@parameters(&#39;$authentication&#39;)</code>                                                                                                                                                                                                                                 |

### Next Action(s) Conditions

| Next Action                                                 |
| ----------------------------------------------------------- |
| [Compose \[Succeeded\]](Compose-VARify_SetFavouriteTeam.md) |
