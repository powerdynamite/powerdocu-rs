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

## Create\_Completion\_SMS

| Property   | Value                                                                                 |
| ---------- | ------------------------------------------------------------------------------------- |
| Name       | Create\_Completion\_SMS                                                               |
| Type       | OpenApiConnection                                                                     |
| Connection | [Microsoft Dataverse](https://docs.microsoft.com/connectors/commondataserviceforapps) |

### Inputs

| Property       | Value                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| -------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| metadata       | <table><tr><td>operationMetadataId</td><td><code>d8c802a4-1d1b-4749-9b38-a9ddbe5b77cb</code></td></tr><tr><td>flowSystemMetadata</td><td><table><tr><td>portalOperationApiDisplayNameOverride</td><td><code>AI Builder</code></td></tr><tr><td>portalOperationApiTierOverride</td><td><code>Standard</code></td></tr><tr><td>portalOperationBrandColorOverride</td><td><code>#0A76C4</code></td></tr><tr><td>portalOperationGroup</td><td><code>aibuilder</code></td></tr><tr><td>portalOperationIconOverride</td><td><code>https://content.powerapps.com/resource/makerx/static/pauto/images/designeroperations/aiBuilderNew.51dbdb6b.png</code></td></tr><tr><td>portalOperationId</td><td><code>aibuilderpredict_gptpromptengineering</code></td></tr></table></td></tr></table> |
| host           | <table><tr><td>connectionName</td><td><code>shared_commondataserviceforapps</code></td></tr><tr><td>operationId</td><td><code>aibuilderpredict_gptpromptengineering</code></td></tr><tr><td>apiId</td><td><code>/providers/Microsoft.PowerApps/apis/shared_commondataserviceforapps</code></td></tr></table>                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| parameters     | <table><tr><td>item/requestv2/prompt</td><td><code>@concat(outputs(&#39;SMS&#39;),outputs(&#39;Compose_Description&#39;))</code></td></tr><tr><td>item/requestv2/parameters</td><td><pre><code>{<br>  &quot;best_of&quot;: 1,<br>  &quot;frequency_penalty&quot;: 0,<br>  &quot;max_tokens&quot;: 500,<br>  &quot;presence_penalty&quot;: 0,<br>  &quot;temperature&quot;: 0.5,<br>  &quot;top_p&quot;: 0.5<br>}</code></pre></td></tr></table>                                                                                                                                                                                                                                                                                                                                     |
| authentication | <code>@parameters(&#39;$authentication&#39;)</code>                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |

### Next Action(s) Conditions

| Next Action                                                                    |
| ------------------------------------------------------------------------------ |
| [Set\_variable\_SMSText \[Succeeded\]](Set_variable_SMSText-CreateTemplate.md) |
