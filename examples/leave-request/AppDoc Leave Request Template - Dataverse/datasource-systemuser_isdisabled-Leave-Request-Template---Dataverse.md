# Power App Documentation - Leave Request Template - Dataverse

| Property                   | Value                                                                               |
| -------------------------- | ----------------------------------------------------------------------------------- |
| App Name                   | Leave Request Template - Dataverse                                                  |
| App Logo                   | ![App Logo](resources/applogoSmall.png)                                             |
| Documentation generated at | Sunday, December 13, 2026 9:03 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |

- [Solution](../solution-LeaveRequestTemplateDataverse.md)
- [Overview](index-Leave-Request-Template---Dataverse.md)
- [App Details](appdetails-Leave-Request-Template---Dataverse.md)
- [Variables](variables-Leave-Request-Template---Dataverse.md)
- [DataSources](datasources-Leave-Request-Template---Dataverse.md)
- [Resources](resources-Leave-Request-Template---Dataverse.md)
- [Controls](controls-Leave-Request-Template---Dataverse.md)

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
| OptionSetInfoNameMapping   | <table><tr><td>OptionSetInfoNameMapping</td><td><table><tr><td>0</td><td><code>Enabled</code></td></tr><tr><td>1</td><td><code>Disabled</code></td></tr></table></td></tr></table> |
| OptionSetIsBooleanValued   | True                                                                                                                                                                               |
| OptionSetIsGlobal          | False                                                                                                                                                                              |
| OptionSetReference         | "OptionSetReferenceItem0": {"OptionSetReferenceEntityName": "Users", "OptionSetReferenceColumnName": "isdisabled"}                                                                 |
| OptionSetTypeKey           | BooleanType                                                                                                                                                                        |
| RelatedColumnInvariantName | isdisabled                                                                                                                                                                         |
| RelatedEntityName          | Users                                                                                                                                                                              |
