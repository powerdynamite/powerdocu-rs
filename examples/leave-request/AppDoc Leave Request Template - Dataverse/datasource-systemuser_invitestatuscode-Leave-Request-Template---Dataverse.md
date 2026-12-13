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

### systemuser\_invitestatuscode

| Property | Value                        |
| -------- | ---------------------------- |
| Name     | systemuser\_invitestatuscode |
| Type     | OptionSetInfo                |

#### DataSource Properties

| Property                   | Value                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| -------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DatasetName                | default.cds                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| DisplayName                | Invitation Status (Users)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| OptionSetInfoNameMapping   | <table><tr><td>OptionSetInfoNameMapping</td><td><table><tr><td>0</td><td><code>Invitation Not Sent</code></td></tr><tr><td>2</td><td><code>Invitation Near Expired</code></td></tr><tr><td>4</td><td><code>Invitation Accepted</code></td></tr><tr><td>3</td><td><code>Invitation Expired</code></td></tr><tr><td>1</td><td><code>Invited</code></td></tr><tr><td>5</td><td><code>Invitation Rejected</code></td></tr><tr><td>6</td><td><code>Invitation Revoked</code></td></tr></table></td></tr></table> |
| OptionSetIsBooleanValued   | False                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| OptionSetIsGlobal          | False                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| OptionSetReference         | "OptionSetReferenceItem0": {"OptionSetReferenceEntityName": "Users", "OptionSetReferenceColumnName": "invitestatuscode"}                                                                                                                                                                                                                                                                                                                                                                                    |
| OptionSetTypeKey           | PicklistType                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| RelatedColumnInvariantName | invitestatuscode                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| RelatedEntityName          | Users                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
