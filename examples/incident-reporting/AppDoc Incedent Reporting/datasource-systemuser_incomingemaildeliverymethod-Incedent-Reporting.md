# Power App Documentation - Incedent Reporting

| Property                   | Value                                                                               |
| -------------------------- | ----------------------------------------------------------------------------------- |
| App Name                   | Incedent Reporting                                                                  |
| Documentation generated at | Sunday, December 13, 2026 8:27 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |

- [Solution](../solution-IncidentReporting.md)
- [Overview](index-Incedent-Reporting.md)
- [App Details](appdetails-Incedent-Reporting.md)
- [Variables](variables-Incedent-Reporting.md)
- [DataSources](datasources-Incedent-Reporting.md)
- [Resources](resources-Incedent-Reporting.md)
- [Controls](controls-Incedent-Reporting.md)

### systemuser\_incomingemaildeliverymethod

| Property | Value                                   |
| -------- | --------------------------------------- |
| Name     | systemuser\_incomingemaildeliverymethod |
| Type     | OptionSetInfo                           |

#### DataSource Properties

| Property                   | Value                                                                                                                                                                                                                                                                                                                                                 |
| -------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DatasetName                | default.cds                                                                                                                                                                                                                                                                                                                                           |
| DisplayName                | Incoming Email Delivery Method (Employees)                                                                                                                                                                                                                                                                                                            |
| OptionSetInfoNameMapping   | <table><tr><td>OptionSetInfoNameMapping</td><td><table><tr><td>3</td><td><code>Forward Mailbox</code></td></tr><tr><td>2</td><td><code>Server-Side Synchronization or Email Router</code></td></tr><tr><td>0</td><td><code>None</code></td></tr><tr><td>1</td><td><code>Microsoft Dynamics 365 for Outlook</code></td></tr></table></td></tr></table> |
| OptionSetIsBooleanValued   | False                                                                                                                                                                                                                                                                                                                                                 |
| OptionSetIsGlobal          | False                                                                                                                                                                                                                                                                                                                                                 |
| OptionSetReference         | "OptionSetReferenceItem0": {"OptionSetReferenceEntityName": "Employees", "OptionSetReferenceColumnName": "incomingemaildeliverymethod"}                                                                                                                                                                                                               |
| OptionSetTypeKey           | PicklistType                                                                                                                                                                                                                                                                                                                                          |
| RelatedColumnInvariantName | incomingemaildeliverymethod                                                                                                                                                                                                                                                                                                                           |
| RelatedEntityName          | Employees                                                                                                                                                                                                                                                                                                                                             |
