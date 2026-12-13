# LeaveRequestTemplateDataverse

| Property                   | Details                                                                             |
| -------------------------- | ----------------------------------------------------------------------------------- |
| Status                     | Unmanaged                                                                           |
| Version                    | 1.0.0.1                                                                             |
| Documentation generated at | Sunday, December 13, 2026 8:27 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |

## Publisher Details

| Publisher                      | Details     |
| ------------------------------ | ----------- |
| Name                           | AprilDunnam |
| Email                          |             |
| CustomizationPrefix            | ad          |
| CustomizationOptionValuePrefix | 12083       |
| SupportingWebsiteUrl           |             |

Localized Names:

| Language Code | Description |
| ------------- | ----------- |
| 1033          | AprilDunnam |

## Statistics

| Component Type                        | Number of Components |
| ------------------------------------- | -------------------- |
| [Canvas App](#canvas-app)             | 1                    |
| [Entity](#tables)                     | 6                    |
| [Model-Driven App](#model-driven-app) | 1                    |
| [Site Map](#site-map)                 | 1                    |

## Solution Components

This solution contains the following components

### Canvas App

| Canvas App                                                                                                                            |
| ------------------------------------------------------------------------------------------------------------------------------------- |
| [Leave Request Template - Dataverse](AppDoc%20Leave%20Request%20Template%20-%20Dataverse/index-Leave-Request-Template---Dataverse.md) |

### Model-Driven App

| Model-Driven App                                                                                  |
| ------------------------------------------------------------------------------------------------- |
| [Leave Request Management](MDADoc%20Leave%20Request%20Management/mda-Leave-Request-Management.md) |

### Site Map

| Site Map                   |
| -------------------------- |
| ad\_LeaveRequestManagement |

### Tables

#### Company Holidays (ad\_CompanyHolidays)

| Property            | Value                 |
| ------------------- | --------------------- |
| Primary Column      | Title                 |
| Description         |                       |
| Entity Set Name     | ad\_companyholidayses |
| Record Ownership    | User or Team          |
| Auditing            | Disabled              |
| Customizable        | Yes                   |
| Change Tracking     | Disabled              |
| Is Activity         | No                    |
| Quick Create        | Disabled              |
| Connections         | Disabled              |
| Duplicate Detection | Disabled              |
| Mobile Visible      | No                    |
| Introduced Version  | 1.0                   |

##### Columns

| Display Name                | Logical Name          | Name                  | Data type           |
| --------------------------- | --------------------- | --------------------- | ------------------- |
| Company Holidays            | ad\_companyholidaysid | ad\_CompanyHolidaysId | Primary Key         |
| Date                        | ad\_date              | ad\_Date              | Date and time       |
| Title (Primary name column) | ad\_title             | ad\_Title             | Single line of text |

###### Company Holidays (ad\_companyholidaysid)

| Property      | Value                 |
| ------------- | --------------------- |
| Display Name  | Company Holidays      |
| Logical Name  | ad\_companyholidaysid |
| Physical Name | ad\_CompanyHolidaysId |
| Data Type     | Primary Key           |
| Custom Field  | No                    |
| Auditing      | Disabled              |
| Customizable  | True                  |
| Required      | False                 |
| Searchable    | False                 |
| Secured       | No                    |
| Filterable    | Yes                   |

###### Date (ad\_date)

| Property      | Value         |
| ------------- | ------------- |
| Display Name  | Date          |
| Logical Name  | ad\_date      |
| Physical Name | ad\_Date      |
| Data Type     | Date and time |
| Custom Field  | Yes           |
| Auditing      | Enabled       |
| Customizable  | True          |
| Required      | False         |
| Searchable    | False         |
| Secured       | No            |
| Filterable    | No            |

###### Title (ad\_title) (Primary name column)

| Property      | Value               |
| ------------- | ------------------- |
| Display Name  | Title               |
| Logical Name  | ad\_title           |
| Physical Name | ad\_Title           |
| Data Type     | Single line of text |
| Custom Field  | Yes                 |
| Auditing      | Enabled             |
| Customizable  | True                |
| Required      | True                |
| Searchable    | True                |
| Secured       | No                  |
| Filterable    | No                  |

##### Forms

| Name        | Type         | Default | State  | Customizable |
| ----------- | ------------ | ------- | ------ | ------------ |
| Information | Main         | No      | Active | Yes          |
| Information | Quick Create | No      | Active | Yes          |
| Information | Card         | No      | Active | Yes          |

###### Form (Main): Information

![Form layout: Information](Dataverse/ad_CompanyHolidays-form-Main-Information.svg)

###### Form (Quick Create): Information

![Form layout: Information](Dataverse/ad_CompanyHolidays-form-Quick-Create-Information.svg)

###### Form (Card): Information

![Form layout: Information](Dataverse/ad_CompanyHolidays-form-Card-Information.svg)

##### Views

| Name                                | Type          | Default | Customizable |
| ----------------------------------- | ------------- | ------- | ------------ |
| Company Holidays Associated View    | Associated    | Yes     | Yes          |
| Inactive Company Holidays           | Public        | No      | Yes          |
| Quick Find Active Company Holidays  | Quick Find    | Yes     | Yes          |
| Company Holidays Lookup View        | Lookup        | Yes     | Yes          |
| Company Holidays Advanced Find View | Advanced Find | Yes     | Yes          |
| My Company Holidays                 | My            | Yes     | Yes          |
| Active Company Holidays             | Public        | Yes     | Yes          |

###### View: Company Holidays Associated View

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Title (ad\_title)      | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                     |
| ------------- | --------------------------- |
| Sort by       | Title (ad\_title) ascending |
| Filter        | Status (statecode) = 0      |

###### View: Inactive Company Holidays

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Title (ad\_title)      | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                     |
| ------------- | --------------------------- |
| Sort by       | Title (ad\_title) ascending |
| Filter        | Status (statecode) = 1      |

###### View: Quick Find Active Company Holidays

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Title (ad\_title)      | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                     |
| ------------- | --------------------------- |
| Sort by       | Title (ad\_title) ascending |
| Filter        | Status (statecode) = 0      |

###### View: Company Holidays Lookup View

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Title (ad\_title)      | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                |
| ------------- | ---------------------- |
| Filter        | Status (statecode) = 0 |

###### View: Company Holidays Advanced Find View

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Title (ad\_title)      | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                     |
| ------------- | --------------------------- |
| Sort by       | Title (ad\_title) ascending |

###### View: Active Company Holidays

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Title (ad\_title)      | 300   |
| 2   | Date (ad\_date)        | 100   |
| 3   | Created On (createdon) | 125   |

| View Controls | Details                     |
| ------------- | --------------------------- |
| Sort by       | Title (ad\_title) ascending |
| Filter        | Status (statecode) = 0      |

#### Leave Approvers (ad\_LeaveApprovers)

| Property            | Value                |
| ------------------- | -------------------- |
| Primary Column      | Title                |
| Description         |                      |
| Entity Set Name     | ad\_leaveapproverses |
| Record Ownership    | User or Team         |
| Auditing            | Disabled             |
| Customizable        | Yes                  |
| Change Tracking     | Disabled             |
| Is Activity         | No                   |
| Quick Create        | Disabled             |
| Connections         | Disabled             |
| Duplicate Detection | Disabled             |
| Mobile Visible      | No                   |
| Introduced Version  | 1.0                  |

##### Columns

| Display Name                | Logical Name         | Name                 | Data type           |
| --------------------------- | -------------------- | -------------------- | ------------------- |
| Leave Approvers             | ad\_leaveapproversid | ad\_LeaveApproversId | Primary Key         |
| Name                        | ad\_name             | ad\_Name             | Lookup              |
| Title (Primary name column) | ad\_title            | ad\_Title            | Single line of text |

###### Leave Approvers (ad\_leaveapproversid)

| Property      | Value                |
| ------------- | -------------------- |
| Display Name  | Leave Approvers      |
| Logical Name  | ad\_leaveapproversid |
| Physical Name | ad\_LeaveApproversId |
| Data Type     | Primary Key          |
| Custom Field  | No                   |
| Auditing      | Disabled             |
| Customizable  | True                 |
| Required      | False                |
| Searchable    | False                |
| Secured       | No                   |
| Filterable    | Yes                  |

###### Name (ad\_name)

| Property      | Value    |
| ------------- | -------- |
| Display Name  | Name     |
| Logical Name  | ad\_name |
| Physical Name | ad\_Name |
| Data Type     | Lookup   |
| Custom Field  | Yes      |
| Auditing      | Disabled |
| Customizable  | True     |
| Required      | False    |
| Searchable    | False    |
| Secured       | No       |
| Filterable    | No       |

###### Title (ad\_title) (Primary name column)

| Property      | Value               |
| ------------- | ------------------- |
| Display Name  | Title               |
| Logical Name  | ad\_title           |
| Physical Name | ad\_Title           |
| Data Type     | Single line of text |
| Custom Field  | Yes                 |
| Auditing      | Enabled             |
| Customizable  | True                |
| Required      | True                |
| Searchable    | True                |
| Secured       | No                  |
| Filterable    | No                  |

##### Forms

| Name        | Type         | Default | State  | Customizable |
| ----------- | ------------ | ------- | ------ | ------------ |
| Information | Card         | No      | Active | Yes          |
| Information | Main         | No      | Active | Yes          |
| Information | Quick Create | No      | Active | Yes          |

###### Form (Card): Information

![Form layout: Information](Dataverse/ad_LeaveApprovers-form-Card-Information.svg)

###### Form (Main): Information

![Form layout: Information](Dataverse/ad_LeaveApprovers-form-Main-Information.svg)

###### Form (Quick Create): Information

![Form layout: Information](Dataverse/ad_LeaveApprovers-form-Quick-Create-Information.svg)

##### Views

| Name                               | Type          | Default | Customizable |
| ---------------------------------- | ------------- | ------- | ------------ |
| Leave Approvers Advanced Find View | Advanced Find | Yes     | Yes          |
| Inactive Leave Approvers           | Public        | No      | Yes          |
| My Leave Approvers                 | My            | Yes     | Yes          |
| Quick Find Active Leave Approvers  | Quick Find    | Yes     | Yes          |
| Leave Approvers Lookup View        | Lookup        | Yes     | Yes          |
| Leave Approvers Associated View    | Associated    | Yes     | Yes          |
| Active Leave Approvers             | Public        | Yes     | Yes          |

###### View: Leave Approvers Advanced Find View

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Title (ad\_title)      | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                     |
| ------------- | --------------------------- |
| Sort by       | Title (ad\_title) ascending |

###### View: Inactive Leave Approvers

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Title (ad\_title)      | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                     |
| ------------- | --------------------------- |
| Sort by       | Title (ad\_title) ascending |
| Filter        | Status (statecode) = 1      |

###### View: Quick Find Active Leave Approvers

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Title (ad\_title)      | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                     |
| ------------- | --------------------------- |
| Sort by       | Title (ad\_title) ascending |
| Filter        | Status (statecode) = 0      |

###### View: Leave Approvers Lookup View

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Title (ad\_title)      | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                |
| ------------- | ---------------------- |
| Filter        | Status (statecode) = 0 |

###### View: Leave Approvers Associated View

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Title (ad\_title)      | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                     |
| ------------- | --------------------------- |
| Sort by       | Title (ad\_title) ascending |
| Filter        | Status (statecode) = 0      |

###### View: Active Leave Approvers

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Title (ad\_title)      | 300   |
| 2   | Name (ad\_name)        | 100   |
| 3   | Created On (createdon) | 125   |

| View Controls | Details                     |
| ------------- | --------------------------- |
| Sort by       | Title (ad\_title) ascending |
| Filter        | Status (statecode) = 0      |

#### Leave Balances (ad\_LeaveBalances)

| Property            | Value               |
| ------------------- | ------------------- |
| Primary Column      | Title               |
| Description         |                     |
| Entity Set Name     | ad\_leavebalanceses |
| Record Ownership    | User or Team        |
| Auditing            | Disabled            |
| Customizable        | Yes                 |
| Change Tracking     | Disabled            |
| Is Activity         | No                  |
| Quick Create        | Disabled            |
| Connections         | Disabled            |
| Duplicate Detection | Disabled            |
| Mobile Visible      | No                  |
| Introduced Version  | 1.0                 |

##### Columns

| Display Name                | Logical Name        | Name                | Data type           |
| --------------------------- | ------------------- | ------------------- | ------------------- |
| Approved                    | ad\_approved        | ad\_Approved        | Whole number        |
| Employee                    | ad\_employee        | ad\_Employee        | Lookup              |
| Leave Balances              | ad\_leavebalancesid | ad\_LeaveBalancesId | Primary Key         |
| Leave Type                  | ad\_leavetype       | ad\_LeaveType       | Lookup              |
| Requested                   | ad\_requested       | ad\_Requested       | Whole number        |
| Title (Primary name column) | ad\_title           | ad\_Title           | Single line of text |

###### Approved (ad\_approved)

| Property      | Value        |
| ------------- | ------------ |
| Display Name  | Approved     |
| Logical Name  | ad\_approved |
| Physical Name | ad\_Approved |
| Data Type     | Whole number |
| Custom Field  | Yes          |
| Auditing      | Enabled      |
| Customizable  | True         |
| Required      | False        |
| Searchable    | False        |
| Secured       | No           |
| Filterable    | No           |

###### Employee (ad\_employee)

| Property      | Value        |
| ------------- | ------------ |
| Display Name  | Employee     |
| Logical Name  | ad\_employee |
| Physical Name | ad\_Employee |
| Data Type     | Lookup       |
| Custom Field  | Yes          |
| Auditing      | Disabled     |
| Customizable  | True         |
| Required      | False        |
| Searchable    | False        |
| Secured       | No           |
| Filterable    | No           |

###### Leave Balances (ad\_leavebalancesid)

| Property      | Value               |
| ------------- | ------------------- |
| Display Name  | Leave Balances      |
| Logical Name  | ad\_leavebalancesid |
| Physical Name | ad\_LeaveBalancesId |
| Data Type     | Primary Key         |
| Custom Field  | No                  |
| Auditing      | Disabled            |
| Customizable  | True                |
| Required      | False               |
| Searchable    | False               |
| Secured       | No                  |
| Filterable    | Yes                 |

###### Leave Type (ad\_leavetype)

| Property      | Value         |
| ------------- | ------------- |
| Display Name  | Leave Type    |
| Logical Name  | ad\_leavetype |
| Physical Name | ad\_LeaveType |
| Data Type     | Lookup        |
| Custom Field  | Yes           |
| Auditing      | Disabled      |
| Customizable  | True          |
| Required      | False         |
| Searchable    | False         |
| Secured       | No            |
| Filterable    | No            |

###### Requested (ad\_requested)

| Property      | Value         |
| ------------- | ------------- |
| Display Name  | Requested     |
| Logical Name  | ad\_requested |
| Physical Name | ad\_Requested |
| Data Type     | Whole number  |
| Custom Field  | Yes           |
| Auditing      | Enabled       |
| Customizable  | True          |
| Required      | False         |
| Searchable    | False         |
| Secured       | No            |
| Filterable    | No            |

###### Title (ad\_title) (Primary name column)

| Property      | Value               |
| ------------- | ------------------- |
| Display Name  | Title               |
| Logical Name  | ad\_title           |
| Physical Name | ad\_Title           |
| Data Type     | Single line of text |
| Custom Field  | Yes                 |
| Auditing      | Enabled             |
| Customizable  | True                |
| Required      | True                |
| Searchable    | True                |
| Secured       | No                  |
| Filterable    | No                  |

##### Forms

| Name        | Type         | Default | State  | Customizable |
| ----------- | ------------ | ------- | ------ | ------------ |
| Information | Quick Create | No      | Active | Yes          |
| Information | Card         | No      | Active | Yes          |
| Information | Main         | No      | Active | Yes          |

###### Form (Quick Create): Information

![Form layout: Information](Dataverse/ad_LeaveBalances-form-Quick-Create-Information.svg)

###### Form (Card): Information

![Form layout: Information](Dataverse/ad_LeaveBalances-form-Card-Information.svg)

###### Form (Main): Information

![Form layout: Information](Dataverse/ad_LeaveBalances-form-Main-Information.svg)

##### Views

| Name                              | Type          | Default | Customizable |
| --------------------------------- | ------------- | ------- | ------------ |
| Active Leave Balances             | Public        | Yes     | Yes          |
| Leave Balances Associated View    | Associated    | Yes     | Yes          |
| My Leave Balances                 | My            | Yes     | Yes          |
| Quick Find Active Leave Balances  | Quick Find    | Yes     | Yes          |
| Leave Balances Lookup View        | Lookup        | Yes     | Yes          |
| Leave Balances Advanced Find View | Advanced Find | Yes     | Yes          |
| Inactive Leave Balances           | Public        | No      | Yes          |

###### View: Active Leave Balances

| \#  | Column                                                | Width |
| --- | ----------------------------------------------------- | ----- |
| 1   | Title (ad\_title)                                     | 300   |
| 2   | Employee (ad\_employee)                               | 100   |
| 3   | Requested (ad\_requested)                             | 100   |
| 4   | Approved (ad\_approved)                               | 100   |
| 5   | Leave Type (ad\_leavetype)                            | 106   |
| 6   | a\_364875a64e1e48f68a8dc31d07bd07f0.ad\_standardhours | 206   |
| 7   | Created On (createdon)                                | 125   |

| View Controls | Details                     |
| ------------- | --------------------------- |
| Sort by       | Title (ad\_title) ascending |
| Filter        | Status (statecode) = 0      |

###### View: Leave Balances Associated View

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Title (ad\_title)      | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                     |
| ------------- | --------------------------- |
| Sort by       | Title (ad\_title) ascending |
| Filter        | Status (statecode) = 0      |

###### View: Quick Find Active Leave Balances

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Title (ad\_title)      | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                     |
| ------------- | --------------------------- |
| Sort by       | Title (ad\_title) ascending |
| Filter        | Status (statecode) = 0      |

###### View: Leave Balances Lookup View

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Title (ad\_title)      | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                |
| ------------- | ---------------------- |
| Filter        | Status (statecode) = 0 |

###### View: Leave Balances Advanced Find View

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Title (ad\_title)      | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                     |
| ------------- | --------------------------- |
| Sort by       | Title (ad\_title) ascending |

###### View: Inactive Leave Balances

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Title (ad\_title)      | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                     |
| ------------- | --------------------------- |
| Sort by       | Title (ad\_title) ascending |
| Filter        | Status (statecode) = 1      |

#### Leave Requests (ad\_LeaveRequests)

| Property            | Value               |
| ------------------- | ------------------- |
| Primary Column      | Title               |
| Description         |                     |
| Entity Set Name     | ad\_leaverequestses |
| Record Ownership    | User or Team        |
| Auditing            | Disabled            |
| Customizable        | Yes                 |
| Change Tracking     | Disabled            |
| Is Activity         | No                  |
| Quick Create        | Disabled            |
| Connections         | Disabled            |
| Duplicate Detection | Disabled            |
| Mobile Visible      | No                  |
| Introduced Version  | 1.0                 |

##### Columns

| Display Name                | Logical Name        | Name                | Data type              |
| --------------------------- | ------------------- | ------------------- | ---------------------- |
| Approval Notes              | ad\_approvalnotes   | ad\_ApprovalNotes   | Multiple lines of text |
| Days                        | ad\_days            | ad\_Days            | Whole number           |
| Detail                      | ad\_detail          | ad\_Detail          | Multiple lines of text |
| Employee                    | ad\_employee        | ad\_Employee        | Lookup                 |
| From                        | ad\_from            | ad\_From            | Date and time          |
| Hours                       | ad\_hours           | ad\_Hours           | Whole number           |
| ID                          | ad\_id              | ad\_ID              | Single line of text    |
| Leave Requests              | ad\_leaverequestsid | ad\_LeaveRequestsId | Primary Key            |
| Leave Status                | ad\_leavestatus     | ad\_LeaveStatus     | picklist               |
| Leave Type                  | ad\_leavetype       | ad\_LeaveType       | Lookup                 |
| Manager                     | ad\_manager         | ad\_Manager         | Lookup                 |
| Title (Primary name column) | ad\_title           | ad\_Title           | Single line of text    |
| To                          | ad\_to              | ad\_To              | Date and time          |

###### Approval Notes (ad\_approvalnotes)

| Property      | Value                  |
| ------------- | ---------------------- |
| Display Name  | Approval Notes         |
| Logical Name  | ad\_approvalnotes      |
| Physical Name | ad\_ApprovalNotes      |
| Data Type     | Multiple lines of text |
| Custom Field  | Yes                    |
| Auditing      | Enabled                |
| Customizable  | True                   |
| Required      | False                  |
| Searchable    | False                  |
| Secured       | No                     |
| Filterable    | No                     |

###### Days (ad\_days)

| Property      | Value        |
| ------------- | ------------ |
| Display Name  | Days         |
| Logical Name  | ad\_days     |
| Physical Name | ad\_Days     |
| Data Type     | Whole number |
| Custom Field  | Yes          |
| Auditing      | Enabled      |
| Customizable  | True         |
| Required      | False        |
| Searchable    | False        |
| Secured       | No           |
| Filterable    | No           |

###### Detail (ad\_detail)

| Property      | Value                  |
| ------------- | ---------------------- |
| Display Name  | Detail                 |
| Logical Name  | ad\_detail             |
| Physical Name | ad\_Detail             |
| Data Type     | Multiple lines of text |
| Custom Field  | Yes                    |
| Auditing      | Enabled                |
| Customizable  | True                   |
| Required      | False                  |
| Searchable    | False                  |
| Secured       | No                     |
| Filterable    | No                     |

###### Employee (ad\_employee)

| Property      | Value        |
| ------------- | ------------ |
| Display Name  | Employee     |
| Logical Name  | ad\_employee |
| Physical Name | ad\_Employee |
| Data Type     | Lookup       |
| Custom Field  | Yes          |
| Auditing      | Disabled     |
| Customizable  | True         |
| Required      | False        |
| Searchable    | False        |
| Secured       | No           |
| Filterable    | No           |

###### From (ad\_from)

| Property      | Value         |
| ------------- | ------------- |
| Display Name  | From          |
| Logical Name  | ad\_from      |
| Physical Name | ad\_From      |
| Data Type     | Date and time |
| Custom Field  | Yes           |
| Auditing      | Enabled       |
| Customizable  | True          |
| Required      | False         |
| Searchable    | False         |
| Secured       | No            |
| Filterable    | No            |

###### Hours (ad\_hours)

| Property      | Value        |
| ------------- | ------------ |
| Display Name  | Hours        |
| Logical Name  | ad\_hours    |
| Physical Name | ad\_Hours    |
| Data Type     | Whole number |
| Custom Field  | Yes          |
| Auditing      | Enabled      |
| Customizable  | True         |
| Required      | False        |
| Searchable    | False        |
| Secured       | No           |
| Filterable    | No           |

###### ID (ad\_id)

| Property      | Value               |
| ------------- | ------------------- |
| Display Name  | ID                  |
| Logical Name  | ad\_id              |
| Physical Name | ad\_ID              |
| Data Type     | Single line of text |
| Custom Field  | Yes                 |
| Auditing      | Enabled             |
| Customizable  | True                |
| Required      | False               |
| Searchable    | False               |
| Secured       | No                  |
| Filterable    | No                  |

###### Leave Requests (ad\_leaverequestsid)

| Property      | Value               |
| ------------- | ------------------- |
| Display Name  | Leave Requests      |
| Logical Name  | ad\_leaverequestsid |
| Physical Name | ad\_LeaveRequestsId |
| Data Type     | Primary Key         |
| Custom Field  | No                  |
| Auditing      | Disabled            |
| Customizable  | True                |
| Required      | False               |
| Searchable    | False               |
| Secured       | No                  |
| Filterable    | Yes                 |

###### Leave Status (ad\_leavestatus)

| Property      | Value           |
| ------------- | --------------- |
| Display Name  | Leave Status    |
| Logical Name  | ad\_leavestatus |
| Physical Name | ad\_LeaveStatus |
| Data Type     | picklist        |
| Custom Field  | Yes             |
| Auditing      | Enabled         |
| Customizable  | True            |
| Required      | False           |
| Searchable    | False           |
| Secured       | No              |
| Filterable    | No              |

###### Leave Type (ad\_leavetype)

| Property      | Value         |
| ------------- | ------------- |
| Display Name  | Leave Type    |
| Logical Name  | ad\_leavetype |
| Physical Name | ad\_LeaveType |
| Data Type     | Lookup        |
| Custom Field  | Yes           |
| Auditing      | Disabled      |
| Customizable  | True          |
| Required      | False         |
| Searchable    | False         |
| Secured       | No            |
| Filterable    | No            |

###### Manager (ad\_manager)

| Property      | Value       |
| ------------- | ----------- |
| Display Name  | Manager     |
| Logical Name  | ad\_manager |
| Physical Name | ad\_Manager |
| Data Type     | Lookup      |
| Custom Field  | Yes         |
| Auditing      | Disabled    |
| Customizable  | True        |
| Required      | False       |
| Searchable    | False       |
| Secured       | No          |
| Filterable    | No          |

###### Title (ad\_title) (Primary name column)

| Property      | Value               |
| ------------- | ------------------- |
| Display Name  | Title               |
| Logical Name  | ad\_title           |
| Physical Name | ad\_Title           |
| Data Type     | Single line of text |
| Custom Field  | Yes                 |
| Auditing      | Enabled             |
| Customizable  | True                |
| Required      | True                |
| Searchable    | True                |
| Secured       | No                  |
| Filterable    | No                  |

###### To (ad\_to)

| Property      | Value         |
| ------------- | ------------- |
| Display Name  | To            |
| Logical Name  | ad\_to        |
| Physical Name | ad\_To        |
| Data Type     | Date and time |
| Custom Field  | Yes           |
| Auditing      | Enabled       |
| Customizable  | True          |
| Required      | False         |
| Searchable    | False         |
| Secured       | No            |
| Filterable    | No            |

##### Forms

| Name        | Type         | Default | State  | Customizable |
| ----------- | ------------ | ------- | ------ | ------------ |
| Information | Card         | No      | Active | Yes          |
| Information | Main         | No      | Active | Yes          |
| Information | Quick Create | No      | Active | Yes          |

###### Form (Card): Information

![Form layout: Information](Dataverse/ad_LeaveRequests-form-Card-Information.svg)

###### Form (Main): Information

![Form layout: Information](Dataverse/ad_LeaveRequests-form-Main-Information.svg)

###### Form (Quick Create): Information

![Form layout: Information](Dataverse/ad_LeaveRequests-form-Quick-Create-Information.svg)

##### Views

| Name                              | Type          | Default | Customizable |
| --------------------------------- | ------------- | ------- | ------------ |
| Quick Find Active Leave Requests  | Quick Find    | Yes     | Yes          |
| Active Leave Requests             | Public        | Yes     | Yes          |
| My Leave Requests                 | My            | Yes     | Yes          |
| Inactive Leave Requests           | Public        | No      | Yes          |
| Leave Requests Advanced Find View | Advanced Find | Yes     | Yes          |
| Leave Requests Associated View    | Associated    | Yes     | Yes          |
| Leave Requests Lookup View        | Lookup        | Yes     | Yes          |

###### View: Quick Find Active Leave Requests

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Title (ad\_title)      | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                     |
| ------------- | --------------------------- |
| Sort by       | Title (ad\_title) ascending |
| Filter        | Status (statecode) = 0      |

###### View: Active Leave Requests

| \#  | Column                             | Width |
| --- | ---------------------------------- | ----- |
| 1   | ID (ad\_id)                        | 100   |
| 2   | Title (ad\_title)                  | 300   |
| 3   | Employee (ad\_employee)            | 100   |
| 4   | Manager (ad\_manager)              | 100   |
| 5   | Leave Type (ad\_leavetype)         | 106   |
| 6   | From (ad\_from)                    | 100   |
| 7   | To (ad\_to)                        | 100   |
| 8   | Days (ad\_days)                    | 100   |
| 9   | Hours (ad\_hours)                  | 100   |
| 10  | Detail (ad\_detail)                | 100   |
| 11  | Leave Status (ad\_leavestatus)     | 112   |
| 12  | Approval Notes (ad\_approvalnotes) | 130   |
| 13  | Created On (createdon)             | 125   |

| View Controls | Details                     |
| ------------- | --------------------------- |
| Sort by       | Title (ad\_title) ascending |
| Filter        | Status (statecode) = 0      |

###### View: Inactive Leave Requests

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Title (ad\_title)      | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                     |
| ------------- | --------------------------- |
| Sort by       | Title (ad\_title) ascending |
| Filter        | Status (statecode) = 1      |

###### View: Leave Requests Advanced Find View

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Title (ad\_title)      | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                     |
| ------------- | --------------------------- |
| Sort by       | Title (ad\_title) ascending |

###### View: Leave Requests Associated View

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Title (ad\_title)      | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                     |
| ------------- | --------------------------- |
| Sort by       | Title (ad\_title) ascending |
| Filter        | Status (statecode) = 0      |

###### View: Leave Requests Lookup View

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Title (ad\_title)      | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                |
| ------------- | ---------------------- |
| Filter        | Status (statecode) = 0 |

#### Leave Types (ad\_LeaveTypes)

| Property            | Value            |
| ------------------- | ---------------- |
| Primary Column      | Title            |
| Description         |                  |
| Entity Set Name     | ad\_leavetypeses |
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

| Display Name                | Logical Name      | Name              | Data type           |
| --------------------------- | ----------------- | ----------------- | ------------------- |
| Leave Types                 | ad\_leavetypesid  | ad\_LeaveTypesId  | Primary Key         |
| Standard Hours              | ad\_standardhours | ad\_StandardHours | Whole number        |
| Title (Primary name column) | ad\_title         | ad\_Title         | Single line of text |

###### Leave Types (ad\_leavetypesid)

| Property      | Value            |
| ------------- | ---------------- |
| Display Name  | Leave Types      |
| Logical Name  | ad\_leavetypesid |
| Physical Name | ad\_LeaveTypesId |
| Data Type     | Primary Key      |
| Custom Field  | No               |
| Auditing      | Disabled         |
| Customizable  | True             |
| Required      | False            |
| Searchable    | False            |
| Secured       | No               |
| Filterable    | Yes              |

###### Standard Hours (ad\_standardhours)

| Property      | Value             |
| ------------- | ----------------- |
| Display Name  | Standard Hours    |
| Logical Name  | ad\_standardhours |
| Physical Name | ad\_StandardHours |
| Data Type     | Whole number      |
| Custom Field  | Yes               |
| Auditing      | Enabled           |
| Customizable  | True              |
| Required      | False             |
| Searchable    | False             |
| Secured       | No                |
| Filterable    | No                |

###### Title (ad\_title) (Primary name column)

| Property      | Value               |
| ------------- | ------------------- |
| Display Name  | Title               |
| Logical Name  | ad\_title           |
| Physical Name | ad\_Title           |
| Data Type     | Single line of text |
| Custom Field  | Yes                 |
| Auditing      | Enabled             |
| Customizable  | True                |
| Required      | True                |
| Searchable    | True                |
| Secured       | No                  |
| Filterable    | No                  |

##### Forms

| Name        | Type         | Default | State  | Customizable |
| ----------- | ------------ | ------- | ------ | ------------ |
| Information | Quick Create | No      | Active | Yes          |
| Information | Card         | No      | Active | Yes          |
| Information | Main         | No      | Active | Yes          |

###### Form (Quick Create): Information

![Form layout: Information](Dataverse/ad_LeaveTypes-form-Quick-Create-Information.svg)

###### Form (Card): Information

![Form layout: Information](Dataverse/ad_LeaveTypes-form-Card-Information.svg)

###### Form (Main): Information

![Form layout: Information](Dataverse/ad_LeaveTypes-form-Main-Information.svg)

##### Views

| Name                           | Type          | Default | Customizable |
| ------------------------------ | ------------- | ------- | ------------ |
| Leave Types Advanced Find View | Advanced Find | Yes     | Yes          |
| Leave Types Associated View    | Associated    | Yes     | Yes          |
| My Leave Types                 | My            | Yes     | Yes          |
| Quick Find Active Leave Types  | Quick Find    | Yes     | Yes          |
| Inactive Leave Types           | Public        | No      | Yes          |
| Leave Types Lookup View        | Lookup        | Yes     | Yes          |
| Active Leave Types             | Public        | Yes     | Yes          |

###### View: Leave Types Advanced Find View

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Title (ad\_title)      | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                     |
| ------------- | --------------------------- |
| Sort by       | Title (ad\_title) ascending |

###### View: Leave Types Associated View

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Title (ad\_title)      | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                     |
| ------------- | --------------------------- |
| Sort by       | Title (ad\_title) ascending |
| Filter        | Status (statecode) = 0      |

###### View: Quick Find Active Leave Types

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Title (ad\_title)      | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                     |
| ------------- | --------------------------- |
| Sort by       | Title (ad\_title) ascending |
| Filter        | Status (statecode) = 0      |

###### View: Inactive Leave Types

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Title (ad\_title)      | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                     |
| ------------- | --------------------------- |
| Sort by       | Title (ad\_title) ascending |
| Filter        | Status (statecode) = 1      |

###### View: Leave Types Lookup View

| \#  | Column                 | Width |
| --- | ---------------------- | ----- |
| 1   | Title (ad\_title)      | 300   |
| 2   | Created On (createdon) | 125   |

| View Controls | Details                |
| ------------- | ---------------------- |
| Filter        | Status (statecode) = 0 |

###### View: Active Leave Types

| \#  | Column                             | Width |
| --- | ---------------------------------- | ----- |
| 1   | Title (ad\_title)                  | 300   |
| 2   | Standard Hours (ad\_standardhours) | 128   |
| 3   | Created On (createdon)             | 125   |

| View Controls | Details                     |
| ------------- | --------------------------- |
| Sort by       | Title (ad\_title) ascending |
| Filter        | Status (statecode) = 0      |

#### User (SystemUser)

| Property            | Value    |
| ------------------- | -------- |
| Primary Column      |          |
| Description         |          |
| Entity Set Name     |          |
| Record Ownership    |          |
| Auditing            | Disabled |
| Customizable        | No       |
| Change Tracking     | Disabled |
| Is Activity         | No       |
| Quick Create        | Disabled |
| Connections         | Disabled |
| Duplicate Detection | Disabled |
| Mobile Visible      | No       |
| Introduced Version  |          |

#### Table Relationships

![Dataverse Table Relationships](dataverse.svg)

## Solution Component Relationships

![Solution Component Relationships](solution-components.svg)

## Solution Component Dependencies

This solution has the following dependencies: 

### Solution: AppModuleWebResources (2.5)

| Property     | Required Component                          | Required By                |
| ------------ | ------------------------------------------- | -------------------------- |
| Display Name | msdyn\_/Images/AppModule\_Default\_Icon.png | Leave Request Management   |
| Type         | Web Resource                                | Model-Driven App           |
| Schema Name  | msdyn\_/Images/AppModule\_Default\_Icon.png | ad\_LeaveRequestManagement |
| Solution     | AppModuleWebResources (2.5)                 |                            |

### Solution: msdyn\_AppFrameworkInfraExtensions (1.0.0.7)

| Property     | Required Component                           | Required By                                                                                       |
| ------------ | -------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| Display Name | AppChannel                                   | parentappmoduleid.uniquename=ad\_LeaveRequestManagement,settingdefinitionid.uniquename=AppChannel |
| Type         | Unknown                                      | Unknown                                                                                           |
| Solution     | msdyn\_AppFrameworkInfraExtensions (1.0.0.7) |                                                                                                   |
