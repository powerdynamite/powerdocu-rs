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

### systemuser\_accessmode

| Property | Value                  |
| -------- | ---------------------- |
| Name     | systemuser\_accessmode |
| Type     | OptionSetInfo          |

#### DataSource Properties

| Property                   | Value                                                                                                                                                                                                                                                                                                                                                                                                         |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DatasetName                | default.cds                                                                                                                                                                                                                                                                                                                                                                                                   |
| DisplayName                | Access Mode (Employees)                                                                                                                                                                                                                                                                                                                                                                                       |
| OptionSetInfoNameMapping   | <table><tr><td>OptionSetInfoNameMapping</td><td><table><tr><td>4</td><td><code>Non-interactive</code></td></tr><tr><td>5</td><td><code>Delegated Admin</code></td></tr><tr><td>3</td><td><code>Support User</code></td></tr><tr><td>2</td><td><code>Read</code></td></tr><tr><td>0</td><td><code>Read-Write</code></td></tr><tr><td>1</td><td><code>Administrative</code></td></tr></table></td></tr></table> |
| OptionSetIsBooleanValued   | False                                                                                                                                                                                                                                                                                                                                                                                                         |
| OptionSetIsGlobal          | False                                                                                                                                                                                                                                                                                                                                                                                                         |
| OptionSetReference         | "OptionSetReferenceItem0": {"OptionSetReferenceEntityName": "Employees", "OptionSetReferenceColumnName": "accessmode"}                                                                                                                                                                                                                                                                                        |
| OptionSetTypeKey           | PicklistType                                                                                                                                                                                                                                                                                                                                                                                                  |
| RelatedColumnInvariantName | accessmode                                                                                                                                                                                                                                                                                                                                                                                                    |
| RelatedEntityName          | Employees                                                                                                                                                                                                                                                                                                                                                                                                     |
