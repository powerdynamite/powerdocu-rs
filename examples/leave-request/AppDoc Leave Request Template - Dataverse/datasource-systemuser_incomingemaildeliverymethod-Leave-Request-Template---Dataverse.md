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

### systemuser\_incomingemaildeliverymethod

| Property | Value                                   |
| -------- | --------------------------------------- |
| Name     | systemuser\_incomingemaildeliverymethod |
| Type     | OptionSetInfo                           |

#### DataSource Properties

| Property                   | Value                                                                                                                                                                                                                                                                                                                                                 |
| -------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DatasetName                | default.cds                                                                                                                                                                                                                                                                                                                                           |
| DisplayName                | Incoming Email Delivery Method (Users)                                                                                                                                                                                                                                                                                                                |
| OptionSetInfoNameMapping   | <table><tr><td>OptionSetInfoNameMapping</td><td><table><tr><td>0</td><td><code>None</code></td></tr><tr><td>2</td><td><code>Server-Side Synchronization or Email Router</code></td></tr><tr><td>3</td><td><code>Forward Mailbox</code></td></tr><tr><td>1</td><td><code>Microsoft Dynamics 365 for Outlook</code></td></tr></table></td></tr></table> |
| OptionSetIsBooleanValued   | False                                                                                                                                                                                                                                                                                                                                                 |
| OptionSetIsGlobal          | False                                                                                                                                                                                                                                                                                                                                                 |
| OptionSetReference         | "OptionSetReferenceItem0": {"OptionSetReferenceEntityName": "Users", "OptionSetReferenceColumnName": "incomingemaildeliverymethod"}                                                                                                                                                                                                                   |
| OptionSetTypeKey           | PicklistType                                                                                                                                                                                                                                                                                                                                          |
| RelatedColumnInvariantName | incomingemaildeliverymethod                                                                                                                                                                                                                                                                                                                           |
| RelatedEntityName          | Users                                                                                                                                                                                                                                                                                                                                                 |
