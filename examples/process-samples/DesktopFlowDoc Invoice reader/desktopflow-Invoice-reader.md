# Invoice reader

Solution: [ProcessSamples](../solution-ProcessSamples.md)

| Property                   | Value                                                                               |
| -------------------------- | ----------------------------------------------------------------------------------- |
| Name                       | Invoice reader                                                                      |
| State                      | Active                                                                              |
| Action Steps               | 6                                                                                   |
| Variables                  | 6                                                                                   |
| Modules Used               | 4                                                                                   |
| Subflows                   | 1                                                                                   |
| Power Fx                   | Enabled (v1.2)                                                                      |
| Description                | Reads invoices from Excel.                                                          |
| Documentation generated at | Sunday, December 13, 2026 9:03 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |

## Flow Diagram

[![Desktop Flow Diagram](desktopflow-detailed.svg)](desktopflow-detailed.svg)

## Action Steps

This Desktop Flow has 6 action step(s).

| \#  | Module    | Action                                              | Parameters                                                                            | Output Variables |
| --- | --------- | --------------------------------------------------- | ------------------------------------------------------------------------------------- | ---------------- |
| 1   | Variables | SET Password                                        |                                                                                       | Password         |
| 2   | Excel     | Excel.LaunchExcel.LaunchAndOpenUnderExistingProcess | Path: InputFile, Visible: True, ReadOnly: False                                       | ExcelInstance    |
| 3   | Excel     | Excel.ReadFromExcel.ReadAllCells                    | Instance: ExcelInstance, ReadAsText: False, FirstLineIsHeader: True                   | Rows             |
| 4   | Display   | Display.ShowMessageDialog.ShowMessage               | Title: $'''Large amount''', Message: CurrentRow\['Name'\], Icon: Display.Icon.Warning | Button           |
| 5   | Text      | Text.AppendLine                                     | Text: Log, LineToAppend: CurrentRow\['Name'\]                                         | Log              |
| 6   | Flow      | CALL Cleanup                                        |                                                                                       |                  |

## Variables

This Desktop Flow has 6 variable(s).

| Name          | Type   | Input | Output | Sensitive | Initial Value |
| ------------- | ------ | ----- | ------ | --------- | ------------- |
| Button        |        |       |        |           |               |
| ExcelInstance |        |       |        |           |               |
| InputFile     | String | Yes   |        |           |               |
| Log           |        |       |        |           |               |
| Password      |        |       |        | Yes       | $'''secret''' |
| Rows          |        |       |        |           |               |

## Control Flow

This Desktop Flow has 3 control flow block(s).

| Type | Condition                           | Line | Nesting Level |
| ---- | ----------------------------------- | ---- | ------------- |
| LOOP | FOREACH CurrentRow IN Rows          | 7    | 0             |
| IF   | CurrentRow\['Amount'\] \> 1000 THEN | 8    | 1             |
| ELSE |                                     | 10   | 1             |

## Subflows

This Desktop Flow has 1 subflow(s).

### Cleanup (Global)

[![Subflow Diagram: Cleanup](desktopflow-subflow-Cleanup-detailed.svg)](desktopflow-subflow-Cleanup-detailed.svg)

2 action step(s).

| \#  | Module | Action                 | Parameters              | Output Variables |
| --- | ------ | ---------------------- | ----------------------- | ---------------- |
| 1   | Excel  | Excel.CloseExcel.Close | Instance: ExcelInstance |                  |
| 2   | System | WAIT                   | Duration: 2             |                  |

## Modules

This Desktop Flow references 4 module(s).

| Module    | Assembly | Version | Actions Used |
| --------- | -------- | ------- | ------------ |
| Display   |          |         | 1            |
| Excel     |          |         | 2            |
| Text      |          |         | 1            |
| Variables |          |         | 1            |

## Properties

| Property           | Value                                |
| ------------------ | ------------------------------------ |
| ID                 | 0a1b2c3d-0000-0000-0000-000000000002 |
| Schema Version     | 2.0                                  |
| UI Flow Type       | 0                                    |
| State              | Active                               |
| Is Customizable    | Yes                                  |
| Introduced Version | 1.0.0.0                              |
| Power Fx Version   | 1.2                                  |
