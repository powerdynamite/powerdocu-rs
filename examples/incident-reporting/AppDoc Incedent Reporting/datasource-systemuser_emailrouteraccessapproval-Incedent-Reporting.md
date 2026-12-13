# Power App Documentation - Incedent Reporting

| Property                   | Value                                                                               |
| -------------------------- | ----------------------------------------------------------------------------------- |
| App Name                   | Incedent Reporting                                                                  |
| Documentation generated at | Sunday, December 13, 2026 9:03 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |

- [Solution](../solution-IncidentReporting.md)
- [Overview](index-Incedent-Reporting.md)
- [App Details](appdetails-Incedent-Reporting.md)
- [Variables](variables-Incedent-Reporting.md)
- [DataSources](datasources-Incedent-Reporting.md)
- [Resources](resources-Incedent-Reporting.md)
- [Controls](controls-Incedent-Reporting.md)

### systemuser\_emailrouteraccessapproval

| Property | Value                                 |
| -------- | ------------------------------------- |
| Name     | systemuser\_emailrouteraccessapproval |
| Type     | OptionSetInfo                         |

#### DataSource Properties

| Property                   | Value                                                                                                                                                                                                                                                                                      |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| DatasetName                | default.cds                                                                                                                                                                                                                                                                                |
| DisplayName                | Primary Email Status (Employees)                                                                                                                                                                                                                                                           |
| OptionSetInfoNameMapping   | <table><tr><td>OptionSetInfoNameMapping</td><td><table><tr><td>3</td><td><code>Rejected</code></td></tr><tr><td>2</td><td><code>Pending Approval</code></td></tr><tr><td>0</td><td><code>Empty</code></td></tr><tr><td>1</td><td><code>Approved</code></td></tr></table></td></tr></table> |
| OptionSetIsBooleanValued   | False                                                                                                                                                                                                                                                                                      |
| OptionSetIsGlobal          | False                                                                                                                                                                                                                                                                                      |
| OptionSetReference         | "OptionSetReferenceItem0": {"OptionSetReferenceEntityName": "Employees", "OptionSetReferenceColumnName": "emailrouteraccessapproval"}                                                                                                                                                      |
| OptionSetTypeKey           | PicklistType                                                                                                                                                                                                                                                                               |
| RelatedColumnInvariantName | emailrouteraccessapproval                                                                                                                                                                                                                                                                  |
| RelatedEntityName          | Employees                                                                                                                                                                                                                                                                                  |
