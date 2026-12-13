# ContosoSchool

| Property                   | Details                                                                             |
| -------------------------- | ----------------------------------------------------------------------------------- |
| Status                     | Unmanaged                                                                           |
| Version                    | 1.1.1.0                                                                             |
| Documentation generated at | Sunday, December 13, 2026 9:03 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |

## Publisher Details

| Publisher                      | Details  |
| ------------------------------ | -------- |
| Name                           | dademath |
| Email                          |          |
| CustomizationPrefix            | acs      |
| CustomizationOptionValuePrefix | 40091    |
| SupportingWebsiteUrl           |          |

Descriptions:

| Language Code | Description |
| ------------- | ----------- |
| 1033          | dademath    |

Localized Names:

| Language Code | Description |
| ------------- | ----------- |
| 1033          | dademath    |

## Statistics

| Component Type                                  | Number of Components |
| ----------------------------------------------- | -------------------- |
| [Canvas App](#canvas-app)                       | 1                    |
| [Entity](#tables)                               | 1                    |
| [Environment Variables](#environment-variables) | 2                    |
| [Workflow](#workflow)                           | 2                    |

## Solution Components

This solution contains the following components

### Canvas App

| Canvas App                                                          |
| ------------------------------------------------------------------- |
| [Contoso School](AppDoc%20Contoso%20School/index-Contoso-School.md) |

### Environment Variables

#### Azure Communication Services Email

| Property          | Value                                |
| ----------------- | ------------------------------------ |
| Internal Name     | acs\_AzureCommunicationServicesEmail |
| Type              | String                               |
| Default Value     |                                      |
| Description       | Email for Azure                      |
| Is Required       | No                                   |
| Is Customizable   | Yes                                  |
| IntroducedVersion | 1.1.0.2                              |

| Language Code | Name                               | Description      |
| ------------- | ---------------------------------- | ---------------- |
| 1033          | Azure Communication Services Email | Email for Azure  |

#### Azure Communication Services Phone Number

| Property          | Value                                         |
| ----------------- | --------------------------------------------- |
| Internal Name     | acs\_AzureCommunicationServicesPhoneNumber    |
| Type              | String                                        |
| Default Value     |                                               |
| Description       | Phone number for Azure Communication Services |
| Is Required       | No                                            |
| Is Customizable   | Yes                                           |
| IntroducedVersion | 1.1.0.2                                       |

| Language Code | Name                                      | Description                                   |
| ------------- | ----------------------------------------- | --------------------------------------------- |
| 1033          | Azure Communication Services Phone Number | Phone number for Azure Communication Services |

### Tables

#### Parents (cr6fd\_Parents)

| Property            | Value            |
| ------------------- | ---------------- |
| Primary Column      | Name             |
| Description         |                  |
| Entity Set Name     | cr6fd\_parentses |
| Record Ownership    | User or Team     |
| Auditing            | Disabled         |
| Customizable        | Yes              |
| Change Tracking     | Disabled         |
| Is Activity         | No               |
| Quick Create        | Disabled         |
| Connections         | Disabled         |
| Duplicate Detection | Disabled         |
| Mobile Visible      | No               |
| Introduced Version  | 1.0              |

##### Columns

| Display Name               | Logical Name            | Name                    | Data type           |
| -------------------------- | ----------------------- | ----------------------- | ------------------- |
| Delivered                  | acs\_delivered          | acs\_Delivered          | Single line of text |
| Email                      | cr6fd\_email            | cr6fd\_Email            | Single line of text |
| MessageId                  | acs\_messageid          | acs\_MessageId          | Single line of text |
| Name (Primary name column) | cr6fd\_name             | cr6fd\_Name             | Single line of text |
| Parents                    | cr6fd\_parentsid        | cr6fd\_ParentsId        | Primary Key         |
| Phone Number               | cr6fd\_phonenumber      | cr6fd\_PhoneNumber      | Single line of text |
| Preferred Channel          | cr6fd\_preferredchannel | cr6fd\_PreferredChannel | Single line of text |
| ThreadId                   | cr6fd\_threadid         | cr6fd\_ThreadId         | Single line of text |

###### Delivered (acs\_delivered)

| Property      | Value               |
| ------------- | ------------------- |
| Display Name  | Delivered           |
| Logical Name  | acs\_delivered      |
| Physical Name | acs\_Delivered      |
| Data Type     | Single line of text |
| Custom Field  | Yes                 |
| Auditing      | Enabled             |
| Customizable  | True                |
| Required      | False               |
| Searchable    | False               |
| Secured       | No                  |
| Filterable    | No                  |

###### Email (cr6fd\_email)

| Property      | Value               |
| ------------- | ------------------- |
| Display Name  | Email               |
| Logical Name  | cr6fd\_email        |
| Physical Name | cr6fd\_Email        |
| Data Type     | Single line of text |
| Custom Field  | Yes                 |
| Auditing      | Enabled             |
| Customizable  | True                |
| Required      | True                |
| Searchable    | False               |
| Secured       | No                  |
| Filterable    | No                  |

###### MessageId (acs\_messageid)

| Property      | Value               |
| ------------- | ------------------- |
| Display Name  | MessageId           |
| Logical Name  | acs\_messageid      |
| Physical Name | acs\_MessageId      |
| Data Type     | Single line of text |
| Custom Field  | Yes                 |
| Auditing      | Enabled             |
| Customizable  | True                |
| Required      | False               |
| Searchable    | False               |
| Secured       | No                  |
| Filterable    | No                  |

###### Name (cr6fd\_name) (Primary name column)

| Property      | Value               |
| ------------- | ------------------- |
| Display Name  | Name                |
| Logical Name  | cr6fd\_name         |
| Physical Name | cr6fd\_Name         |
| Data Type     | Single line of text |
| Custom Field  | Yes                 |
| Auditing      | Enabled             |
| Customizable  | True                |
| Required      | False               |
| Searchable    | True                |
| Secured       | No                  |
| Filterable    | No                  |

###### Parents (cr6fd\_parentsid)

| Property      | Value            |
| ------------- | ---------------- |
| Display Name  | Parents          |
| Logical Name  | cr6fd\_parentsid |
| Physical Name | cr6fd\_ParentsId |
| Data Type     | Primary Key      |
| Custom Field  | No               |
| Auditing      | Disabled         |
| Customizable  | True             |
| Required      | False            |
| Searchable    | False            |
| Secured       | No               |
| Filterable    | Yes              |

###### Phone Number (cr6fd\_phonenumber)

| Property      | Value               |
| ------------- | ------------------- |
| Display Name  | Phone Number        |
| Logical Name  | cr6fd\_phonenumber  |
| Physical Name | cr6fd\_PhoneNumber  |
| Data Type     | Single line of text |
| Custom Field  | Yes                 |
| Auditing      | Enabled             |
| Customizable  | True                |
| Required      | True                |
| Searchable    | False               |
| Secured       | No                  |
| Filterable    | No                  |

###### Preferred Channel (cr6fd\_preferredchannel)

| Property      | Value                   |
| ------------- | ----------------------- |
| Display Name  | Preferred Channel       |
| Logical Name  | cr6fd\_preferredchannel |
| Physical Name | cr6fd\_PreferredChannel |
| Data Type     | Single line of text     |
| Custom Field  | Yes                     |
| Auditing      | Enabled                 |
| Customizable  | True                    |
| Required      | False                   |
| Searchable    | False                   |
| Secured       | No                      |
| Filterable    | No                      |

###### ThreadId (cr6fd\_threadid)

| Property      | Value               |
| ------------- | ------------------- |
| Display Name  | ThreadId            |
| Logical Name  | cr6fd\_threadid     |
| Physical Name | cr6fd\_ThreadId     |
| Data Type     | Single line of text |
| Custom Field  | Yes                 |
| Auditing      | Enabled             |
| Customizable  | True                |
| Required      | True                |
| Searchable    | False               |
| Secured       | No                  |
| Filterable    | No                  |

##### Forms

| Name        | Type         | Default | State  | Customizable |
| ----------- | ------------ | ------- | ------ | ------------ |
| Information | Quick Create | No      | Active | Yes          |
| Information | Main         | No      | Active | Yes          |
| Information | Card         | No      | Active | Yes          |

###### Form (Quick Create): Information

![Form layout: Information](Dataverse/cr6fd_Parents-form-Quick-Create-Information.svg)

###### Form (Main): Information

![Form layout: Information](Dataverse/cr6fd_Parents-form-Main-Information.svg)

###### Form (Card): Information

![Form layout: Information](Dataverse/cr6fd_Parents-form-Card-Information.svg)

##### Views

| Name                       | Type          | Default | Customizable |
| -------------------------- | ------------- | ------- | ------------ |
| My Parents                 | My            | Yes     | Yes          |
| Active Parents             | Public        | Yes     | Yes          |
| Quick Find Active Parents  | Quick Find    | Yes     | Yes          |
| Parents Associated View    | Associated    | Yes     | Yes          |
| Parents Lookup View        | Lookup        | Yes     | Yes          |
| Inactive Parents           | Public        | No      | Yes          |
| Parents Advanced Find View | Advanced Find | Yes     | Yes          |

###### View: Active Parents

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Name (cr6fd\_name)     | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                      |
| ------------- | ---------------------------- |
| Sort by       | Name (cr6fd\_name) ascending |
| Filter        | Status (statecode) = 0       |

###### View: Quick Find Active Parents

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Name (cr6fd\_name)     | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                      |
| ------------- | ---------------------------- |
| Sort by       | Name (cr6fd\_name) ascending |
| Filter        | Status (statecode) = 0       |

###### View: Parents Associated View

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Name (cr6fd\_name)     | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                      |
| ------------- | ---------------------------- |
| Sort by       | Name (cr6fd\_name) ascending |
| Filter        | Status (statecode) = 0       |

###### View: Parents Lookup View

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Name (cr6fd\_name)     | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                |
| ------------- | ---------------------- |
| Filter        | Status (statecode) = 0 |

###### View: Inactive Parents

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Name (cr6fd\_name)     | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                      |
| ------------- | ---------------------------- |
| Sort by       | Name (cr6fd\_name) ascending |
| Filter        | Status (statecode) = 1       |

###### View: Parents Advanced Find View

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Name (cr6fd\_name)     | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                      |
| ------------- | ---------------------------- |
| Sort by       | Name (cr6fd\_name) ascending |

#### Table Relationships

![Dataverse Table Relationships](dataverse.svg)

### Workflow

| Name                                                                        | Trigger Type    | Flow Type  |
| --------------------------------------------------------------------------- | --------------- | ---------- |
| [CreateTemplate](FlowDoc%20CreateTemplate/index-CreateTemplate.md)          | manual: Request | Cloud Flow |
| [Sendnotifications](FlowDoc%20Sendnotifications/index-Sendnotifications.md) | manual: Request | Cloud Flow |

## Solution Component Relationships

![Solution Component Relationships](solution-components.svg)

## Solution Component Dependencies

This solution has no dependencies.
