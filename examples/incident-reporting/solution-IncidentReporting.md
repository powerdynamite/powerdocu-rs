# IncidentReporting

| Property                   | Details                                                                             |
| -------------------------- | ----------------------------------------------------------------------------------- |
| Status                     | Unmanaged                                                                           |
| Version                    | 1.0.0.4                                                                             |
| Documentation generated at | Sunday, December 13, 2026 8:27 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |

## Publisher Details

| Publisher                      | Details                 |
| ------------------------------ | ----------------------- |
| Name                           | Shaheer                 |
| Email                          |                         |
| CustomizationPrefix            | sa                      |
| CustomizationOptionValuePrefix | 12638                   |
| SupportingWebsiteUrl           | shaheer365.blogspot.com |

Descriptions:

| Language Code | Description |
| ------------- | ----------- |
| 1033          | Shaheer     |

Localized Names:

| Language Code | Description   |
| ------------- | ------------- |
| 1033          | Shaheer Ahmad |

## Statistics

| Component Type                                  | Number of Components |
| ----------------------------------------------- | -------------------- |
| [Canvas App](#canvas-app)                       | 1                    |
| [Entity](#tables)                               | 2                    |
| [Environment Variables](#environment-variables) | 2                    |
| [Model-Driven App](#model-driven-app)           | 1                    |
| [Option Set](#option-sets)                      | 2                    |
| [Site Map](#site-map)                           | 1                    |
| [System Form](#system-form)                     | 1                    |
| [Workflow](#workflow)                           | 1                    |

## Solution Components

This solution contains the following components

### Canvas App

| Canvas App                                                                      |
| ------------------------------------------------------------------------------- |
| [Incedent Reporting](AppDoc%20Incedent%20Reporting/index-Incedent-Reporting.md) |

### Environment Variables

#### Incident Images - SharePoint List

| Property          | Value                                                           |
| ----------------- | --------------------------------------------------------------- |
| Internal Name     | csa\_shared\_sharepointonline\_7d107e7e625d454bb4fcf242b2c1a0bd |
| Type              | Data Source                                                     |
| Default Value     |                                                                 |
| Description       |                                                                 |
| Is Required       | No                                                              |
| Is Customizable   | Yes                                                             |
| IntroducedVersion | 1.0.0.0                                                         |

| Language Code | Name                              | Description |
| ------------- | --------------------------------- | ----------- |
| 1033          | Incident Images - SharePoint List |             |

#### Incident Reporting - SharePoint Site

| Property          | Value                                                           |
| ----------------- | --------------------------------------------------------------- |
| Internal Name     | csa\_shared\_sharepointonline\_c459cc46bfd247029488ddc02494a7ff |
| Type              | Data Source                                                     |
| Default Value     |                                                                 |
| Description       |                                                                 |
| Is Required       | No                                                              |
| Is Customizable   | Yes                                                             |
| IntroducedVersion | 1.0.0.0                                                         |

| Language Code | Name                                 | Description |
| ------------- | ------------------------------------ | ----------- |
| 1033          | Incident Reporting - SharePoint Site |             |

### Model-Driven App

| Model-Driven App                                                                 |
| -------------------------------------------------------------------------------- |
| [Incident Monitoring](MDADoc%20Incident%20Monitoring/mda-Incident-Monitoring.md) |

### Option Sets

#### Incident Type (csa\_incidenttype)

| Property        | Value    |
| --------------- | -------- |
| Type            | picklist |
| Is Global       | Yes      |
| Is Customizable | Yes      |

Options:

| Value     | Label       |
| --------- | ----------- |
| 770250001 | Non-Medical |
| 770250000 | Medical     |

#### Severity (csa\_severity)

| Property        | Value    |
| --------------- | -------- |
| Type            | picklist |
| Is Global       | Yes      |
| Is Customizable | Yes      |

Options:

| Value     | Label  |
| --------- | ------ |
| 770250000 | Low    |
| 770250001 | Medium |
| 770250002 | High   |

### Site Map

| Site Map                |
| ----------------------- |
| csa\_HealthandSafetyApp |

### System Form

| System Form                          |
| ------------------------------------ |
| ea2c2a0d-ff59-ee11-be6f-000d3a45ed19 |

### Tables

#### Incident (csa\_csIncident)

| Property            | Value            |
| ------------------- | ---------------- |
| Primary Column      | Subject          |
| Description         |                  |
| Entity Set Name     | csa\_csincidents |
| Record Ownership    | User or Team     |
| Auditing            | Disabled         |
| Customizable        | Yes              |
| Change Tracking     | Disabled         |
| Is Activity         | Yes              |
| Quick Create        | Disabled         |
| Connections         | Enabled          |
| Duplicate Detection | Enabled          |
| Mobile Visible      | No               |
| Introduced Version  | 5.0.0.0          |

##### Columns

| Display Name                    | Logical Name                    | Name                            | Data type              |
| ------------------------------- | ------------------------------- | ------------------------------- | ---------------------- |
| Activity                        | activityid                      | ActivityId                      | Primary Key            |
| Activity Additional Parameters  | activityadditionalparams        | ActivityAdditionalParams        | Multiple lines of text |
| Activity Type                   | activitytypecode                | ActivityTypeCode                | picklist               |
| Actual Duration                 | actualdurationminutes           | ActualDurationMinutes           | Whole number           |
| Actual End                      | actualend                       | ActualEnd                       | Date and time          |
| Actual Start                    | actualstart                     | ActualStart                     | Date and time          |
| BCC                             | bcc                             | BCC                             | partylist              |
| CC                              | cc                              | CC                              | partylist              |
| Customers                       | customers                       | Customers                       | partylist              |
| Date                            | csa\_date                       | csa\_Date                       | Date and time          |
| Date Delivery Last Attempted    | deliverylastattemptedon         | DeliveryLastAttemptedOn         | Date and time          |
| Date Sent                       | senton                          | SentOn                          | Date and time          |
| Delay activity processing until | postponeactivityprocessinguntil | PostponeActivityProcessingUntil | Date and time          |
| Delivery Priority               | deliveryprioritycode            | DeliveryPriorityCode            | picklist               |
| Description                     | description                     | Description                     | Multiple lines of text |
| Due Date                        | scheduledend                    | ScheduledEnd                    | Date and time          |
| Exchange Item ID                | exchangeitemid                  | ExchangeItemId                  | Single line of text    |
| Exchange WebLink                | exchangeweblink                 | ExchangeWebLink                 | Single line of text    |
| From                            | from                            | From                            | partylist              |
| Incident Type                   | csa\_incidenttype               | csa\_IncidentType               | picklist               |
| Is Billed                       | isbilled                        | IsBilled                        | Yes/No                 |
| Is Private                      | ismapiprivate                   | IsMapiPrivate                   | Yes/No                 |
| Is Regular Activity             | isregularactivity               | IsRegularActivity               | Yes/No                 |
| Is Workflow Created             | isworkflowcreated               | IsWorkflowCreated               | Yes/No                 |
| Last On Hold Time               | lastonholdtime                  | LastOnHoldTime                  | Date and time          |
| Last SLA applied                | slainvokedid                    | SLAInvokedId                    | Lookup                 |
| Left Voice Mail                 | leftvoicemail                   | LeftVoiceMail                   | Yes/No                 |
| Location                        | csa\_location                   | csa\_location                   | Single line of text    |
| On Hold Time (Minutes)          | onholdtime                      | OnHoldTime                      | Whole number           |
| Optional Attendees              | optionalattendees               | OptionalAttendees               | partylist              |
| Organizer                       | organizer                       | Organizer                       | partylist              |
| Outsource Vendors               | partners                        | Partners                        | partylist              |
| Priority                        | prioritycode                    | PriorityCode                    | picklist               |
| Process                         | processid                       | ProcessId                       | uniqueidentifier       |
| Recurring Instance Type         | instancetypecode                | InstanceTypeCode                | picklist               |
| Regarding                       | regardingobjectid               | RegardingObjectId               | Lookup                 |
| Required Attendees              | requiredattendees               | RequiredAttendees               | partylist              |
| Resources                       | resources                       | Resources                       | partylist              |
| Scheduled Duration              | scheduleddurationminutes        | ScheduledDurationMinutes        | Whole number           |
| Sender's Mailbox                | sendermailboxid                 | SenderMailboxId                 | Lookup                 |
| Series Id                       | seriesid                        | SeriesId                        | uniqueidentifier       |
| Severity                        | csa\_severity                   | csa\_Severity                   | picklist               |
| SLA                             | slaid                           | SLAId                           | Lookup                 |
| Social Channel                  | community                       | Community                       | picklist               |
| Sort Date                       | sortdate                        | SortDate                        | Date and time          |
| Start Date                      | scheduledstart                  | ScheduledStart                  | Date and time          |
| Subject (Primary name column)   | subject                         | Subject                         | Single line of text    |
| To                              | to                              | To                              | partylist              |

###### Activity (activityid)

| Property      | Value       |
| ------------- | ----------- |
| Display Name  | Activity    |
| Logical Name  | activityid  |
| Physical Name | ActivityId  |
| Data Type     | Primary Key |
| Custom Field  | No          |
| Auditing      | Disabled    |
| Customizable  | True        |
| Required      | False       |
| Searchable    | False       |
| Secured       | No          |
| Filterable    | Yes         |

###### Activity Additional Parameters (activityadditionalparams)

| Property      | Value                          |
| ------------- | ------------------------------ |
| Display Name  | Activity Additional Parameters |
| Logical Name  | activityadditionalparams       |
| Physical Name | ActivityAdditionalParams       |
| Data Type     | Multiple lines of text         |
| Custom Field  | No                             |
| Auditing      | Disabled                       |
| Customizable  | True                           |
| Required      | False                          |
| Searchable    | False                          |
| Secured       | No                             |
| Filterable    | No                             |

###### Activity Type (activitytypecode)

| Property      | Value            |
| ------------- | ---------------- |
| Display Name  | Activity Type    |
| Logical Name  | activitytypecode |
| Physical Name | ActivityTypeCode |
| Data Type     | picklist         |
| Custom Field  | No               |
| Auditing      | Enabled          |
| Customizable  | True             |
| Required      | False            |
| Searchable    | False            |
| Secured       | No               |
| Filterable    | No               |

###### Actual Duration (actualdurationminutes)

| Property      | Value                 |
| ------------- | --------------------- |
| Display Name  | Actual Duration       |
| Logical Name  | actualdurationminutes |
| Physical Name | ActualDurationMinutes |
| Data Type     | Whole number          |
| Custom Field  | No                    |
| Auditing      | Enabled               |
| Customizable  | True                  |
| Required      | False                 |
| Searchable    | False                 |
| Secured       | No                    |
| Filterable    | No                    |

###### Actual End (actualend)

| Property      | Value         |
| ------------- | ------------- |
| Display Name  | Actual End    |
| Logical Name  | actualend     |
| Physical Name | ActualEnd     |
| Data Type     | Date and time |
| Custom Field  | No            |
| Auditing      | Enabled       |
| Customizable  | True          |
| Required      | False         |
| Searchable    | False         |
| Secured       | No            |
| Filterable    | No            |

###### Actual Start (actualstart)

| Property      | Value         |
| ------------- | ------------- |
| Display Name  | Actual Start  |
| Logical Name  | actualstart   |
| Physical Name | ActualStart   |
| Data Type     | Date and time |
| Custom Field  | No            |
| Auditing      | Enabled       |
| Customizable  | True          |
| Required      | False         |
| Searchable    | False         |
| Secured       | No            |
| Filterable    | No            |

###### BCC (bcc)

| Property      | Value     |
| ------------- | --------- |
| Display Name  | BCC       |
| Logical Name  | bcc       |
| Physical Name | BCC       |
| Data Type     | partylist |
| Custom Field  | No        |
| Auditing      | Enabled   |
| Customizable  | True      |
| Required      | False     |
| Searchable    | False     |
| Secured       | No        |
| Filterable    | No        |

###### CC (cc)

| Property      | Value     |
| ------------- | --------- |
| Display Name  | CC        |
| Logical Name  | cc        |
| Physical Name | CC        |
| Data Type     | partylist |
| Custom Field  | No        |
| Auditing      | Enabled   |
| Customizable  | True      |
| Required      | False     |
| Searchable    | False     |
| Secured       | No        |
| Filterable    | No        |

###### Customers (customers)

| Property      | Value     |
| ------------- | --------- |
| Display Name  | Customers |
| Logical Name  | customers |
| Physical Name | Customers |
| Data Type     | partylist |
| Custom Field  | No        |
| Auditing      | Enabled   |
| Customizable  | True      |
| Required      | False     |
| Searchable    | False     |
| Secured       | No        |
| Filterable    | No        |

###### Date (csa\_date)

| Property      | Value         |
| ------------- | ------------- |
| Display Name  | Date          |
| Logical Name  | csa\_date     |
| Physical Name | csa\_Date     |
| Data Type     | Date and time |
| Custom Field  | Yes           |
| Auditing      | Enabled       |
| Customizable  | True          |
| Required      | False         |
| Searchable    | False         |
| Secured       | No            |
| Filterable    | No            |

###### Date Delivery Last Attempted (deliverylastattemptedon)

| Property      | Value                        |
| ------------- | ---------------------------- |
| Display Name  | Date Delivery Last Attempted |
| Logical Name  | deliverylastattemptedon      |
| Physical Name | DeliveryLastAttemptedOn      |
| Data Type     | Date and time                |
| Custom Field  | No                           |
| Auditing      | Enabled                      |
| Customizable  | True                         |
| Required      | False                        |
| Searchable    | False                        |
| Secured       | No                           |
| Filterable    | No                           |

###### Date Sent (senton)

| Property      | Value         |
| ------------- | ------------- |
| Display Name  | Date Sent     |
| Logical Name  | senton        |
| Physical Name | SentOn        |
| Data Type     | Date and time |
| Custom Field  | No            |
| Auditing      | Enabled       |
| Customizable  | True          |
| Required      | False         |
| Searchable    | False         |
| Secured       | No            |
| Filterable    | No            |

###### Delay activity processing until (postponeactivityprocessinguntil)

| Property      | Value                           |
| ------------- | ------------------------------- |
| Display Name  | Delay activity processing until |
| Logical Name  | postponeactivityprocessinguntil |
| Physical Name | PostponeActivityProcessingUntil |
| Data Type     | Date and time                   |
| Custom Field  | No                              |
| Auditing      | Enabled                         |
| Customizable  | True                            |
| Required      | False                           |
| Searchable    | False                           |
| Secured       | No                              |
| Filterable    | No                              |

###### Delivery Priority (deliveryprioritycode)

| Property      | Value                |
| ------------- | -------------------- |
| Display Name  | Delivery Priority    |
| Logical Name  | deliveryprioritycode |
| Physical Name | DeliveryPriorityCode |
| Data Type     | picklist             |
| Custom Field  | No                   |
| Auditing      | Enabled              |
| Customizable  | True                 |
| Required      | False                |
| Searchable    | False                |
| Secured       | No                   |
| Filterable    | No                   |

###### Description (description)

| Property      | Value                  |
| ------------- | ---------------------- |
| Display Name  | Description            |
| Logical Name  | description            |
| Physical Name | Description            |
| Data Type     | Multiple lines of text |
| Custom Field  | No                     |
| Auditing      | Enabled                |
| Customizable  | True                   |
| Required      | False                  |
| Searchable    | False                  |
| Secured       | No                     |
| Filterable    | No                     |

###### Due Date (scheduledend)

| Property      | Value         |
| ------------- | ------------- |
| Display Name  | Due Date      |
| Logical Name  | scheduledend  |
| Physical Name | ScheduledEnd  |
| Data Type     | Date and time |
| Custom Field  | No            |
| Auditing      | Enabled       |
| Customizable  | True          |
| Required      | False         |
| Searchable    | False         |
| Secured       | No            |
| Filterable    | No            |

###### Exchange Item ID (exchangeitemid)

| Property      | Value               |
| ------------- | ------------------- |
| Display Name  | Exchange Item ID    |
| Logical Name  | exchangeitemid      |
| Physical Name | ExchangeItemId      |
| Data Type     | Single line of text |
| Custom Field  | No                  |
| Auditing      | Enabled             |
| Customizable  | True                |
| Required      | False               |
| Searchable    | False               |
| Secured       | No                  |
| Filterable    | No                  |

###### Exchange WebLink (exchangeweblink)

| Property      | Value               |
| ------------- | ------------------- |
| Display Name  | Exchange WebLink    |
| Logical Name  | exchangeweblink     |
| Physical Name | ExchangeWebLink     |
| Data Type     | Single line of text |
| Custom Field  | No                  |
| Auditing      | Enabled             |
| Customizable  | True                |
| Required      | False               |
| Searchable    | False               |
| Secured       | No                  |
| Filterable    | No                  |

###### From (from)

| Property      | Value     |
| ------------- | --------- |
| Display Name  | From      |
| Logical Name  | from      |
| Physical Name | From      |
| Data Type     | partylist |
| Custom Field  | No        |
| Auditing      | Enabled   |
| Customizable  | True      |
| Required      | False     |
| Searchable    | False     |
| Secured       | No        |
| Filterable    | No        |

###### Incident Type (csa\_incidenttype)

| Property      | Value             |
| ------------- | ----------------- |
| Display Name  | Incident Type     |
| Logical Name  | csa\_incidenttype |
| Physical Name | csa\_IncidentType |
| Data Type     | picklist          |
| Custom Field  | Yes               |
| Auditing      | Enabled           |
| Customizable  | True              |
| Required      | False             |
| Searchable    | False             |
| Secured       | No                |
| Filterable    | No                |

###### Is Billed (isbilled)

| Property      | Value     |
| ------------- | --------- |
| Display Name  | Is Billed |
| Logical Name  | isbilled  |
| Physical Name | IsBilled  |
| Data Type     | Yes/No    |
| Custom Field  | No        |
| Auditing      | Enabled   |
| Customizable  | True      |
| Required      | False     |
| Searchable    | False     |
| Secured       | No        |
| Filterable    | No        |

###### Is Private (ismapiprivate)

| Property      | Value         |
| ------------- | ------------- |
| Display Name  | Is Private    |
| Logical Name  | ismapiprivate |
| Physical Name | IsMapiPrivate |
| Data Type     | Yes/No        |
| Custom Field  | No            |
| Auditing      | Enabled       |
| Customizable  | True          |
| Required      | False         |
| Searchable    | False         |
| Secured       | No            |
| Filterable    | No            |

###### Is Regular Activity (isregularactivity)

| Property      | Value               |
| ------------- | ------------------- |
| Display Name  | Is Regular Activity |
| Logical Name  | isregularactivity   |
| Physical Name | IsRegularActivity   |
| Data Type     | Yes/No              |
| Custom Field  | No                  |
| Auditing      | Enabled             |
| Customizable  | True                |
| Required      | False               |
| Searchable    | False               |
| Secured       | No                  |
| Filterable    | No                  |

###### Is Workflow Created (isworkflowcreated)

| Property      | Value               |
| ------------- | ------------------- |
| Display Name  | Is Workflow Created |
| Logical Name  | isworkflowcreated   |
| Physical Name | IsWorkflowCreated   |
| Data Type     | Yes/No              |
| Custom Field  | No                  |
| Auditing      | Enabled             |
| Customizable  | True                |
| Required      | False               |
| Searchable    | False               |
| Secured       | No                  |
| Filterable    | No                  |

###### Last On Hold Time (lastonholdtime)

| Property      | Value             |
| ------------- | ----------------- |
| Display Name  | Last On Hold Time |
| Logical Name  | lastonholdtime    |
| Physical Name | LastOnHoldTime    |
| Data Type     | Date and time     |
| Custom Field  | No                |
| Auditing      | Enabled           |
| Customizable  | True              |
| Required      | False             |
| Searchable    | False             |
| Secured       | No                |
| Filterable    | No                |

###### Last SLA applied (slainvokedid)

| Property      | Value            |
| ------------- | ---------------- |
| Display Name  | Last SLA applied |
| Logical Name  | slainvokedid     |
| Physical Name | SLAInvokedId     |
| Data Type     | Lookup           |
| Custom Field  | No               |
| Auditing      | Enabled          |
| Customizable  | True             |
| Required      | False            |
| Searchable    | False            |
| Secured       | No               |
| Filterable    | No               |

###### Left Voice Mail (leftvoicemail)

| Property      | Value           |
| ------------- | --------------- |
| Display Name  | Left Voice Mail |
| Logical Name  | leftvoicemail   |
| Physical Name | LeftVoiceMail   |
| Data Type     | Yes/No          |
| Custom Field  | No              |
| Auditing      | Enabled         |
| Customizable  | True            |
| Required      | False           |
| Searchable    | False           |
| Secured       | No              |
| Filterable    | No              |

###### Location (csa\_location)

| Property      | Value               |
| ------------- | ------------------- |
| Display Name  | Location            |
| Logical Name  | csa\_location       |
| Physical Name | csa\_location       |
| Data Type     | Single line of text |
| Custom Field  | Yes                 |
| Auditing      | Enabled             |
| Customizable  | True                |
| Required      | False               |
| Searchable    | False               |
| Secured       | No                  |
| Filterable    | No                  |

###### On Hold Time (Minutes) (onholdtime)

| Property      | Value                  |
| ------------- | ---------------------- |
| Display Name  | On Hold Time (Minutes) |
| Logical Name  | onholdtime             |
| Physical Name | OnHoldTime             |
| Data Type     | Whole number           |
| Custom Field  | No                     |
| Auditing      | Enabled                |
| Customizable  | True                   |
| Required      | False                  |
| Searchable    | False                  |
| Secured       | No                     |
| Filterable    | No                     |

###### Optional Attendees (optionalattendees)

| Property      | Value              |
| ------------- | ------------------ |
| Display Name  | Optional Attendees |
| Logical Name  | optionalattendees  |
| Physical Name | OptionalAttendees  |
| Data Type     | partylist          |
| Custom Field  | No                 |
| Auditing      | Enabled            |
| Customizable  | True               |
| Required      | False              |
| Searchable    | False              |
| Secured       | No                 |
| Filterable    | No                 |

###### Organizer (organizer)

| Property      | Value     |
| ------------- | --------- |
| Display Name  | Organizer |
| Logical Name  | organizer |
| Physical Name | Organizer |
| Data Type     | partylist |
| Custom Field  | No        |
| Auditing      | Enabled   |
| Customizable  | True      |
| Required      | False     |
| Searchable    | False     |
| Secured       | No        |
| Filterable    | No        |

###### Outsource Vendors (partners)

| Property      | Value             |
| ------------- | ----------------- |
| Display Name  | Outsource Vendors |
| Logical Name  | partners          |
| Physical Name | Partners          |
| Data Type     | partylist         |
| Custom Field  | No                |
| Auditing      | Enabled           |
| Customizable  | True              |
| Required      | False             |
| Searchable    | False             |
| Secured       | No                |
| Filterable    | No                |

###### Priority (prioritycode)

| Property      | Value        |
| ------------- | ------------ |
| Display Name  | Priority     |
| Logical Name  | prioritycode |
| Physical Name | PriorityCode |
| Data Type     | picklist     |
| Custom Field  | No           |
| Auditing      | Enabled      |
| Customizable  | True         |
| Required      | False        |
| Searchable    | False        |
| Secured       | No           |
| Filterable    | No           |

###### Process (processid)

| Property      | Value            |
| ------------- | ---------------- |
| Display Name  | Process          |
| Logical Name  | processid        |
| Physical Name | ProcessId        |
| Data Type     | uniqueidentifier |
| Custom Field  | No               |
| Auditing      | Enabled          |
| Customizable  | True             |
| Required      | False            |
| Searchable    | False            |
| Secured       | No               |
| Filterable    | No               |

###### Recurring Instance Type (instancetypecode)

| Property      | Value                   |
| ------------- | ----------------------- |
| Display Name  | Recurring Instance Type |
| Logical Name  | instancetypecode        |
| Physical Name | InstanceTypeCode        |
| Data Type     | picklist                |
| Custom Field  | No                      |
| Auditing      | Enabled                 |
| Customizable  | True                    |
| Required      | False                   |
| Searchable    | False                   |
| Secured       | No                      |
| Filterable    | No                      |

###### Regarding (regardingobjectid)

| Property      | Value             |
| ------------- | ----------------- |
| Display Name  | Regarding         |
| Logical Name  | regardingobjectid |
| Physical Name | RegardingObjectId |
| Data Type     | Lookup            |
| Custom Field  | No                |
| Auditing      | Enabled           |
| Customizable  | True              |
| Required      | False             |
| Searchable    | False             |
| Secured       | No                |
| Filterable    | No                |

###### Required Attendees (requiredattendees)

| Property      | Value              |
| ------------- | ------------------ |
| Display Name  | Required Attendees |
| Logical Name  | requiredattendees  |
| Physical Name | RequiredAttendees  |
| Data Type     | partylist          |
| Custom Field  | No                 |
| Auditing      | Enabled            |
| Customizable  | True               |
| Required      | False              |
| Searchable    | False              |
| Secured       | No                 |
| Filterable    | No                 |

###### Resources (resources)

| Property      | Value     |
| ------------- | --------- |
| Display Name  | Resources |
| Logical Name  | resources |
| Physical Name | Resources |
| Data Type     | partylist |
| Custom Field  | No        |
| Auditing      | Enabled   |
| Customizable  | True      |
| Required      | False     |
| Searchable    | False     |
| Secured       | No        |
| Filterable    | No        |

###### Scheduled Duration (scheduleddurationminutes)

| Property      | Value                    |
| ------------- | ------------------------ |
| Display Name  | Scheduled Duration       |
| Logical Name  | scheduleddurationminutes |
| Physical Name | ScheduledDurationMinutes |
| Data Type     | Whole number             |
| Custom Field  | No                       |
| Auditing      | Enabled                  |
| Customizable  | True                     |
| Required      | False                    |
| Searchable    | False                    |
| Secured       | No                       |
| Filterable    | No                       |

###### Sender's Mailbox (sendermailboxid)

| Property      | Value            |
| ------------- | ---------------- |
| Display Name  | Sender's Mailbox |
| Logical Name  | sendermailboxid  |
| Physical Name | SenderMailboxId  |
| Data Type     | Lookup           |
| Custom Field  | No               |
| Auditing      | Enabled          |
| Customizable  | True             |
| Required      | False            |
| Searchable    | False            |
| Secured       | No               |
| Filterable    | No               |

###### Series Id (seriesid)

| Property      | Value            |
| ------------- | ---------------- |
| Display Name  | Series Id        |
| Logical Name  | seriesid         |
| Physical Name | SeriesId         |
| Data Type     | uniqueidentifier |
| Custom Field  | No               |
| Auditing      | Disabled         |
| Customizable  | True             |
| Required      | False            |
| Searchable    | False            |
| Secured       | No               |
| Filterable    | No               |

###### Severity (csa\_severity)

| Property      | Value         |
| ------------- | ------------- |
| Display Name  | Severity      |
| Logical Name  | csa\_severity |
| Physical Name | csa\_Severity |
| Data Type     | picklist      |
| Custom Field  | Yes           |
| Auditing      | Enabled       |
| Customizable  | True          |
| Required      | False         |
| Searchable    | False         |
| Secured       | No            |
| Filterable    | No            |

###### SLA (slaid)

| Property      | Value   |
| ------------- | ------- |
| Display Name  | SLA     |
| Logical Name  | slaid   |
| Physical Name | SLAId   |
| Data Type     | Lookup  |
| Custom Field  | No      |
| Auditing      | Enabled |
| Customizable  | True    |
| Required      | False   |
| Searchable    | False   |
| Secured       | No      |
| Filterable    | No      |

###### Social Channel (community)

| Property      | Value          |
| ------------- | -------------- |
| Display Name  | Social Channel |
| Logical Name  | community      |
| Physical Name | Community      |
| Data Type     | picklist       |
| Custom Field  | No             |
| Auditing      | Enabled        |
| Customizable  | True           |
| Required      | False          |
| Searchable    | False          |
| Secured       | No             |
| Filterable    | No             |

###### Sort Date (sortdate)

| Property      | Value         |
| ------------- | ------------- |
| Display Name  | Sort Date     |
| Logical Name  | sortdate      |
| Physical Name | SortDate      |
| Data Type     | Date and time |
| Custom Field  | No            |
| Auditing      | Enabled       |
| Customizable  | True          |
| Required      | False         |
| Searchable    | False         |
| Secured       | No            |
| Filterable    | No            |

###### Start Date (scheduledstart)

| Property      | Value          |
| ------------- | -------------- |
| Display Name  | Start Date     |
| Logical Name  | scheduledstart |
| Physical Name | ScheduledStart |
| Data Type     | Date and time  |
| Custom Field  | No             |
| Auditing      | Enabled        |
| Customizable  | True           |
| Required      | False          |
| Searchable    | False          |
| Secured       | No             |
| Filterable    | No             |

###### Subject (subject) (Primary name column)

| Property      | Value               |
| ------------- | ------------------- |
| Display Name  | Subject             |
| Logical Name  | subject             |
| Physical Name | Subject             |
| Data Type     | Single line of text |
| Custom Field  | No                  |
| Auditing      | Enabled             |
| Customizable  | True                |
| Required      | True                |
| Searchable    | True                |
| Secured       | No                  |
| Filterable    | No                  |

###### To (to)

| Property      | Value     |
| ------------- | --------- |
| Display Name  | To        |
| Logical Name  | to        |
| Physical Name | To        |
| Data Type     | partylist |
| Custom Field  | No        |
| Auditing      | Enabled   |
| Customizable  | True      |
| Required      | False     |
| Searchable    | False     |
| Secured       | No        |
| Filterable    | No        |

##### Forms

| Name        | Type         | Default | State  | Customizable |
| ----------- | ------------ | ------- | ------ | ------------ |
| Information | Card         | No      | Active | Yes          |
| Information | Main         | No      | Active | Yes          |
| Information | Quick Create | No      | Active | Yes          |

###### Form (Card): Information

![Form layout: Information](Dataverse/csa_csIncident-form-Card-Information.svg)

###### Form (Main): Information

![Form layout: Information](Dataverse/csa_csIncident-form-Main-Information.svg)

###### Form (Quick Create): Information

![Form layout: Information](Dataverse/csa_csIncident-form-Quick-Create-Information.svg)

##### Views

| Name                        | Type          | Default | Customizable |
| --------------------------- | ------------- | ------- | ------------ |
| My Incidents                | My            | Yes     | Yes          |
| Incident Advanced Find View | Advanced Find | Yes     | Yes          |
| My Open Incidents           | Public        | Yes     | Yes          |
| Closed Incidents            | Public        | No      | Yes          |
| Incident Associated View    | Associated    | Yes     | Yes          |
| Quick Find Active Incidents | Quick Find    | Yes     | Yes          |
| All Incidents               | Public        | No      | Yes          |
| Incident Lookup View        | Lookup        | Yes     | Yes          |

###### View: Incident Advanced Find View

| \#  | Column                  | Width |
| --- | ----------------------- | ----- |
| 1   | Subject (subject)       | 300   |
| 2   | Reported On (createdon) | 125   |

| View Controls | Details                     |
| ------------- | --------------------------- |
| Sort by       | Subject (subject) ascending |

###### View: My Open Incidents

| \#  | Column                            | Width |
| --- | --------------------------------- | ----- |
| 1   | Subject (subject)                 | 300   |
| 2   | Assigned to (ownerid)             | 107   |
| 3   | Incident Type (csa\_incidenttype) | 118   |
| 4   | Severity (csa\_severity)          | 100   |
| 5   | Reported On (createdon)           | 125   |

| View Controls | Details                        |
| ------------- | ------------------------------ |
| Sort by       | Subject (subject) ascending    |
| Filter        | Activity Status (statecode) in |

###### View: Closed Incidents

| \#  | Column                            | Width |
| --- | --------------------------------- | ----- |
| 1   | Subject (subject)                 | 300   |
| 2   | Assigned to (ownerid)             | 107   |
| 3   | Incident Type (csa\_incidenttype) | 118   |
| 4   | Severity (csa\_severity)          | 100   |
| 5   | Reported On (createdon)           | 125   |

| View Controls | Details                        |
| ------------- | ------------------------------ |
| Sort by       | Subject (subject) ascending    |
| Filter        | Activity Status (statecode) in |

###### View: Incident Associated View

| \#  | Column                  | Width |
| --- | ----------------------- | ----- |
| 1   | Subject (subject)       | 300   |
| 2   | Reported On (createdon) | 125   |

| View Controls | Details                        |
| ------------- | ------------------------------ |
| Sort by       | Subject (subject) ascending    |
| Filter        | Activity Status (statecode) in |

###### View: Quick Find Active Incidents

| \#  | Column                  | Width |
| --- | ----------------------- | ----- |
| 1   | Subject (subject)       | 300   |
| 2   | Reported On (createdon) | 125   |

| View Controls | Details                     |
| ------------- | --------------------------- |
| Sort by       | Subject (subject) ascending |
| Filter        | Subject (subject) like {0}  |

###### View: All Incidents

| \#  | Column                            | Width |
| --- | --------------------------------- | ----- |
| 1   | Subject (subject)                 | 300   |
| 2   | Assigned to (ownerid)             | 107   |
| 3   | Incident Type (csa\_incidenttype) | 118   |
| 4   | Severity (csa\_severity)          | 100   |
| 5   | Reported On (createdon)           | 125   |

| View Controls | Details                                 |
| ------------- | --------------------------------------- |
| Sort by       | Subject (subject) ascending             |
| Filter        | Activity Status (statecode) is not null |

###### View: Incident Lookup View

| \#  | Column                            | Width |
| --- | --------------------------------- | ----- |
| 1   | Subject (subject)                 | 300   |
| 2   | Incident Type (csa\_incidenttype) | 118   |
| 3   | Location (csa\_location)          | 100   |
| 4   | Date (csa\_date)                  | 100   |
| 5   | Description (description)         | 106   |

| View Controls | Details                        |
| ------------- | ------------------------------ |
| Filter        | Activity Status (statecode) in |

#### Team (Team)

| Property            | Value         |
| ------------------- | ------------- |
| Primary Column      |               |
| Description         |               |
| Entity Set Name     | teams         |
| Record Ownership    | BusinessOwned |
| Auditing            | Disabled      |
| Customizable        | No            |
| Change Tracking     | Enabled       |
| Is Activity         | No            |
| Quick Create        | Disabled      |
| Connections         | Enabled       |
| Duplicate Detection | Disabled      |
| Mobile Visible      | No            |
| Introduced Version  | 5.0.0.0       |

##### Columns

| Display Name | Logical Name  | Name          | Data type |
| ------------ | ------------- | ------------- | --------- |
|              | issastokenset | IsSasTokenSet | Yes/No    |

###### issastokenset

| Property      | Value         |
| ------------- | ------------- |
| Display Name  |               |
| Logical Name  | issastokenset |
| Physical Name | IsSasTokenSet |
| Data Type     | Yes/No        |
| Custom Field  | No            |
| Auditing      | Disabled      |
| Customizable  | False         |
| Required      | False         |
| Searchable    | False         |
| Secured       | No            |
| Filterable    | No            |

#### Table Relationships

![Dataverse Table Relationships](dataverse.svg)

### Workflow

| Name                                                                           | Trigger Type                                                              | Flow Type  |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------- | ---------- |
| [IncidentAssignment](FlowDoc%20IncidentAssignment/index-IncidentAssignment.md) | When\_a\_row\_is\_added,\_modified\_or\_deleted: OpenApiConnectionWebhook | Cloud Flow |

## Solution Component Relationships

![Solution Component Relationships](solution-components.svg)

## Solution Component Dependencies

This solution has the following dependencies: 

### Solution: AppModuleWebResources (2.5)

| Property     | Required Component                          | Required By             |
| ------------ | ------------------------------------------- | ----------------------- |
| Display Name | msdyn\_/Images/AppModule\_Default\_Icon.png | Incident Monitoring     |
| Type         | Web Resource                                | Model-Driven App        |
| Schema Name  | msdyn\_/Images/AppModule\_Default\_Icon.png | csa\_HealthandSafetyApp |
| Solution     | AppModuleWebResources (2.5)                 |                         |

### Solution: MobileOfflineMembership (1.0.0.3)

| Property     | Required Component                 | Required By |
| ------------ | ---------------------------------- | ----------- |
| Display Name | TeamMobileOfflineProfileMembership | Team        |
| Type         | Entity                             | Entity      |
| Schema Name  | teammobileofflineprofilemembership | team        |
| Solution     | MobileOfflineMembership (1.0.0.3)  |             |

### Solution: PowerPages\_AppResources (1.0.2308.1)

| Property     | Required Component                    | Required By             |
| ------------ | ------------------------------------- | ----------------------- |
| Display Name | mspp\_entity\_permissions.svg         |                         |
| Type         | Web Resource                          | Site Map                |
| Schema Name  | mspp\_entity\_permissions.svg         | csa\_HealthandSafetyApp |
| Solution     | PowerPages\_AppResources (1.0.2308.1) |                         |
