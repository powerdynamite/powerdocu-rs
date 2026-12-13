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

### systemuser\_azurestate

| Property | Value                  |
| -------- | ---------------------- |
| Name     | systemuser\_azurestate |
| Type     | OptionSetInfo          |

#### DataSource Properties

| Property                   | Value                                                                                                                                                                                                                                                   |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DatasetName                | default.cds                                                                                                                                                                                                                                             |
| DisplayName                | Azure State (Users)                                                                                                                                                                                                                                     |
| OptionSetInfoNameMapping   | <table><tr><td>OptionSetInfoNameMapping</td><td><table><tr><td>0</td><td><code>Exists</code></td></tr><tr><td>2</td><td><code>Not found or hard deleted</code></td></tr><tr><td>1</td><td><code>Soft deleted</code></td></tr></table></td></tr></table> |
| OptionSetIsBooleanValued   | False                                                                                                                                                                                                                                                   |
| OptionSetIsGlobal          | False                                                                                                                                                                                                                                                   |
| OptionSetReference         | "OptionSetReferenceItem0": {"OptionSetReferenceEntityName": "Users", "OptionSetReferenceColumnName": "azurestate"}                                                                                                                                      |
| OptionSetTypeKey           | PicklistType                                                                                                                                                                                                                                            |
| RelatedColumnInvariantName | azurestate                                                                                                                                                                                                                                              |
| RelatedEntityName          | Users                                                                                                                                                                                                                                                   |
