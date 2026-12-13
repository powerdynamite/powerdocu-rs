# Power App Documentation - Prompt Manager

| Property                   | Value                                                                               |
| -------------------------- | ----------------------------------------------------------------------------------- |
| App Name                   | Prompt Manager                                                                      |
| App Logo                   | ![App Logo](resources/applogo.png)                                                  |
| Documentation generated at | Sunday, December 13, 2026 8:27 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |

- [Solution](../solution-PromptManager.md)
- [Overview](index-Prompt-Manager.md)
- [App Details](appdetails-Prompt-Manager.md)
- [Variables](variables-Prompt-Manager.md)
- [DataSources](datasources-Prompt-Manager.md)
- [Resources](resources-Prompt-Manager.md)
- [Controls](controls-Prompt-Manager.md)

### systemuser\_invitestatuscode

| Property | Value                        |
| -------- | ---------------------------- |
| Name     | systemuser\_invitestatuscode |
| Type     | OptionSetInfo                |

#### DataSource Properties

| Property                   | Value                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| -------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DatasetName                | default.cds                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| DisplayName                | Invitation Status (Users)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| OptionSetInfoNameMapping   | <table><tr><td>OptionSetInfoNameMapping</td><td><table><tr><td>4</td><td><code>Invitation Accepted</code></td></tr><tr><td>6</td><td><code>Invitation Revoked</code></td></tr><tr><td>2</td><td><code>Invitation Near Expired</code></td></tr><tr><td>1</td><td><code>Invited</code></td></tr><tr><td>3</td><td><code>Invitation Expired</code></td></tr><tr><td>0</td><td><code>Invitation Not Sent</code></td></tr><tr><td>5</td><td><code>Invitation Rejected</code></td></tr></table></td></tr></table> |
| OptionSetIsBooleanValued   | False                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| OptionSetIsGlobal          | False                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| OptionSetReference         | "OptionSetReferenceItem0": {"OptionSetReferenceEntityName": "Users", "OptionSetReferenceColumnName": "invitestatuscode"}                                                                                                                                                                                                                                                                                                                                                                                    |
| OptionSetTypeKey           | PicklistType                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| RelatedColumnInvariantName | invitestatuscode                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| RelatedEntityName          | Users                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
