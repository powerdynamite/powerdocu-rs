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
| OptionSetInfoNameMapping   | <table><tr><td>OptionSetInfoNameMapping</td><td><table><tr><td>0</td><td><code>Empty</code></td></tr><tr><td>2</td><td><code>Pending Approval</code></td></tr><tr><td>3</td><td><code>Rejected</code></td></tr><tr><td>1</td><td><code>Approved</code></td></tr></table></td></tr></table> |
| OptionSetIsBooleanValued   | False                                                                                                                                                                                                                                                                                      |
| OptionSetIsGlobal          | False                                                                                                                                                                                                                                                                                      |
| OptionSetReference         | "OptionSetReferenceItem0": {"OptionSetReferenceEntityName": "Users", "OptionSetReferenceColumnName": "emailrouteraccessapproval"}                                                                                                                                                          |
| OptionSetTypeKey           | PicklistType                                                                                                                                                                                                                                                                               |
| RelatedColumnInvariantName | emailrouteraccessapproval                                                                                                                                                                                                                                                                  |
| RelatedEntityName          | Users                                                                                                                                                                                                                                                                                      |
