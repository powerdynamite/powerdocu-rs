# Leave Request Management

Solution: [LeaveRequestTemplateDataverse](../solution-LeaveRequestTemplateDataverse.md)

| Property                   | Value                                                                               |
| -------------------------- | ----------------------------------------------------------------------------------- |
| Unique Name                | ad\_LeaveRequestManagement                                                          |
| Display Name               | Leave Request Management                                                            |
| Description                |                                                                                     |
| Version                    | 1.0.0.0                                                                             |
| Status                     | Active                                                                              |
| Form Factor                | Web                                                                                 |
| Client Type                | Unified Interface                                                                   |
| Documentation generated at | Sunday, December 13, 2026 8:27 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |

## Security Roles

This app has 2 security role(s) assigned.

| Role Name                                                                                                                      | Role ID                              |
| ------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------ |
| [System Administrator](../solution-LeaveRequestTemplateDataverse.md#system-administrator-627090ff-40a3-4053-8790-584edc5be201) | 627090ff-40a3-4053-8790-584edc5be201 |
| [System Customizer](../solution-LeaveRequestTemplateDataverse.md#system-customizer-119f245c-3cc8-4b62-b31c-d1a046ced15d)       | 119f245c-3cc8-4b62-b31c-d1a046ced15d |

## Navigation (Site Map)

| Property           | Value |
| ------------------ | ----- |
| Show Home          | True  |
| Show Pinned        | True  |
| Show Recents       | True  |
| Collapsible Groups | False |

![Site Map](sitemap-Leave-Request-Management.svg)

### Area: Area1

#### Group: Reference Tables

| Navigation Item   | Target                                                                                                         |
| ----------------- | -------------------------------------------------------------------------------------------------------------- |
| subarea\_1f0570ae | [Table: ad\_companyholidays](../solution-LeaveRequestTemplateDataverse.md#company-holidays-ad_companyholidays) |
| subarea\_3b08d061 | [Table: ad\_leaveapprovers](../solution-LeaveRequestTemplateDataverse.md#leave-approvers-ad_leaveapprovers)    |
| subarea\_e0a30be2 | [Table: ad\_leavebalances](../solution-LeaveRequestTemplateDataverse.md#leave-balances-ad_leavebalances)       |
| subarea\_80566917 | [Table: ad\_leavetypes](../solution-LeaveRequestTemplateDataverse.md#leave-types-ad_leavetypes)                |

#### Group: Manage Data

| Navigation Item   | Target                                                                                                   |
| ----------------- | -------------------------------------------------------------------------------------------------------- |
| subarea\_1ed54b97 | [Table: ad\_leaverequests](../solution-LeaveRequestTemplateDataverse.md#leave-requests-ad_leaverequests) |

## Tables

This app includes 5 table(s).

| Display Name                                                                                         | Schema Name         |
| ---------------------------------------------------------------------------------------------------- | ------------------- |
| [Company Holidays](../solution-LeaveRequestTemplateDataverse.md#company-holidays-ad_companyholidays) | ad\_companyholidays |
| [Leave Approvers](../solution-LeaveRequestTemplateDataverse.md#leave-approvers-ad_leaveapprovers)    | ad\_leaveapprovers  |
| [Leave Balances](../solution-LeaveRequestTemplateDataverse.md#leave-balances-ad_leavebalances)       | ad\_leavebalances   |
| [Leave Requests](../solution-LeaveRequestTemplateDataverse.md#leave-requests-ad_leaverequests)       | ad\_leaverequests   |
| [Leave Types](../solution-LeaveRequestTemplateDataverse.md#leave-types-ad_leavetypes)                | ad\_leavetypes      |

## App Settings

| Setting    | Value | Customizable |
| ---------- | ----- | ------------ |
| AppChannel | 1     | Yes          |
