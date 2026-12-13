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

## Trigger

| Property | Value   |
| -------- | ------- |
| Name     | manual  |
| Type     | Request |

### Inputs Details

<table><tr><td>schema</td><td><table><tr><td>type</td><td><code>object</code></td></tr><tr><td>properties</td><td><table><tr><td>text</td><td><table><tr><td>description</td><td><code>Please enter your input</code></td></tr><tr><td>enum</td><td>Email<br/>SMS<br/>Both<br/></td></tr><tr><td>title</td><td><code>Channel</code></td></tr><tr><td>type</td><td><code>string</code></td></tr><tr><td>x-ms-content-hint</td><td><code>TEXT</code></td></tr><tr><td>x-ms-dynamically-added</td><td><code>True</code></td></tr></table></td></tr><tr><td>text_1</td><td><table><tr><td>description</td><td><code>Please enter your input</code></td></tr><tr><td>title</td><td><code>Email</code></td></tr><tr><td>type</td><td><code>string</code></td></tr><tr><td>x-ms-content-hint</td><td><code>TEXT</code></td></tr><tr><td>x-ms-dynamically-added</td><td><code>True</code></td></tr></table></td></tr><tr><td>text_2</td><td><table><tr><td>description</td><td><code>Please enter your input</code></td></tr><tr><td>title</td><td><code>SMS</code></td></tr><tr><td>type</td><td><code>string</code></td></tr><tr><td>x-ms-content-hint</td><td><code>TEXT</code></td></tr><tr><td>x-ms-dynamically-added</td><td><code>True</code></td></tr></table></td></tr><tr><td>text_4</td><td><table><tr><td>description</td><td><code>Please enter your input</code></td></tr><tr><td>title</td><td><code>SMS Content</code></td></tr><tr><td>type</td><td><code>string</code></td></tr><tr><td>x-ms-content-hint</td><td><code>TEXT</code></td></tr><tr><td>x-ms-dynamically-added</td><td><code>True</code></td></tr></table></td></tr><tr><td>text_5</td><td><table><tr><td>description</td><td><code>Please enter your input</code></td></tr><tr><td>title</td><td><code>Email Content</code></td></tr><tr><td>type</td><td><code>string</code></td></tr><tr><td>x-ms-content-hint</td><td><code>TEXT</code></td></tr><tr><td>x-ms-dynamically-added</td><td><code>True</code></td></tr></table></td></tr></table></td></tr><tr><td>required</td><td>text_1<br/>text_2<br/>text_4<br/>text_5<br/>text<br/></td></tr></table></td></tr></table>

### Other Trigger Properties

<table><tr><td>metadata</td><td><table><tr><td>operationMetadataId</td><td><code>7fb669d8-77a6-42a8-90de-5e1e3de43ea9</code></td></tr></table></td></tr><tr><td>kind</td><td>PowerAppV2</td></tr></table>
