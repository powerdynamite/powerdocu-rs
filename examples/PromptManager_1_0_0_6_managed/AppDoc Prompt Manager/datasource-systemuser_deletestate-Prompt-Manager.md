# Power App Documentation - Prompt Manager

| Property                   | Value                                                                               |
| -------------------------- | ----------------------------------------------------------------------------------- |
| App Name                   | Prompt Manager                                                                      |
| App Logo                   | ![App Logo](resources/applogo.png)                                                  |
| Documentation generated at | Sunday, December 13, 2026 9:03 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |

- [Solution](../solution-PromptManager.md)
- [Overview](index-Prompt-Manager.md)
- [App Details](appdetails-Prompt-Manager.md)
- [Variables](variables-Prompt-Manager.md)
- [DataSources](datasources-Prompt-Manager.md)
- [Resources](resources-Prompt-Manager.md)
- [Controls](controls-Prompt-Manager.md)

### systemuser\_deletestate

| Property | Value                   |
| -------- | ----------------------- |
| Name     | systemuser\_deletestate |
| Type     | OptionSetInfo           |

#### DataSource Properties

| Property                   | Value                                                                                                                                                                                      |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| DatasetName                | default.cds                                                                                                                                                                                |
| DisplayName                | Deleted State (Users)                                                                                                                                                                      |
| OptionSetInfoNameMapping   | <table><tr><td>OptionSetInfoNameMapping</td><td><table><tr><td>1</td><td><code>Soft deleted</code></td></tr><tr><td>0</td><td><code>Not deleted</code></td></tr></table></td></tr></table> |
| OptionSetIsBooleanValued   | False                                                                                                                                                                                      |
| OptionSetIsGlobal          | False                                                                                                                                                                                      |
| OptionSetReference         | "OptionSetReferenceItem0": {"OptionSetReferenceEntityName": "Users", "OptionSetReferenceColumnName": "deletedstate"}                                                                       |
| OptionSetTypeKey           | PicklistType                                                                                                                                                                               |
| RelatedColumnInvariantName | deletedstate                                                                                                                                                                               |
| RelatedEntityName          | Users                                                                                                                                                                                      |
