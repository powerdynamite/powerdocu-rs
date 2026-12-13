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

### csa\_csincident\_instancetypecode

| Property | Value                             |
| -------- | --------------------------------- |
| Name     | csa\_csincident\_instancetypecode |
| Type     | OptionSetInfo                     |

#### DataSource Properties

| Property                   | Value                                                                                                                                                                                                                                                                                                                                                                                      |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| DatasetName                | default.cds                                                                                                                                                                                                                                                                                                                                                                                |
| DisplayName                | Recurring Instance Type (Incidents)                                                                                                                                                                                                                                                                                                                                                        |
| OptionSetInfoNameMapping   | <table><tr><td>OptionSetInfoNameMapping</td><td><table><tr><td>4</td><td><code>Recurring Future Exception</code></td></tr><tr><td>3</td><td><code>Recurring Exception</code></td></tr><tr><td>2</td><td><code>Recurring Instance</code></td></tr><tr><td>0</td><td><code>Not Recurring</code></td></tr><tr><td>1</td><td><code>Recurring Master</code></td></tr></table></td></tr></table> |
| OptionSetIsBooleanValued   | False                                                                                                                                                                                                                                                                                                                                                                                      |
| OptionSetIsGlobal          | False                                                                                                                                                                                                                                                                                                                                                                                      |
| OptionSetReference         | "OptionSetReferenceItem0": {"OptionSetReferenceEntityName": "Incidents", "OptionSetReferenceColumnName": "instancetypecode"}                                                                                                                                                                                                                                                               |
| OptionSetTypeKey           | PicklistType                                                                                                                                                                                                                                                                                                                                                                               |
| RelatedColumnInvariantName | instancetypecode                                                                                                                                                                                                                                                                                                                                                                           |
| RelatedEntityName          | Incidents                                                                                                                                                                                                                                                                                                                                                                                  |
