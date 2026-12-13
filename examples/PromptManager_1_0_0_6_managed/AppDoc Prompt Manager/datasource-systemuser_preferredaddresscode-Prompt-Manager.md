# Power App Documentation - Prompt Manager

| Property                   | Value                                                                               |
| -------------------------- | ----------------------------------------------------------------------------------- |
| App Name                   | Prompt Manager                                                                      |
| App Logo                   | ![App Logo](resources/applogo.png)                                                  |
| Documentation generated at | Sunday, December 13, 2026 9:03 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |

- [Solution](../solution-PromptManager.md)
- [Overview](index-Prompt-Manager.md)
- [App Details](appdetails-Prompt-Manager.md)
- [Variables](variables-Prompt-Manager.md)
- [DataSources](datasources-Prompt-Manager.md)
- [Resources](resources-Prompt-Manager.md)
- [Controls](controls-Prompt-Manager.md)

### systemuser\_preferredaddresscode

| Property | Value                            |
| -------- | -------------------------------- |
| Name     | systemuser\_preferredaddresscode |
| Type     | OptionSetInfo                    |

#### DataSource Properties

| Property                   | Value                                                                                                                                                                                           |
| -------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DatasetName                | default.cds                                                                                                                                                                                     |
| DisplayName                | Preferred Address (Users)                                                                                                                                                                       |
| OptionSetInfoNameMapping   | <table><tr><td>OptionSetInfoNameMapping</td><td><table><tr><td>2</td><td><code>Other Address</code></td></tr><tr><td>1</td><td><code>Mailing Address</code></td></tr></table></td></tr></table> |
| OptionSetIsBooleanValued   | False                                                                                                                                                                                           |
| OptionSetIsGlobal          | False                                                                                                                                                                                           |
| OptionSetReference         | "OptionSetReferenceItem0": {"OptionSetReferenceEntityName": "Users", "OptionSetReferenceColumnName": "preferredaddresscode"}                                                                    |
| OptionSetTypeKey           | PicklistType                                                                                                                                                                                    |
| RelatedColumnInvariantName | preferredaddresscode                                                                                                                                                                            |
| RelatedEntityName          | Users                                                                                                                                                                                           |
