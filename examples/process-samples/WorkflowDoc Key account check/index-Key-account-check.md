# Key account check

Solution: [ProcessSamples](../solution-ProcessSamples.md)

| Property                   | Value                                                                               |
| -------------------------- | ----------------------------------------------------------------------------------- |
| Name                       | Key account check                                                                   |
| Primary Table              | account                                                                             |
| Category                   | Workflow                                                                            |
| Mode                       | Background                                                                          |
| Scope                      | Organization                                                                        |
| Run As                     | Calling User                                                                        |
| State                      | Active                                                                              |
| Is Customizable            | Yes                                                                                 |
| Number of Actions          | 8                                                                                   |
| Number of Conditions       | 1                                                                                   |
| ID                         | 0a1b2c3d-0000-0000-0000-000000000001                                                |
| Description                | Marks accounts with a high credit limit.                                            |
| Version                    | 1.0                                                                                 |
| Documentation generated at | Sunday, December 13, 2026 9:03 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |

## Workflow Diagram

The following diagram shows the flow of the workflow including condition branches.

![Key account check](workflow.png)

## Triggers & Actions

[View Triggers & Actions →](triggersactions-Key-account-check.md)

## Table Relationships

This workflow references 5 table relationship(s).

| Table Display Name                                                | Table Logical Name | Reference Type |
| ----------------------------------------------------------------- | ------------------ | -------------- |
| [account](../solution-ProcessSamples.md#account-account)          | account            | Trigger        |
| [account](../solution-ProcessSamples.md#account-account)          | account            | Update         |
| [email](../solution-ProcessSamples.md#email-email)                | email              | SendEmail      |
| [account](../solution-ProcessSamples.md#account-account)          | account            | ChangeStatus   |
| [systemuser](../solution-ProcessSamples.md#systemuser-systemuser) | systemuser         | Read           |
