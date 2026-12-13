# Tables

[Back to overview](README.md)

## Data model

```mermaid
erDiagram
    Mailbox ||--o{ csa_csIncident : "sendermailboxid"
    SLA ||--o{ csa_csIncident : "slaid"
    SLA ||--o{ csa_csIncident : "slainvokedid"
    DelegatedAuthorization ||--o{ Team : "delegatedauthorizationid"
```

## Incident

| Property | Value |
|---|---|
| Schema name | `csa_csIncident` |
| Web API name | `csa_csincidents` |
| Ownership | User or team |
| Activity table | Yes |
| Auditing | No |
| Change tracking | No |
| Forms | Information |
| Views | My Incidents, Incident Advanced Find View, My Open Incidents, Closed Incidents, Incident Associated View, Quick Find Active Incidents, All Incidents, Incident Lookup View |

### Columns (48)

_18 standard system columns are not shown. Use `--all-columns` to show them._

| Display name | Logical name | Type | Required | Custom |
|---|---|---|:-:|:-:|
| Activity | `activityid` | Primary key | ✔ |  |
| Activity Additional Parameters | `activityadditionalparams` | Multiple lines of text (8192) |  |  |
| Activity Type | `activitytypecode` | Choice | ✔ |  |
| Actual Duration | `actualdurationminutes` | Whole number |  |  |
| Actual End | `actualend` | Date and time |  |  |
| Actual Start | `actualstart` | Date and time |  |  |
| BCC | `bcc` | Party list |  |  |
| CC | `cc` | Party list |  |  |
| Customers | `customers` | Party list |  |  |
| Date | `csa_date` | Date and time |  | ✔ |
| Date Delivery Last Attempted | `deliverylastattemptedon` | Date and time |  |  |
| Date Sent | `senton` | Date and time |  |  |
| Delay activity processing until | `postponeactivityprocessinguntil` | Date and time |  |  |
| Delivery Priority | `deliveryprioritycode` | Choice |  |  |
| Description | `description` | Multiple lines of text (2000) |  |  |
| Due Date | `scheduledend` | Date and time |  |  |
| Exchange Item ID | `exchangeitemid` | Single line of text (200) |  |  |
| Exchange WebLink | `exchangeweblink` | Single line of text (1250) |  |  |
| From | `from` | Party list |  |  |
| Incident Type | `csa_incidenttype` | Choice |  | ✔ |
| Is Billed | `isbilled` | Yes/No |  |  |
| Is Private | `ismapiprivate` | Yes/No |  |  |
| Is Regular Activity | `isregularactivity` | Yes/No | ✔ |  |
| Is Workflow Created | `isworkflowcreated` | Yes/No |  |  |
| Last On Hold Time | `lastonholdtime` | Date and time |  |  |
| Last SLA applied | `slainvokedid` | Lookup |  |  |
| Left Voice Mail | `leftvoicemail` | Yes/No |  |  |
| Location | `csa_location` | Single line of text (100) |  | ✔ |
| On Hold Time (Minutes) | `onholdtime` | Whole number |  |  |
| Optional Attendees | `optionalattendees` | Party list |  |  |
| Organizer | `organizer` | Party list |  |  |
| Outsource Vendors | `partners` | Party list |  |  |
| Priority | `prioritycode` | Choice |  |  |
| Process | `processid` | Unique identifier |  |  |
| Recurring Instance Type | `instancetypecode` | Choice | ✔ |  |
| Regarding | `regardingobjectid` | Lookup |  |  |
| Required Attendees | `requiredattendees` | Party list |  |  |
| Resources | `resources` | Party list |  |  |
| Scheduled Duration | `scheduleddurationminutes` | Whole number |  |  |
| Sender's Mailbox | `sendermailboxid` | Lookup |  |  |
| Series Id | `seriesid` | Unique identifier |  |  |
| Severity | `csa_severity` | Choice |  | ✔ |
| SLA | `slaid` | Lookup |  |  |
| Social Channel | `community` | Choice |  |  |
| Sort Date | `sortdate` | Date and time |  |  |
| Start Date | `scheduledstart` | Date and time |  |  |
| Subject | `subject` | Single line of text (400) | ✔ |  |
| To | `to` | Party list |  |  |

## Team

| Property | Value |
|---|---|
| Schema name | `Team` |
| Web API name | `teams` |
| Ownership | BusinessOwned |
| Activity table | No |
| Auditing | No |
| Change tracking | Yes |

### Columns (1)

| Display name | Logical name | Type | Required | Custom |
|---|---|---|:-:|:-:|
| - | `issastokenset` | Yes/No |  |  |

## Relationships

| Name | Type | Parent table | Child table | Lookup / intersect | On delete |
|---|---|---|---|---|---|
| `account_csa_csIncidents` | OneToMany | Account | csa_csIncident | `RegardingObjectId` | Cascade |
| `activity_pointer_csa_csIncident` | OneToMany | ActivityPointer | csa_csIncident | `ActivityId` | NoCascade |
| `adx_ad_csa_csIncidents` | OneToMany | Adx_ad | csa_csIncident | `RegardingObjectId` | Cascade |
| `adx_adplacement_csa_csIncidents` | OneToMany | Adx_adplacement | csa_csIncident | `RegardingObjectId` | Cascade |
| `adx_invitation_csa_csIncidents` | OneToMany | adx_invitation | csa_csIncident | `RegardingObjectId` | Cascade |
| `adx_poll_csa_csIncidents` | OneToMany | Adx_poll | csa_csIncident | `RegardingObjectId` | Cascade |
| `adx_polloption_csa_csIncidents` | OneToMany | Adx_polloption | csa_csIncident | `RegardingObjectId` | Cascade |
| `adx_pollplacement_csa_csIncidents` | OneToMany | Adx_pollplacement | csa_csIncident | `RegardingObjectId` | Cascade |
| `adx_pollsubmission_csa_csIncidents` | OneToMany | Adx_pollsubmission | csa_csIncident | `RegardingObjectId` | Cascade |
| `adx_publishingstatetransitionrule_csa_csIncidents` | OneToMany | adx_publishingstatetransitionrule | csa_csIncident | `RegardingObjectId` | Cascade |
| `adx_redirect_csa_csIncidents` | OneToMany | Adx_redirect | csa_csIncident | `RegardingObjectId` | Cascade |
| `adx_shortcut_csa_csIncidents` | OneToMany | adx_shortcut | csa_csIncident | `RegardingObjectId` | Cascade |
| `adx_webpage_csa_csIncidents` | OneToMany | Adx_webpage | csa_csIncident | `RegardingObjectId` | Cascade |
| `adx_website_csa_csIncidents` | OneToMany | Adx_website | csa_csIncident | `RegardingObjectId` | Cascade |
| `contact_csa_csIncidents` | OneToMany | Contact | csa_csIncident | `RegardingObjectId` | Cascade |
| `cr151_option1_csa_csIncidents` | OneToMany | cr151_Option1 | csa_csIncident | `RegardingObjectId` | Cascade |
| `cr151_option2_csa_csIncidents` | OneToMany | cr151_Option2 | csa_csIncident | `RegardingObjectId` | Cascade |
| `csa_csincident_businessunit_owningbusinessunit` | OneToMany | BusinessUnit | csa_csIncident | `OwningBusinessUnit` | NoCascade |
| `csa_csincident_mailbox_sendermailboxid` | OneToMany | Mailbox | csa_csIncident | `SenderMailboxId` | NoCascade |
| `csa_csincident_owner_ownerid` | OneToMany | Owner | csa_csIncident | `OwnerId` | NoCascade |
| `csa_csincident_sla_slaid` | OneToMany | SLA | csa_csIncident | `SLAId` | RemoveLink |
| `csa_csincident_sla_slainvokedid` | OneToMany | SLA | csa_csIncident | `SLAInvokedId` | RemoveLink |
| `csa_csincident_systemuser_createdby` | OneToMany | SystemUser | csa_csIncident | `CreatedBy` | NoCascade |
| `csa_csincident_systemuser_modifiedby` | OneToMany | SystemUser | csa_csIncident | `ModifiedBy` | NoCascade |
| `csa_csincident_systemuser_owninguser` | OneToMany | SystemUser | csa_csIncident | `OwningUser` | NoCascade |
| `csa_csincident_team_owningteam` | OneToMany | Team | csa_csIncident | `OwningTeam` | NoCascade |
| `interactionforemail_csa_csIncidents` | OneToMany | InteractionForEmail | csa_csIncident | `RegardingObjectId` | Cascade |
| `knowledgearticle_csa_csIncidents` | OneToMany | KnowledgeArticle | csa_csIncident | `RegardingObjectId` | Cascade |
| `knowledgebaserecord_csa_csIncidents` | OneToMany | KnowledgeBaseRecord | csa_csIncident | `RegardingObjectId` | Cascade |
| `mspp_adplacement_csa_csIncidents` | OneToMany | mspp_adplacement | csa_csIncident | `RegardingObjectId` | Cascade |
| `mspp_pollplacement_csa_csIncidents` | OneToMany | mspp_pollplacement | csa_csIncident | `RegardingObjectId` | Cascade |
| `mspp_publishingstatetransitionrule_csa_csIncidents` | OneToMany | mspp_publishingstatetransitionrule | csa_csIncident | `RegardingObjectId` | Cascade |
| `mspp_redirect_csa_csIncidents` | OneToMany | mspp_redirect | csa_csIncident | `RegardingObjectId` | Cascade |
| `mspp_shortcut_csa_csIncidents` | OneToMany | mspp_shortcut | csa_csIncident | `RegardingObjectId` | Cascade |
| `mspp_website_csa_csIncidents` | OneToMany | mspp_website | csa_csIncident | `RegardingObjectId` | Cascade |
| `sa_event_csa_csIncidents` | OneToMany | sa_Event | csa_csIncident | `RegardingObjectId` | Cascade |
| `team_delegatedauthorization` | OneToMany | DelegatedAuthorization | Team | `DelegatedAuthorizationId` | Cascade |

---
_Generated by [powerdocu-rs](https://github.com/powerdynamite/powerdocu-rs), a Rust port of [PowerDocu](https://github.com/modery/PowerDocu)._
