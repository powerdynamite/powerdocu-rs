# Agent - VARify Bot

| Property                   | Value                                                                               |
| -------------------------- | ----------------------------------------------------------------------------------- |
| Agent Name                 | VARify Bot                                                                          |
| Agent Logo                 | ![Agent Logo](agentlogo-VARify-Bot.png)                                             |
| Documentation generated at | Sunday, December 13, 2026 9:03 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |

- [Solution](../../solution-VARify.md)
- [Overview](../index-VARify-Bot.md)
- [Knowledge](../knowledge-VARify-Bot.md)
- [Tools](../tools-VARify-Bot.md)
- [Entities](../entities-VARify-Bot.md)
- [Variables](../variables-VARify-Bot.md)
- [Agents](../agents-VARify-Bot.md)
- [Topics](../topics-VARify-Bot.md)
- [Channels](../channels-VARify-Bot.md)
- [Settings](../settings-VARify-Bot.md)

## Topic: Escalate

| Property       | Value                                                                                                                                                                                                                                                                             |
| -------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Name           | Escalate                                                                                                                                                                                                                                                                          |
| Type           | Topic                                                                                                                                                                                                                                                                             |
| Topic Kind     | AdaptiveDialog                                                                                                                                                                                                                                                                    |
| Description    | This system topic is triggered when the user indicates they would like to speak to a representative.<br>You can configure how the agent will handle human hand-off scenarios in the agent settings..<br>If your agent does not handle escalations, this topic should be disabled. |
| Start Behavior | CancelOtherTopics                                                                                                                                                                                                                                                                 |

### Trigger

| Property     | Value                     |
| ------------ | ------------------------- |
| Trigger Type | On Talk to Representative |
| Trigger Kind | OnEscalate                |

#### Trigger Phrases

- Talk to agent
- Talk to a person
- Talk to someone
- Call back
- Call customer service
- Call me please
- Call support
- Call technical support
- Can an agent call me
- Can I call
- Can I get in touch with someone else
- Can I get real agent support
- Can I get transferred to a person to call
- Can I have a call in number Or can I be called
- Can I have a representative call me
- Can I schedule a call
- Can I speak to a representative
- Can I talk to a human
- Can I talk to a human assistant
- Can someone call me
- Chat with a human
- Chat with a representative
- Chat with agent
- Chat with someone please
- Connect me to a live agent
- Connect me to a person
- Could some one contact me by phone
- Customer agent
- Customer representative
- Customer service
- I need a manager to contact me
- I need customer service
- I need help from a person
- I need to speak with a live argent
- I need to talk to a specialist please
- I want to talk to customer service
- I want to proceed with live support
- I want to speak with a consultant
- I want to speak with a live tech
- I would like to speak with an associate
- I would like to talk to a technician
- Talk with tech support member

### Actions

| Step | Action       | Details                                                                                                                                                                                                                                              |
| ---- | ------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1    | SendActivity | Message: Escalating to a representative is not currently configured for this agent, however this is where the agent could provide information about how to get in touch with someone another way.<br><br>Is there anything else I can help you with? |

### Topic Flow

[![Topic Flow Diagram](Escalate-detailed.svg)](Escalate-detailed.svg)
