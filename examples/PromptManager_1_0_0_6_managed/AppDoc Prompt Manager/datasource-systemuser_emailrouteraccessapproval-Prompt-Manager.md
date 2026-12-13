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

### systemuser\_emailrouteraccessapproval

| Property | Value                                 |
| -------- | ------------------------------------- |
| Name     | systemuser\_emailrouteraccessapproval |
| Type     | OptionSetInfo                         |

#### DataSource Properties

| Property                   | Value                                                                                                                                                                                                                                                                                      |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| DatasetName                | default.cds                                                                                                                                                                                                                                                                                |
| DisplayName                | Primary Email Status (Users)                                                                                                                                                                                                                                                               |
| OptionSetInfoNameMapping   | <table><tr><td>OptionSetInfoNameMapping</td><td><table><tr><td>2</td><td><code>Pending Approval</code></td></tr><tr><td>1</td><td><code>Approved</code></td></tr><tr><td>3</td><td><code>Rejected</code></td></tr><tr><td>0</td><td><code>Empty</code></td></tr></table></td></tr></table> |
| OptionSetIsBooleanValued   | False                                                                                                                                                                                                                                                                                      |
| OptionSetIsGlobal          | False                                                                                                                                                                                                                                                                                      |
| OptionSetReference         | "OptionSetReferenceItem0": {"OptionSetReferenceEntityName": "Users", "OptionSetReferenceColumnName": "emailrouteraccessapproval"}                                                                                                                                                          |
| OptionSetTypeKey           | PicklistType                                                                                                                                                                                                                                                                               |
| RelatedColumnInvariantName | emailrouteraccessapproval                                                                                                                                                                                                                                                                  |
| RelatedEntityName          | Users                                                                                                                                                                                                                                                                                      |
