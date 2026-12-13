# Power App Documentation - Leave Request Template - Dataverse

| Property                   | Value                                                                               |
| -------------------------- | ----------------------------------------------------------------------------------- |
| App Name                   | Leave Request Template - Dataverse                                                  |
| App Logo                   | ![App Logo](resources/applogoSmall.png)                                             |
| Documentation generated at | Sunday, December 13, 2026 9:03 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |

- [Solution](../solution-LeaveRequestTemplateDataverse.md)
- [Overview](index-Leave-Request-Template---Dataverse.md)
- [App Details](appdetails-Leave-Request-Template---Dataverse.md)
- [Variables](variables-Leave-Request-Template---Dataverse.md)
- [DataSources](datasources-Leave-Request-Template---Dataverse.md)
- [Resources](resources-Leave-Request-Template---Dataverse.md)
- [Controls](controls-Leave-Request-Template---Dataverse.md)

### Users

| Property | Value                   |
| -------- | ----------------------- |
| Name     | Users                   |
| Type     | NativeCDSDataSourceInfo |

#### DataSource Properties

| Property        | Value                                         |
| --------------- | --------------------------------------------- |
| CdsFCBContext   | {"FileType":true,"ImageExternalStorage":true} |
| DatasetName     | default.cds                                   |
| EntitySetName   | systemusers                                   |
| IsHidden        | False                                         |
| IsSampleData    | False                                         |
| IsWritable      | True                                          |
| LogicalName     | systemuser                                    |
| MaxGetRowsCount | 500                                           |
| PreferredName   | Users                                         |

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

See [full table documentation in the solution](../solution-LeaveRequestTemplateDataverse.md#users-systemuser)
