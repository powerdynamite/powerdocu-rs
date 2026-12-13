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

## Respond\_to\_the\_agent

| Property | Value                   |
| -------- | ----------------------- |
| Name     | Respond\_to\_the\_agent |
| Type     | Response                |

### Inputs

| Property   | Value                                                                                                                                                                                                                                                                                                                                                  |
| ---------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| metadata   | <table><tr><td>operationMetadataId</td><td><code>81c94f73-dd52-465c-ad3b-a4686da63cc3</code></td></tr></table>                                                                                                                                                                                                                                         |
| kind       | <code>Skills</code>                                                                                                                                                                                                                                                                                                                                    |
| statusCode | <code>200</code>                                                                                                                                                                                                                                                                                                                                       |
| body       | <table><tr><td>varresponse</td><td><code>@{outputs(&#39;Compose_1&#39;)}</code></td></tr></table>                                                                                                                                                                                                                                                      |
| schema     | <table><tr><td>type</td><td><code>object</code></td></tr><tr><td>properties</td><td><table><tr><td>varresponse</td><td><table><tr><td>title</td><td><code>varResponse</code></td></tr><tr><td>type</td><td><code>string</code></td></tr><tr><td>x-ms-dynamically-added</td><td><code>True</code></td></tr></table></td></tr></table></td></tr></table> |
