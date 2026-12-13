# Power App Documentation - Leave Request Template - Dataverse

| Property                   | Value                                                                               |
| -------------------------- | ----------------------------------------------------------------------------------- |
| App Name                   | Leave Request Template - Dataverse                                                  |
| App Logo                   | ![App Logo](resources/applogoSmall.png)                                             |
| Documentation generated at | Sunday, December 13, 2026 8:27 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |

- [Solution](../solution-LeaveRequestTemplateDataverse.md)
- [Overview](index-Leave-Request-Template---Dataverse.md)
- [App Details](appdetails-Leave-Request-Template---Dataverse.md)
- [Variables](variables-Leave-Request-Template---Dataverse.md)
- [DataSources](datasources-Leave-Request-Template---Dataverse.md)
- [Resources](resources-Leave-Request-Template---Dataverse.md)
- [Controls](controls-Leave-Request-Template---Dataverse.md)

### systemuser\_accessmode

| Property | Value                  |
| -------- | ---------------------- |
| Name     | systemuser\_accessmode |
| Type     | OptionSetInfo          |

#### DataSource Properties

| Property                   | Value                                                                                                                                                                                                                                                                                                                                                                                                         |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DatasetName                | default.cds                                                                                                                                                                                                                                                                                                                                                                                                   |
| DisplayName                | Access Mode (Users)                                                                                                                                                                                                                                                                                                                                                                                           |
| OptionSetInfoNameMapping   | <table><tr><td>OptionSetInfoNameMapping</td><td><table><tr><td>0</td><td><code>Read-Write</code></td></tr><tr><td>2</td><td><code>Read</code></td></tr><tr><td>4</td><td><code>Non-interactive</code></td></tr><tr><td>3</td><td><code>Support User</code></td></tr><tr><td>1</td><td><code>Administrative</code></td></tr><tr><td>5</td><td><code>Delegated Admin</code></td></tr></table></td></tr></table> |
| OptionSetIsBooleanValued   | False                                                                                                                                                                                                                                                                                                                                                                                                         |
| OptionSetIsGlobal          | False                                                                                                                                                                                                                                                                                                                                                                                                         |
| OptionSetReference         | "OptionSetReferenceItem0": {"OptionSetReferenceEntityName": "Users", "OptionSetReferenceColumnName": "accessmode"}                                                                                                                                                                                                                                                                                            |
| OptionSetTypeKey           | PicklistType                                                                                                                                                                                                                                                                                                                                                                                                  |
| RelatedColumnInvariantName | accessmode                                                                                                                                                                                                                                                                                                                                                                                                    |
| RelatedEntityName          | Users                                                                                                                                                                                                                                                                                                                                                                                                         |
