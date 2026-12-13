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

### Employees

| Property | Value                   |
| -------- | ----------------------- |
| Name     | Employees               |
| Type     | NativeCDSDataSourceInfo |

#### DataSource Properties

| Property        | Value                                                                                                                                                                                           |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| ApiId           | /systemuser                                                                                                                                                                                     |
| CdsActionInfo   | <table><tr><td>CdsActionInfo</td><td><table><tr><td>IsUnboundAction</td><td><code>False</code></td></tr><tr><td>CdsDataset</td><td><code>default.cds</code></td></tr></table></td></tr></table> |
| CdsFCBContext   | {"FileType":true,"ImageExternalStorage":true}                                                                                                                                                   |
| DatasetName     | default.cds                                                                                                                                                                                     |
| EntitySetName   | systemusers                                                                                                                                                                                     |
| IsHidden        | False                                                                                                                                                                                           |
| IsSampleData    | False                                                                                                                                                                                           |
| IsWritable      | True                                                                                                                                                                                            |
| LogicalName     | systemuser                                                                                                                                                                                      |
| MaxGetRowsCount | 500                                                                                                                                                                                             |
| PreferredName   | Employees                                                                                                                                                                                       |

#### Table Definition

| Property               | Value         |
| ---------------------- | ------------- |
| Table Name             | systemuser    |
| Logical Name           | systemuser    |
| Entity Set Name        | systemusers   |
| Display Name           | Employees     |
| Primary ID Attribute   | systemuserid  |
| Primary Name Attribute | fullname      |
| Ownership Type         | BusinessOwned |

See [full table documentation in the solution](../solution-IncidentReporting.md#employees-systemuser)
