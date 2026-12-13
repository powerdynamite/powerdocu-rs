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

### activitypointer\_deliveryprioritycode

| Property | Value                                 |
| -------- | ------------------------------------- |
| Name     | activitypointer\_deliveryprioritycode |
| Type     | OptionSetInfo                         |

#### DataSource Properties

| Property                   | Value                                                                                                                                                                                                                     |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DatasetName                | default.cds                                                                                                                                                                                                               |
| DisplayName                | Delivery Priority                                                                                                                                                                                                         |
| OptionSetInfoNameMapping   | <table><tr><td>OptionSetInfoNameMapping</td><td><table><tr><td>2</td><td><code>High</code></td></tr><tr><td>0</td><td><code>Low</code></td></tr><tr><td>1</td><td><code>Normal</code></td></tr></table></td></tr></table> |
| OptionSetIsBooleanValued   | False                                                                                                                                                                                                                     |
| OptionSetIsGlobal          | True                                                                                                                                                                                                                      |
| OptionSetReference         | "OptionSetReferenceItem0": {"OptionSetReferenceEntityName": "Incidents", "OptionSetReferenceColumnName": "deliveryprioritycode"}                                                                                          |
| OptionSetTypeKey           | PicklistType                                                                                                                                                                                                              |
| RelatedColumnInvariantName | deliveryprioritycode                                                                                                                                                                                                      |
| RelatedEntityName          | Incidents                                                                                                                                                                                                                 |
