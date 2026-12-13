# Power App Documentation - Prompt Manager

| Property                   | Value                                                                               |
| -------------------------- | ----------------------------------------------------------------------------------- |
| App Name                   | Prompt Manager                                                                      |
| App Logo                   | ![App Logo](resources/applogo.png)                                                  |
| Documentation generated at | Sunday, December 13, 2026 7:23 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.4.0) |

- [Solution](../solution-PromptManager.md)
- [Overview](index-Prompt-Manager.md)
- [App Details](appdetails-Prompt-Manager.md)
- [Variables](variables-Prompt-Manager.md)
- [DataSources](datasources-Prompt-Manager.md)
- [Resources](resources-Prompt-Manager.md)
- [Controls](controls-Prompt-Manager.md)

### Users

| Property | Value                   |
| -------- | ----------------------- |
| Name     | Users                   |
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
| PreferredName   | Users                                                                                                                                                                                           |

#### Table Definition

| Property               | Value         |
| ---------------------- | ------------- |
| Table Name             | systemuser    |
| Logical Name           | systemuser    |
| Entity Set Name        | systemusers   |
| Display Name           | Users         |
| Primary ID Attribute   | systemuserid  |
| Primary Name Attribute | fullname      |
| Ownership Type         | BusinessOwned |

See [full table documentation in the solution](../solution-PromptManager.md#users-systemuser)
