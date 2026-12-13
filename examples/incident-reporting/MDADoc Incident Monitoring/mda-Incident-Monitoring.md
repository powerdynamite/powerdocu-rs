# Incident Monitoring

Solution: [IncidentReporting](../solution-IncidentReporting.md)

| Property                   | Value                                                                               |
| -------------------------- | ----------------------------------------------------------------------------------- |
| Unique Name                | csa\_HealthandSafetyApp                                                             |
| Display Name               | Incident Monitoring                                                                 |
| Description                |                                                                                     |
| Version                    | 1.0.0.0                                                                             |
| Status                     | Active                                                                              |
| Form Factor                | Web                                                                                 |
| Client Type                | Unified Interface                                                                   |
| Documentation generated at | Sunday, December 13, 2026 9:03 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |

## Security Roles

This app has 2 security role(s) assigned.

| Role Name                                                                                                          | Role ID                              |
| ------------------------------------------------------------------------------------------------------------------ | ------------------------------------ |
| [System Administrator](../solution-IncidentReporting.md#system-administrator-627090ff-40a3-4053-8790-584edc5be201) | 627090ff-40a3-4053-8790-584edc5be201 |
| [System Customizer](../solution-IncidentReporting.md#system-customizer-119f245c-3cc8-4b62-b31c-d1a046ced15d)       | 119f245c-3cc8-4b62-b31c-d1a046ced15d |

## Navigation (Site Map)

| Property           | Value |
| ------------------ | ----- |
| Show Home          | True  |
| Show Pinned        | True  |
| Show Recents       | True  |
| Collapsible Groups | False |

![Site Map](sitemap-Incident-Monitoring.svg)

### Area: Area1

#### Group: Analytics

| Navigation Item | Target                                |
| --------------- | ------------------------------------- |
| Incident Report | URL: /workplace/home\_dashboards.aspx |

#### Group: Members

| Navigation Item   | Target                                                                             |
| ----------------- | ---------------------------------------------------------------------------------- |
| subarea\_954fafc3 | [Table: systemuser](../solution-IncidentReporting.md#systemuser-systemuser)        |
| subarea\_8964e167 | [Table: csa\_csincident](../solution-IncidentReporting.md#incident-csa_csincident) |

#### Group: 

#### Group: Departments

| Navigation Item   | Target                                                    |
| ----------------- | --------------------------------------------------------- |
| subarea\_2c67c8ca | [Table: team](../solution-IncidentReporting.md#team-team) |

## Tables

This app includes 3 table(s).

| Display Name                                                         | Schema Name     |
| -------------------------------------------------------------------- | --------------- |
| [Incident](../solution-IncidentReporting.md#incident-csa_csincident) | csa\_csincident |
| [systemuser](../solution-IncidentReporting.md#systemuser-systemuser) | systemuser      |
| [Team](../solution-IncidentReporting.md#team-team)                   | team            |
