# VARify

| Property                   | Details                                                                             |
| -------------------------- | ----------------------------------------------------------------------------------- |
| Status                     | Unmanaged                                                                           |
| Version                    | 1.0.0.3                                                                             |
| Documentation generated at | Sunday, December 13, 2026 9:03 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |

## Publisher Details

| Publisher                      | Details     |
| ------------------------------ | ----------- |
| Name                           | BrianArcher |
| Email                          |             |
| CustomizationPrefix            | ba          |
| CustomizationOptionValuePrefix | 12111       |
| SupportingWebsiteUrl           |             |

Localized Names:

| Language Code | Description  |
| ------------- | ------------ |
| 1033          | Brian Archer |

## Statistics

| Component Type          | Number of Components |
| ----------------------- | -------------------- |
| [Agents](#agents)       | 1                    |
| [Connector](#connector) | 1                    |
| [Entity](#tables)       | 1                    |
| [Workflow](#workflow)   | 2                    |

## Solution Components

This solution contains the following components

### Agents

| Agent                                                     |
| --------------------------------------------------------- |
| [VARify Bot](AgentDoc%20VARify%20Bot/index-VARify-Bot.md) |

### Connector

| Connector          |
| ------------------ |
| ba\_api-2dfootball |

### Tables

#### Favourite Team (ba\_FavouriteTeam)

| Property            | Value              |
| ------------------- | ------------------ |
| Primary Column      | Team Name          |
| Description         |                    |
| Entity Set Name     | ba\_favouriteteams |
| Record Ownership    | User or Team       |
| Auditing            | Disabled           |
| Customizable        | Yes                |
| Change Tracking     | Disabled           |
| Is Activity         | No                 |
| Quick Create        | Disabled           |
| Connections         | Disabled           |
| Duplicate Detection | Enabled            |
| Mobile Visible      | No                 |
| Introduced Version  | 1.0                |

##### Columns

| Display Name                    | Logical Name        | Name                | Data type           |
| ------------------------------- | ------------------- | ------------------- | ------------------- |
| Favourite Team                  | ba\_favouriteteamid | ba\_FavouriteTeamId | Primary Key         |
| Team Name (Primary name column) | ba\_teamname        | ba\_TeamName        | Single line of text |
| User                            | ba\_user            | ba\_User            | Single line of text |

###### Favourite Team (ba\_favouriteteamid)

| Property      | Value               |
| ------------- | ------------------- |
| Display Name  | Favourite Team      |
| Logical Name  | ba\_favouriteteamid |
| Physical Name | ba\_FavouriteTeamId |
| Data Type     | Primary Key         |
| Custom Field  | No                  |
| Auditing      | Disabled            |
| Customizable  | True                |
| Required      | False               |
| Searchable    | False               |
| Secured       | No                  |
| Filterable    | Yes                 |

###### Team Name (ba\_teamname) (Primary name column)

| Property      | Value               |
| ------------- | ------------------- |
| Display Name  | Team Name           |
| Logical Name  | ba\_teamname        |
| Physical Name | ba\_TeamName        |
| Data Type     | Single line of text |
| Custom Field  | Yes                 |
| Auditing      | Enabled             |
| Customizable  | True                |
| Required      | True                |
| Searchable    | True                |
| Secured       | No                  |
| Filterable    | No                  |

###### User (ba\_user)

| Property      | Value               |
| ------------- | ------------------- |
| Display Name  | User                |
| Logical Name  | ba\_user            |
| Physical Name | ba\_User            |
| Data Type     | Single line of text |
| Custom Field  | Yes                 |
| Auditing      | Enabled             |
| Customizable  | True                |
| Required      | False               |
| Searchable    | False               |
| Secured       | No                  |
| Filterable    | No                  |

##### Forms

| Name        | Type         | Default | State  | Customizable |
| ----------- | ------------ | ------- | ------ | ------------ |
| Information | Card         | No      | Active | Yes          |
| Information | Quick Create | No      | Active | Yes          |
| Information | Main         | No      | Active | Yes          |

###### Form (Card): Information

![Form layout: Information](Dataverse/ba_FavouriteTeam-form-Card-Information.svg)

###### Form (Quick Create): Information

![Form layout: Information](Dataverse/ba_FavouriteTeam-form-Quick-Create-Information.svg)

###### Form (Main): Information

![Form layout: Information](Dataverse/ba_FavouriteTeam-form-Main-Information.svg)

##### Views

| Name                              | Type          | Default | Customizable |
| --------------------------------- | ------------- | ------- | ------------ |
| Favourite Team Advanced Find View | Advanced Find | Yes     | Yes          |
| Inactive Favourite Teams          | Public        | No      | Yes          |
| Favourite Team Lookup View        | Lookup        | Yes     | Yes          |
| My Favourite Teams                | My            | Yes     | Yes          |
| Active Favourite Teams            | Public        | Yes     | Yes          |
| Quick Find Active Favourite Teams | Quick Find    | Yes     | Yes          |
| Favourite Team Associated View    | Associated    | Yes     | Yes          |

###### View: Favourite Team Advanced Find View

| \#  | Column                   | Width |
| --- | ------------------------ | ----- |
| 1   | Team Name (ba\_teamname) | 300   |
| 2   | Created On (createdon)   | 125   |

| View Controls | Details                            |
| ------------- | ---------------------------------- |
| Sort by       | Team Name (ba\_teamname) ascending |

###### View: Inactive Favourite Teams

| \#  | Column                   | Width |
| --- | ------------------------ | ----- |
| 1   | Team Name (ba\_teamname) | 300   |
| 2   | Created On (createdon)   | 125   |

| View Controls | Details                            |
| ------------- | ---------------------------------- |
| Sort by       | Team Name (ba\_teamname) ascending |
| Filter        | Status (statecode) = 1             |

###### View: Favourite Team Lookup View

| \#  | Column                   | Width |
| --- | ------------------------ | ----- |
| 1   | Team Name (ba\_teamname) | 300   |
| 2   | Created On (createdon)   | 125   |

| View Controls | Details                |
| ------------- | ---------------------- |
| Filter        | Status (statecode) = 0 |

###### View: Active Favourite Teams

| \#  | Column                   | Width |
| --- | ------------------------ | ----- |
| 1   | Team Name (ba\_teamname) | 300   |
| 2   | Created On (createdon)   | 125   |

| View Controls | Details                            |
| ------------- | ---------------------------------- |
| Sort by       | Team Name (ba\_teamname) ascending |
| Filter        | Status (statecode) = 0             |

###### View: Quick Find Active Favourite Teams

| \#  | Column                   | Width |
| --- | ------------------------ | ----- |
| 1   | Team Name (ba\_teamname) | 300   |
| 2   | Created On (createdon)   | 125   |

| View Controls | Details                            |
| ------------- | ---------------------------------- |
| Sort by       | Team Name (ba\_teamname) ascending |
| Filter        | Status (statecode) = 0             |

###### View: Favourite Team Associated View

| \#  | Column                   | Width |
| --- | ------------------------ | ----- |
| 1   | Team Name (ba\_teamname) | 300   |
| 2   | Created On (createdon)   | 125   |

| View Controls | Details                            |
| ------------- | ---------------------------------- |
| Sort by       | Team Name (ba\_teamname) ascending |
| Filter        | Status (statecode) = 0             |

#### Table Relationships

![Dataverse Table Relationships](dataverse.svg)

### Workflow

| Name                                                                                           | Trigger Type    | Flow Type  |
| ---------------------------------------------------------------------------------------------- | --------------- | ---------- |
| [VARify\_Introduction](FlowDoc%20VARify_Introduction/index-VARify_Introduction.md)             | manual: Request | Cloud Flow |
| [VARify\_SetFavouriteTeam](FlowDoc%20VARify_SetFavouriteTeam/index-VARify_SetFavouriteTeam.md) | manual: Request | Cloud Flow |

## Solution Component Relationships

![Solution Component Relationships](solution-components.svg)

## Solution Component Dependencies

This solution has no dependencies.
