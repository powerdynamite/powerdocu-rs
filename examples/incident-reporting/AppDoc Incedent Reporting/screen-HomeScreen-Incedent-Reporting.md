# Power App Documentation - Incedent Reporting

| Property                   | Value                                                                               |
| -------------------------- | ----------------------------------------------------------------------------------- |
| App Name                   | Incedent Reporting                                                                  |
| Documentation generated at | Sunday, December 13, 2026 8:27 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |

- [Solution](../solution-IncidentReporting.md)
- [Overview](index-Incedent-Reporting.md)
- [App Details](appdetails-Incedent-Reporting.md)
- [Variables](variables-Incedent-Reporting.md)
- [DataSources](datasources-Incedent-Reporting.md)
- [Resources](resources-Incedent-Reporting.md)
- [Controls](controls-Incedent-Reporting.md)

## HomeScreen

| Property                        | Value        |
| ------------------------------- | ------------ |
| ![screen](resources/screen.png) | Type: screen |

### Data

| Property        | Value                                                                                                                                                                    |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BackgroundImage | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;OIP (1)&#39;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                           |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Height              | <code>Max(App.Height, App.MinScreenHeight)</code>                                                                                                                                                                                                                                                                                                                                                               |
| ImagePosition       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ImagePosition.Fill</code><td style="background-color:#ffcccc; width:50%;">ImagePosition.Fit</td></tr></table>                                                                                                                                                                                                                      |
| LoadingSpinner      | <code>LoadingSpinner.None</code>                                                                                                                                                                                                                                                                                                                                                                                |
| LoadingSpinnerColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 120, 212, 1)</td></tr><tr><td style="background-color:#0078D4"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(56, 96, 178, 1)</td></tr><tr><td style="background-color:#3860B2"></td></tr></table></td></tr></table> |
| Orientation         | <code>If(Self.Width &lt; Self.Height, Layout.Vertical, Layout.Horizontal)</code>                                                                                                                                                                                                                                                                                                                                |
| Size                | <code>1 + CountRows(App.SizeBreakpoints) - CountIf(App.SizeBreakpoints, Value &gt;= Self.Width)</code>                                                                                                                                                                                                                                                                                                          |
| Width               | <code>Max(App.Width, App.MinScreenWidth)</code>                                                                                                                                                                                                                                                                                                                                                                 |

### Color Properties

| Property | Value                                                                                                                                                                                                                                                                                                                                                                                              |
| -------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Fill     | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>White</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property      | Value             |
| ------------- | ----------------- |
| Child Control | img\_alert        |
| Child Control | btn\_newincident  |
| Child Control | lbl\_myincidents  |
| Child Control | lbl\_loggedinUser |

## btn\_newincident

| Property                        | Value        |
| ------------------------------- | ------------ |
| ![button](resources/button.png) | Type: button |

### Behavior

| Property | Value                                                                                                                                                                                                 |
| -------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Navigate(ReportIncident);NewForm(frm_incident)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property | Value                                                                                                                                                                                      |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Report Incident&quot;</code><td style="background-color:#ffcccc; width:50%;">"Button"</td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                                          |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <code>Align.Center</code>                                                                                                                                                                      |
| BorderStyle            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.None</code><td style="background-color:#ffcccc; width:50%;">BorderStyle.Solid</td></tr></table>       |
| BorderThickness        | <code>2</code>                                                                                                                                                                                 |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                                                  |
| FocusedBorderThickness | <code>4</code>                                                                                                                                                                                 |
| Font                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Font.&#39;Segoe UI&#39;</code><td style="background-color:#ffcccc; width:50%;">Font.'Open Sans'</td></tr></table> |
| FontWeight             | <code>FontWeight.Semibold</code>                                                                                                                                                               |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>96</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                                    |
| Italic                 | <code>false</code>                                                                                                                                                                             |
| RadiusBottomLeft       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">10</td></tr></table>                                     |
| RadiusBottomRight      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">10</td></tr></table>                                     |
| RadiusTopLeft          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">10</td></tr></table>                                     |
| RadiusTopRight         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">10</td></tr></table>                                     |
| Size                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>24</code><td style="background-color:#ffcccc; width:50%;">15</td></tr></table>                                    |
| Strikethrough          | <code>false</code>                                                                                                                                                                             |
| Underline              | <code>false</code>                                                                                                                                                                             |
| VerticalAlign          | <code>VerticalAlign.Middle</code>                                                                                                                                                              |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>344</code><td style="background-color:#ffcccc; width:50%;">160</td></tr></table>                                  |
| X                      | <code>150</code>                                                                                                                                                                               |
| Y                      | <code>697</code>                                                                                                                                                                               |
| ZIndex                 | <code>2</code>                                                                                                                                                                                 |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                               |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>ColorFade(Self.Fill, -15%)</td></tr></table></td></tr></table>                                                      |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(246, 88, 16, 1)</td></tr><tr><td style="background-color:#F65810"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td></tr></table>   |
| DisabledBorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table></td></tr></table>       |
| DisabledColor       | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(161, 159, 157, 1)</td></tr><tr><td style="background-color:#A19F9D"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table></td></tr></table> |
| DisabledFill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(242, 242, 241, 0)</td></tr><tr><td style="background-color:#F2F2F1"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(244, 244, 244, 1)</td></tr><tr><td style="background-color:#F4F4F4"></td></tr></table></td></tr></table> |
| Fill                | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(56, 96, 178, 1)</td></tr><tr><td style="background-color:#3860B2"></td></tr></table></td></tr></table>   |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                                       |
| HoverBorderColor    | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>ColorFade(Self.BorderColor, 20%)</td></tr></table></td></tr></table>                                                |
| HoverColor          | <table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table>                                                                                                                                                                                                                                                                                               |
| HoverFill           | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(16, 110, 190, 1)</td></tr><tr><td style="background-color:#106EBE"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>ColorFade(RGBA(56, 96, 178, 1), -20%)</td></tr></table></td></tr></table>                                      |
| PressedBorderColor  | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 69, 120, 1)</td></tr><tr><td style="background-color:#004578"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>Self.Fill</td></tr></table></td></tr></table>                                                                    |
| PressedColor        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>Self.Fill</td></tr></table></td></tr></table>                                                                 |
| PressedFill         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(16, 110, 190, 1)</td></tr><tr><td style="background-color:#106EBE"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>Self.Color</td></tr></table></td></tr></table>                                                                 |

### Child & Parent Controls

| Property       | Value      |
| -------------- | ---------- |
| Parent Control | HomeScreen |

## img\_alert

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![image](resources/image.png) | Type: image |

### Data

| Property | Value                                                                                                                                                               |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Image    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>R</code><td style="background-color:#ffcccc; width:50%;">SampleImage</td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                                    |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.None</code><td style="background-color:#ffcccc; width:50%;">BorderStyle.Solid</td></tr></table> |
| BorderThickness        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>2</code><td style="background-color:#ffcccc; width:50%;">0</td></tr></table>                                |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                                            |
| FocusedBorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;">2</td></tr></table>                                |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>320</code><td style="background-color:#ffcccc; width:50%;">100</td></tr></table>                            |
| ImagePosition          | <code>ImagePosition.Fit</code>                                                                                                                                                           |
| ImageRotation          | <code>ImageRotation.None</code>                                                                                                                                                          |
| PaddingBottom          | <code>0</code>                                                                                                                                                                           |
| PaddingLeft            | <code>0</code>                                                                                                                                                                           |
| PaddingRight           | <code>0</code>                                                                                                                                                                           |
| PaddingTop             | <code>0</code>                                                                                                                                                                           |
| RadiusBottomLeft       | <code>0</code>                                                                                                                                                                           |
| RadiusBottomRight      | <code>0</code>                                                                                                                                                                           |
| RadiusTopLeft          | <code>0</code>                                                                                                                                                                           |
| RadiusTopRight         | <code>0</code>                                                                                                                                                                           |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>320</code><td style="background-color:#ffcccc; width:50%;">100</td></tr></table>                            |
| X                      | <code>162</code>                                                                                                                                                                         |
| Y                      | <code>237</code>                                                                                                                                                                         |
| ZIndex                 | <code>1</code>                                                                                                                                                                           |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                         |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table>    |
| DisabledBorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table></td></tr></table> |
| DisabledFill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(244, 244, 244, 1)</td></tr><tr><td style="background-color:#F4F4F4"></td></tr></table></td></tr></table> |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                               |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                                 |
| HoverBorderColor    | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>ColorFade(Self.BorderColor, 20%)</td></tr></table></td></tr></table>                                          |
| HoverFill           | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>ColorFade(Self.Fill, 20%)</td></tr></table></td></tr></table>                                                 |
| PressedBorderColor  | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>ColorFade(Self.BorderColor, -20%)</td></tr></table></td></tr></table>                                         |
| PressedFill         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>ColorFade(Self.Fill, -20%)</td></tr></table></td></tr></table>                                                |

### Child & Parent Controls

| Property       | Value      |
| -------------- | ---------- |
| Parent Control | HomeScreen |

## lbl\_loggedinUser

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![label](resources/label.png) | Type: label |

### Data

| Property | Value                                                                                                                                                                                                        |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Live     | <code>Live.Off</code>                                                                                                                                                                                        |
| Role     | <code>TextRole.Default</code>                                                                                                                                                                                |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Logged In as &quot; &amp; User().FullName</code><td style="background-color:#ffcccc; width:50%;">"Text"</td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                                          |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Align.Center</code><td style="background-color:#ffcccc; width:50%;">Align.Left</td></tr></table>                  |
| BorderStyle            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.None</code><td style="background-color:#ffcccc; width:50%;">BorderStyle.Solid</td></tr></table>       |
| BorderThickness        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>2</code><td style="background-color:#ffcccc; width:50%;">0</td></tr></table>                                      |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                                                  |
| FocusedBorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;">0</td></tr></table>                                      |
| Font                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Font.&#39;Segoe UI&#39;</code><td style="background-color:#ffcccc; width:50%;">Font.'Open Sans'</td></tr></table> |
| FontWeight             | <code>FontWeight.Normal</code>                                                                                                                                                                 |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>70</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                                    |
| Italic                 | <code>false</code>                                                                                                                                                                             |
| LineHeight             | <code>1.2</code>                                                                                                                                                                               |
| Overflow               | <code>Overflow.Hidden</code>                                                                                                                                                                   |
| PaddingBottom          | <code>5</code>                                                                                                                                                                                 |
| PaddingLeft            | <code>5</code>                                                                                                                                                                                 |
| PaddingRight           | <code>5</code>                                                                                                                                                                                 |
| PaddingTop             | <code>5</code>                                                                                                                                                                                 |
| Size                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>21</code><td style="background-color:#ffcccc; width:50%;">13</td></tr></table>                                    |
| Strikethrough          | <code>false</code>                                                                                                                                                                             |
| Underline              | <code>false</code>                                                                                                                                                                             |
| VerticalAlign          | <code>VerticalAlign.Middle</code>                                                                                                                                                              |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>560</code><td style="background-color:#ffcccc; width:50%;">150</td></tr></table>                                  |
| X                      | <code>42</code>                                                                                                                                                                                |
| Y                      | <code>1054</code>                                                                                                                                                                              |
| ZIndex                 | <code>3</code>                                                                                                                                                                                 |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                               |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table>          |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table>       |
| DisabledBorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(56, 56, 56, 1)</td></tr><tr><td style="background-color:#383838"></td></tr></table></td></tr></table>          |
| DisabledColor       | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(161, 159, 157, 1)</td></tr><tr><td style="background-color:#A19F9D"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table></td></tr></table> |
| DisabledFill        | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                                     |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                                     |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                                       |
| HoverBorderColor    | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                                       |
| HoverColor          | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                             |
| HoverFill           | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                              |
| PressedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                                       |
| PressedColor        | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                             |
| PressedFill         | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                              |

### Child & Parent Controls

| Property       | Value      |
| -------------- | ---------- |
| Parent Control | HomeScreen |

## lbl\_myincidents

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![label](resources/label.png) | Type: label |

### Behavior

| Property | Value                                                                                                                                                                        |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Navigate(MyIncidents)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property | Value                                                                                                                                                                                                    |
| -------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Live     | <code>Live.Off</code>                                                                                                                                                                                    |
| Role     | <code>TextRole.Default</code>                                                                                                                                                                            |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Or View Your Reported Incidents&quot;</code><td style="background-color:#ffcccc; width:50%;">"Text"</td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                                          |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Align.Center</code><td style="background-color:#ffcccc; width:50%;">Align.Left</td></tr></table>                  |
| BorderStyle            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.None</code><td style="background-color:#ffcccc; width:50%;">BorderStyle.Solid</td></tr></table>       |
| BorderThickness        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>2</code><td style="background-color:#ffcccc; width:50%;">0</td></tr></table>                                      |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                                                  |
| FocusedBorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;">0</td></tr></table>                                      |
| Font                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Font.&#39;Segoe UI&#39;</code><td style="background-color:#ffcccc; width:50%;">Font.'Open Sans'</td></tr></table> |
| FontWeight             | <code>FontWeight.Normal</code>                                                                                                                                                                 |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>70</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                                    |
| Italic                 | <code>false</code>                                                                                                                                                                             |
| LineHeight             | <code>1.2</code>                                                                                                                                                                               |
| Overflow               | <code>Overflow.Hidden</code>                                                                                                                                                                   |
| PaddingBottom          | <code>5</code>                                                                                                                                                                                 |
| PaddingLeft            | <code>5</code>                                                                                                                                                                                 |
| PaddingRight           | <code>5</code>                                                                                                                                                                                 |
| PaddingTop             | <code>5</code>                                                                                                                                                                                 |
| Size                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>16</code><td style="background-color:#ffcccc; width:50%;">13</td></tr></table>                                    |
| Strikethrough          | <code>false</code>                                                                                                                                                                             |
| Underline              | <code>false</code>                                                                                                                                                                             |
| VerticalAlign          | <code>VerticalAlign.Middle</code>                                                                                                                                                              |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>560</code><td style="background-color:#ffcccc; width:50%;">150</td></tr></table>                                  |
| X                      | <code>42</code>                                                                                                                                                                                |
| Y                      | <code>813</code>                                                                                                                                                                               |
| ZIndex                 | <code>4</code>                                                                                                                                                                                 |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                               |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table>          |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table>       |
| DisabledBorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(56, 56, 56, 1)</td></tr><tr><td style="background-color:#383838"></td></tr></table></td></tr></table>          |
| DisabledColor       | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(161, 159, 157, 1)</td></tr><tr><td style="background-color:#A19F9D"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table></td></tr></table> |
| DisabledFill        | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                                     |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                                     |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                                       |
| HoverBorderColor    | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                                       |
| HoverColor          | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                             |
| HoverFill           | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                              |
| PressedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                                       |
| PressedColor        | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                             |
| PressedFill         | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                              |

### Child & Parent Controls

| Property       | Value      |
| -------------- | ---------- |
| Parent Control | HomeScreen |
