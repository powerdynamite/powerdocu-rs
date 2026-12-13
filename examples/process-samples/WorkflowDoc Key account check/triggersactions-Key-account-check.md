# Key account check

[← Back to Overview](index-Key-account-check.md)

## Trigger

| Property      | Value        |
| ------------- | ------------ |
| Primary Table | account      |
| Mode          | Background   |
| Scope         | Organization |

### Trigger Type

- On-Demand
- Record Created
- Record Updated
-   - creditlimit
-   - name

## Actions

There are a total of 8 action(s) in this workflow:

### Check credit limit

| Property | Value              |
| -------- | ------------------ |
| Name     | Check credit limit |
| Type     | Check Condition    |

**If:**

  - creditlimit on account \> "10000"

_  AND_

  - statecode on account Contains Data

| Type          | Name                |
| ------------- | ------------------- |
| Update Record | Mark as key account |
| Send Email    | Create Message      |

**Otherwise (Default):**

| Type          | Name       |
| ------------- | ---------- |
| Change Status | Deactivate |

#### Mark as key account

| Property     | Value                                  |
| ------------ | -------------------------------------- |
| Name         | Mark as key account                    |
| Type         | Update Record                          |
| Description  | Flag accounts with a high credit limit |
| Target Table | account                                |

**Field Assignments:**

| Field       | Value         |
| ----------- | ------------- |
| description | "Key account" |

**Next Action(s):**

- [Create Message (Send Email)](#create-message)

#### Create Message

| Property     | Value          |
| ------------ | -------------- |
| Name         | Create Message |
| Type         | Send Email     |
| Target Table | email          |

**Email Properties:**

| Field   | Value                            |
| ------- | -------------------------------- |
| Subject | fullname on systemuser (Related) |

**Previous Action(s):**

- [Mark as key account (Update Record)](#mark-as-key-account)

#### Deactivate

| Property     | Value         |
| ------------ | ------------- |
| Name         | Deactivate    |
| Type         | Change Status |
| Target Table | account       |

**Field Assignments:**

| Field  | Value |
| ------ | ----- |
| State  | 1     |
| Status | 2     |

**Next Action(s):**

- [Upper-case name (ToUpper)](#upper-case-name)

### Upper-case name

| Property        | Value                                                                |
| --------------- | -------------------------------------------------------------------- |
| Name            | Upper-case name                                                      |
| Type            | ToUpper                                                              |
| Custom Activity | ToUpper                                                              |
| Class           | Contoso.Activities.Text.ToUpper                                      |
| Assembly        | Contoso.Activities, Version=1.0.0.0, PublicKeyToken=2fb77a038cccb985 |

**Inputs:**

| Field | Value |
| ----- | ----- |
| Input | Hello |

**Previous Action(s):**

- [Check credit limit (Check Condition)](#check-credit-limit)

**Next Action(s):**

- [Stop Workflow (Stop)](#stop-workflow)

### Stop Workflow

| Property | Value         |
| -------- | ------------- |
| Name     | Stop Workflow |
| Type     | Stop          |

**Field Assignments:**

| Field   | Value     |
| ------- | --------- |
| Status  | Succeeded |
| Message | Done      |

**Previous Action(s):**

- [Upper-case name (ToUpper)](#upper-case-name)
