# Flow Documentation - CreateTemplate

| Flow Name                  | CreateTemplate                                                                      |
| -------------------------- | ----------------------------------------------------------------------------------- |
| Flow Name                  | CreateTemplate                                                                      |
| Flow ID                    | FA603440-CAB6-ED11-83FE-000D3A9C5D17                                                |
| Flow Type                  | Cloud Flow                                                                          |
| Documentation generated at | Sunday, December 13, 2026 7:23 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.4.0) |
| Number of Variables        | 2                                                                                   |
| Number of Actions          | 21                                                                                  |

- [Solution](../../solution-ContosoSchool.md)
- [Overview](../index-CreateTemplate.md)
- [Connection References](../connections-CreateTemplate.md)
- [Variables](../variables-CreateTemplate.md)
- [Triggers & Actions](../triggersactions-CreateTemplate.md)

## Trigger

| Property | Value   |
| -------- | ------- |
| Name     | manual  |
| Type     | Request |

### Inputs Details

<table><tr><td>schema</td><td><table><tr><td>type</td><td><code>object</code></td></tr><tr><td>properties</td><td><table><tr><td>text</td><td><table><tr><td>description</td><td><code>Please enter your input</code></td></tr><tr><td>title</td><td><code>Description</code></td></tr><tr><td>type</td><td><code>string</code></td></tr><tr><td>x-ms-content-hint</td><td><code>TEXT</code></td></tr><tr><td>x-ms-dynamically-added</td><td><code>True</code></td></tr></table></td></tr><tr><td>text_1</td><td><table><tr><td>description</td><td><code>Please select the target</code></td></tr><tr><td>enum</td><td>Email<br/>SMS<br/>Both<br/></td></tr><tr><td>title</td><td><code>Input 1</code></td></tr><tr><td>type</td><td><code>string</code></td></tr><tr><td>x-ms-content-hint</td><td><code>TEXT</code></td></tr><tr><td>x-ms-dynamically-added</td><td><code>True</code></td></tr></table></td></tr></table></td></tr><tr><td>required</td><td>text<br/>text_1<br/></td></tr></table></td></tr></table>

### Other Trigger Properties

<table><tr><td>metadata</td><td><table><tr><td>operationMetadataId</td><td><code>cf014538-fa54-4576-83a8-337c31f5c56c</code></td></tr></table></td></tr><tr><td>kind</td><td>PowerAppV2</td></tr></table>
