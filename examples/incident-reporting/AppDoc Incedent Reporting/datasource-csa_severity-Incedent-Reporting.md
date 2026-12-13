# Power App Documentation - Incedent Reporting

| Property                   | Value                                                                               |
| -------------------------- | ----------------------------------------------------------------------------------- |
| App Name                   | Incedent Reporting                                                                  |
| Documentation generated at | Sunday, December 13, 2026 7:23 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.4.0) |

- [Solution](../solution-IncidentReporting.md)
- [Overview](index-Incedent-Reporting.md)
- [App Details](appdetails-Incedent-Reporting.md)
- [Variables](variables-Incedent-Reporting.md)
- [DataSources](datasources-Incedent-Reporting.md)
- [Resources](resources-Incedent-Reporting.md)
- [Controls](controls-Incedent-Reporting.md)

### csa\_severity

| Property | Value         |
| -------- | ------------- |
| Name     | csa\_severity |
| Type     | OptionSetInfo |

#### DataSource Properties

| Property                   | Value                                                                                                                                                                                                                                             |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DatasetName                | default.cds                                                                                                                                                                                                                                       |
| DisplayName                | Severity                                                                                                                                                                                                                                          |
| OptionSetInfoNameMapping   | <table><tr><td>OptionSetInfoNameMapping</td><td><table><tr><td>770250001</td><td><code>Medium</code></td></tr><tr><td>770250000</td><td><code>Low</code></td></tr><tr><td>770250002</td><td><code>High</code></td></tr></table></td></tr></table> |
| OptionSetIsBooleanValued   | False                                                                                                                                                                                                                                             |
| OptionSetIsGlobal          | True                                                                                                                                                                                                                                              |
| OptionSetReference         | "OptionSetReferenceItem0": {"OptionSetReferenceEntityName": "Incidents", "OptionSetReferenceColumnName": "csa\_severity"}                                                                                                                         |
| OptionSetTypeKey           | PicklistType                                                                                                                                                                                                                                      |
| RelatedColumnInvariantName | csa\_severity                                                                                                                                                                                                                                     |
| RelatedEntityName          | Incidents                                                                                                                                                                                                                                         |
