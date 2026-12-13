# Power App Documentation - Prompt Manager

| Property                   | Value                                                                               |
| -------------------------- | ----------------------------------------------------------------------------------- |
| App Name                   | Prompt Manager                                                                      |
| App Logo                   | ![App Logo](resources/applogo.png)                                                  |
| Documentation generated at | Sunday, December 13, 2026 7:23 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.4.0) |

- [Solution](../solution-PromptManager.md)
- [Overview](index-Prompt-Manager.md)
- [App Details](appdetails-Prompt-Manager.md)
- [Variables](variables-Prompt-Manager.md)
- [DataSources](datasources-Prompt-Manager.md)
- [Resources](resources-Prompt-Manager.md)
- [Controls](controls-Prompt-Manager.md)

### systemuser\_isdisabled

| Property | Value                  |
| -------- | ---------------------- |
| Name     | systemuser\_isdisabled |
| Type     | OptionSetInfo          |

#### DataSource Properties

| Property                   | Value                                                                                                                                                                              |
| -------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DatasetName                | default.cds                                                                                                                                                                        |
| DisplayName                | Status (Users)                                                                                                                                                                     |
| OptionSetInfoNameMapping   | <table><tr><td>OptionSetInfoNameMapping</td><td><table><tr><td>1</td><td><code>Disabled</code></td></tr><tr><td>0</td><td><code>Enabled</code></td></tr></table></td></tr></table> |
| OptionSetIsBooleanValued   | True                                                                                                                                                                               |
| OptionSetIsGlobal          | False                                                                                                                                                                              |
| OptionSetReference         | "OptionSetReferenceItem0": {"OptionSetReferenceEntityName": "Users", "OptionSetReferenceColumnName": "isdisabled"}                                                                 |
| OptionSetTypeKey           | BooleanType                                                                                                                                                                        |
| RelatedColumnInvariantName | isdisabled                                                                                                                                                                         |
| RelatedEntityName          | Users                                                                                                                                                                              |
