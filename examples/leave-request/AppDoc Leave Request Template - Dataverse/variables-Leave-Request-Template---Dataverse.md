# Power App Documentation - Leave Request Template - Dataverse

| Property                   | Value                                                                               |
| -------------------------- | ----------------------------------------------------------------------------------- |
| App Name                   | Leave Request Template - Dataverse                                                  |
| App Logo                   | ![App Logo](resources/applogoSmall.png)                                             |
| Documentation generated at | Sunday, December 13, 2026 7:23 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.4.0) |

- [Solution](../solution-LeaveRequestTemplateDataverse.md)
- [Overview](index-Leave-Request-Template---Dataverse.md)
- [App Details](appdetails-Leave-Request-Template---Dataverse.md)
- [Variables](variables-Leave-Request-Template---Dataverse.md)
- [DataSources](datasources-Leave-Request-Template---Dataverse.md)
- [Resources](resources-Leave-Request-Template---Dataverse.md)
- [Controls](controls-Leave-Request-Template---Dataverse.md)

## Variables & Collections

There are 5 Global Variables, 7 Context Variables and 2 Collections.

### Global Variables

#### dates

Variable used in:

| Control                                                                      | Property |
| ---------------------------------------------------------------------------- | -------- |
| [ButtonCanvas1\_7 (Type)](screen-Type-Leave-Request-Template---Dataverse.md) | OnSelect |

#### daysRequested

Variable used in:

| Control                                                                            | Property    |
| ---------------------------------------------------------------------------------- | ----------- |
| [ButtonCanvas1\_4 (Summary)](screen-Summary-Leave-Request-Template---Dataverse.md) | DisplayMode |
| [ButtonCanvas1\_7 (Type)](screen-Type-Leave-Request-Template---Dataverse.md)       | OnSelect    |
| [TextInputCanvas1 (Summary)](screen-Summary-Leave-Request-Template---Dataverse.md) | OnChange    |

#### hoursRequested

Variable used in:

| Control                                                                            | Property |
| ---------------------------------------------------------------------------------- | -------- |
| [ButtonCanvas1\_7 (Type)](screen-Type-Leave-Request-Template---Dataverse.md)       | OnSelect |
| [TextInputCanvas1 (Summary)](screen-Summary-Leave-Request-Template---Dataverse.md) | OnChange |

#### selectedItem

Variable used in:

| Control                                                                                                     | Property  |
| ----------------------------------------------------------------------------------------------------------- | --------- |
| [ButtonCanvas1\_11 (EditScreenApprovals)](screen-EditScreenApprovals-Leave-Request-Template---Dataverse.md) | OnSelect  |
| [EditScreen (EditScreen)](screen-EditScreen-Leave-Request-Template---Dataverse.md)                          | OnVisible |
| [Form1\_1 (EditScreen)](screen-EditScreen-Leave-Request-Template---Dataverse.md)                            | Item      |
| [Form1\_2 (EditScreenApprovals)](screen-EditScreenApprovals-Leave-Request-Template---Dataverse.md)          | Item      |
| [galleryTemplate2\_3 (Landing)](screen-Landing-Leave-Request-Template---Dataverse.md)                       | OnSelect  |
| [galleryTemplate3 (HistoryScreen)](screen-HistoryScreen-Leave-Request-Template---Dataverse.md)              | OnSelect  |
| [galleryTemplate3\_1 (ApprovalScreen)](screen-ApprovalScreen-Leave-Request-Template---Dataverse.md)         | OnSelect  |
| [ReviewersGallery1\_1 (EditScreen)](screen-EditScreen-Leave-Request-Template---Dataverse.md)                | Items     |

#### selectedType

Variable used in:

| Control                                                                            | Property |
| ---------------------------------------------------------------------------------- | -------- |
| [ButtonCanvas1\_4 (Summary)](screen-Summary-Leave-Request-Template---Dataverse.md) | OnSelect |
| [ButtonCanvas1\_7 (Type)](screen-Type-Leave-Request-Template---Dataverse.md)       | OnSelect |
| [galleryTemplate7\_1 (Type)](screen-Type-Leave-Request-Template---Dataverse.md)    | OnSelect |

### Context Variables

#### daysRequested

Variable used in:

| Control                                                                            | Property    |
| ---------------------------------------------------------------------------------- | ----------- |
| [ButtonCanvas1\_4 (Summary)](screen-Summary-Leave-Request-Template---Dataverse.md) | DisplayMode |
| [ButtonCanvas1\_7 (Type)](screen-Type-Leave-Request-Template---Dataverse.md)       | OnSelect    |
| [TextInputCanvas1 (Summary)](screen-Summary-Leave-Request-Template---Dataverse.md) | OnChange    |

#### hoursAvailable

Variable used in:

| Control                                                                          | Property |
| -------------------------------------------------------------------------------- | -------- |
| [ButtonCanvas1\_7 (Type)](screen-Type-Leave-Request-Template---Dataverse.md)     | OnSelect |
| [TextCanvas4\_3 (Summary)](screen-Summary-Leave-Request-Template---Dataverse.md) | Text     |
| [TextCanvas4\_5 (Summary)](screen-Summary-Leave-Request-Template---Dataverse.md) | Text     |

#### hoursRequested

Variable used in:

| Control                                                                            | Property |
| ---------------------------------------------------------------------------------- | -------- |
| [ButtonCanvas1\_7 (Type)](screen-Type-Leave-Request-Template---Dataverse.md)       | OnSelect |
| [TextInputCanvas1 (Summary)](screen-Summary-Leave-Request-Template---Dataverse.md) | OnChange |

#### selectedItem

Variable used in:

| Control                                                                                                     | Property  |
| ----------------------------------------------------------------------------------------------------------- | --------- |
| [ButtonCanvas1\_11 (EditScreenApprovals)](screen-EditScreenApprovals-Leave-Request-Template---Dataverse.md) | OnSelect  |
| [EditScreen (EditScreen)](screen-EditScreen-Leave-Request-Template---Dataverse.md)                          | OnVisible |
| [Form1\_1 (EditScreen)](screen-EditScreen-Leave-Request-Template---Dataverse.md)                            | Item      |
| [Form1\_2 (EditScreenApprovals)](screen-EditScreenApprovals-Leave-Request-Template---Dataverse.md)          | Item      |
| [galleryTemplate2\_3 (Landing)](screen-Landing-Leave-Request-Template---Dataverse.md)                       | OnSelect  |
| [galleryTemplate3 (HistoryScreen)](screen-HistoryScreen-Leave-Request-Template---Dataverse.md)              | OnSelect  |
| [galleryTemplate3\_1 (ApprovalScreen)](screen-ApprovalScreen-Leave-Request-Template---Dataverse.md)         | OnSelect  |
| [ReviewersGallery1\_1 (EditScreen)](screen-EditScreen-Leave-Request-Template---Dataverse.md)                | Items     |

#### varMessage

Variable used in:

| Control                                                                                                     | Property |
| ----------------------------------------------------------------------------------------------------------- | -------- |
| [ButtonCanvas1\_11 (EditScreenApprovals)](screen-EditScreenApprovals-Leave-Request-Template---Dataverse.md) | OnSelect |
| [ButtonCanvas1\_4 (Summary)](screen-Summary-Leave-Request-Template---Dataverse.md)                          | OnSelect |
| [ButtonCanvas1\_5 (EditScreen)](screen-EditScreen-Leave-Request-Template---Dataverse.md)                    | OnSelect |
| [TextCanvas6 (SuccessScreen)](screen-SuccessScreen-Leave-Request-Template---Dataverse.md)                   | Text     |

#### varSelectedTab

Variable used in:

| Control                                                                   | Property |
| ------------------------------------------------------------------------- | -------- |
| [Landing (Landing)](screen-Landing-Leave-Request-Template---Dataverse.md) | OnHidden |

#### varTab

Variable used in:

| Control                                                                                                       | Property             |
| ------------------------------------------------------------------------------------------------------------- | -------------------- |
| [ApprovalScreen (ApprovalScreen)](screen-ApprovalScreen-Leave-Request-Template---Dataverse.md)                | OnVisible            |
| [EditScreen (EditScreen)](screen-EditScreen-Leave-Request-Template---Dataverse.md)                            | OnVisible            |
| [EditScreenApprovals (EditScreenApprovals)](screen-EditScreenApprovals-Leave-Request-Template---Dataverse.md) | OnVisible            |
| [HistoryScreen (HistoryScreen)](screen-HistoryScreen-Leave-Request-Template---Dataverse.md)                   | OnVisible            |
| [Landing (Landing)](screen-Landing-Leave-Request-Template---Dataverse.md)                                     | OnVisible            |
| [SuccessScreen (SuccessScreen)](screen-SuccessScreen-Leave-Request-Template---Dataverse.md)                   | OnVisible            |
| [Summary (Summary)](screen-Summary-Leave-Request-Template---Dataverse.md)                                     | OnVisible            |
| [TabList1\_10 (ApprovalScreen)](screen-ApprovalScreen-Leave-Request-Template---Dataverse.md)                  | DefaultSelectedItems |
| [TabList1\_10 (ApprovalScreen)](screen-ApprovalScreen-Leave-Request-Template---Dataverse.md)                  | OnSelect             |
| [TabList1\_11 (EditScreenApprovals)](screen-EditScreenApprovals-Leave-Request-Template---Dataverse.md)        | DefaultSelectedItems |
| [TabList1\_11 (EditScreenApprovals)](screen-EditScreenApprovals-Leave-Request-Template---Dataverse.md)        | OnSelect             |
| [TabList1\_4 (Landing)](screen-Landing-Leave-Request-Template---Dataverse.md)                                 | DefaultSelectedItems |
| [TabList1\_4 (Landing)](screen-Landing-Leave-Request-Template---Dataverse.md)                                 | OnSelect             |
| [TabList1\_5 (Type)](screen-Type-Leave-Request-Template---Dataverse.md)                                       | DefaultSelectedItems |
| [TabList1\_5 (Type)](screen-Type-Leave-Request-Template---Dataverse.md)                                       | OnSelect             |
| [TabList1\_6 (Summary)](screen-Summary-Leave-Request-Template---Dataverse.md)                                 | DefaultSelectedItems |
| [TabList1\_6 (Summary)](screen-Summary-Leave-Request-Template---Dataverse.md)                                 | OnSelect             |
| [TabList1\_7 (EditScreen)](screen-EditScreen-Leave-Request-Template---Dataverse.md)                           | DefaultSelectedItems |
| [TabList1\_7 (EditScreen)](screen-EditScreen-Leave-Request-Template---Dataverse.md)                           | OnSelect             |
| [TabList1\_8 (HistoryScreen)](screen-HistoryScreen-Leave-Request-Template---Dataverse.md)                     | DefaultSelectedItems |
| [TabList1\_8 (HistoryScreen)](screen-HistoryScreen-Leave-Request-Template---Dataverse.md)                     | OnSelect             |
| [TabList1\_9 (SuccessScreen)](screen-SuccessScreen-Leave-Request-Template---Dataverse.md)                     | DefaultSelectedItems |
| [TabList1\_9 (SuccessScreen)](screen-SuccessScreen-Leave-Request-Template---Dataverse.md)                     | OnSelect             |
| [Type (Type)](screen-Type-Leave-Request-Template---Dataverse.md)                                              | OnVisible            |

### Collections

#### DateRange

Collection used in:

| Control                                                                                                     | Property |
| ----------------------------------------------------------------------------------------------------------- | -------- |
| [ButtonCanvas1\_11 (EditScreenApprovals)](screen-EditScreenApprovals-Leave-Request-Template---Dataverse.md) | OnSelect |
| [ButtonCanvas1\_4 (Summary)](screen-Summary-Leave-Request-Template---Dataverse.md)                          | OnSelect |
| [ButtonCanvas1\_7 (Type)](screen-Type-Leave-Request-Template---Dataverse.md)                                | OnSelect |
| [ButtonCanvas1\_9 (Summary)](screen-Summary-Leave-Request-Template---Dataverse.md)                          | OnSelect |
| [galleryDays\_1 (Summary)](screen-Summary-Leave-Request-Template---Dataverse.md)                            | Items    |
| [NextArrow5\_1 (Summary)](screen-Summary-Leave-Request-Template---Dataverse.md)                             | OnSelect |
| [TextCanvas4\_1 (Summary)](screen-Summary-Leave-Request-Template---Dataverse.md)                            | Text     |
| [TextCanvas4\_5 (Summary)](screen-Summary-Leave-Request-Template---Dataverse.md)                            | Text     |
| [TextInputCanvas1 (Summary)](screen-Summary-Leave-Request-Template---Dataverse.md)                          | OnChange |

#### selectedBalance

Collection used in:

| Control                                                                         | Property |
| ------------------------------------------------------------------------------- | -------- |
| [galleryTemplate7\_1 (Type)](screen-Type-Leave-Request-Template---Dataverse.md) | OnSelect |
