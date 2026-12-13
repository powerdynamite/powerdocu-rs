# Load accounts

Solution: [ProcessSamples](../solution-ProcessSamples.md)

| Property                   | Value                                                                               |
| -------------------------- | ----------------------------------------------------------------------------------- |
| Name                       | Load accounts                                                                       |
| Dataflow ID                | 0a1b2c3d-0000-0000-0000-000000000003                                                |
| Original Dataflow ID       |                                                                                     |
| State                      | Active                                                                              |
| Status                     | Active                                                                              |
| Is Customizable            | Yes                                                                                 |
| Queries                    | 1                                                                                   |
| Documentation generated at | Sunday, December 13, 2026 9:03 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |

## Metadata

| Property      | Value               |
| ------------- | ------------------- |
| Dataflow Type | Cdst                |
| Created       | 01/20/2025 04:25:09 |
| Locale        | en-US               |

## Queries

This Dataflow has 1 query/queries.

### account

| Property             | Value                                |
| -------------------- | ------------------------------------ |
| Query Name           | Accounts                             |
| Query ID             | 0a1b2c3d-0000-0000-0000-000000000004 |
| Target Entity        | account                              |
| Load Enabled         | Yes                                  |
| Delete Existing Data | No                                   |

#### Field Mappings

| Destination Field | Source Column | Destination Type |
| ----------------- | ------------- | ---------------- |
| name              | Name          | Text             |

## Power Query M Code

```
section Section1;
shared Accounts = let Source = Csv.Document(Web.Contents("https://example.com/accounts.csv")) in Source;
```

## Refresh Settings

| Property       | Value |
| -------------- | ----- |
| Schedule Type  | Daily |
| Refresh Period | 1     |
| Time Zone      | UTC   |

## Settings

| Setting                           | Value   |
| --------------------------------- | ------- |
| Fast Combine                      | Enabled |
| Allow Native Queries              | No      |
| Skip Auto Type Detection          | No      |
| Disable Auto Anonymous Connection | No      |
