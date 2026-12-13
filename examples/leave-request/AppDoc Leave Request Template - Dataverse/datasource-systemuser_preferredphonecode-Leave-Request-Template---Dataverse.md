# Power App Documentation - Leave Request Template - Dataverse

| Property                   | Value                                                                               |
| -------------------------- | ----------------------------------------------------------------------------------- |
| App Name                   | Leave Request Template - Dataverse                                                  |
| App Logo                   | ![App Logo](resources/applogoSmall.png)                                             |
| Documentation generated at | Sunday, December 13, 2026 7:23 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.4.0) |

- [Solution](../solution-LeaveRequestTemplateDataverse.md)
- [Overview](index-Leave-Request-Template---Dataverse.md)
- [App Details](appdetails-Leave-Request-Template---Dataverse.md)
- [Variables](variables-Leave-Request-Template---Dataverse.md)
- [DataSources](datasources-Leave-Request-Template---Dataverse.md)
- [Resources](resources-Leave-Request-Template---Dataverse.md)
- [Controls](controls-Leave-Request-Template---Dataverse.md)

### systemuser\_preferredphonecode

| Property | Value                          |
| -------- | ------------------------------ |
| Name     | systemuser\_preferredphonecode |
| Type     | OptionSetInfo                  |

#### DataSource Properties

| Property                   | Value                                                                                                                                                                                                                                                                                            |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| DatasetName                | default.cds                                                                                                                                                                                                                                                                                      |
| DisplayName                | Preferred Phone (Users)                                                                                                                                                                                                                                                                          |
| OptionSetInfoNameMapping   | <table><tr><td>OptionSetInfoNameMapping</td><td><table><tr><td>2</td><td><code>Other Phone</code></td></tr><tr><td>4</td><td><code>Mobile Phone</code></td></tr><tr><td>3</td><td><code>Home Phone</code></td></tr><tr><td>1</td><td><code>Main Phone</code></td></tr></table></td></tr></table> |
| OptionSetIsBooleanValued   | False                                                                                                                                                                                                                                                                                            |
| OptionSetIsGlobal          | False                                                                                                                                                                                                                                                                                            |
| OptionSetReference         | "OptionSetReferenceItem0": {"OptionSetReferenceEntityName": "Users", "OptionSetReferenceColumnName": "preferredphonecode"}                                                                                                                                                                       |
| OptionSetTypeKey           | PicklistType                                                                                                                                                                                                                                                                                     |
| RelatedColumnInvariantName | preferredphonecode                                                                                                                                                                                                                                                                               |
| RelatedEntityName          | Users                                                                                                                                                                                                                                                                                            |
