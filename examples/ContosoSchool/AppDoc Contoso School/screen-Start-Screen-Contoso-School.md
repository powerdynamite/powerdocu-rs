# Power App Documentation - Contoso School

| Property                   | Value                                                                               |
| -------------------------- | ----------------------------------------------------------------------------------- |
| App Name                   | Contoso School                                                                      |
| Documentation generated at | Sunday, December 13, 2026 9:03 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |

- [Solution](../solution-ContosoSchool.md)
- [Overview](index-Contoso-School.md)
- [App Details](appdetails-Contoso-School.md)
- [Variables](variables-Contoso-School.md)
- [DataSources](datasources-Contoso-School.md)
- [Resources](resources-Contoso-School.md)
- [Controls](controls-Contoso-School.md)

## Start Screen

| Property                        | Value        |
| ------------------------------- | ------------ |
| ![screen](resources/screen.png) | Type: screen |

### Design

| Property            | Value                                                                                                               |
| ------------------- | ------------------------------------------------------------------------------------------------------------------- |
| Height              | <code>Max(App.Height, App.MinScreenHeight)</code>                                                                   |
| ImagePosition       | <code>ImagePosition.Fit</code>                                                                                      |
| LoadingSpinner      | <code>LoadingSpinner.None</code>                                                                                    |
| LoadingSpinnerColor | <table border="0"><tr><td>RGBA(56, 96, 178, 1)</td></tr><tr><td style="background-color:#3860B2"></td></tr></table> |
| Orientation         | <code>If(Self.Width &lt; Self.Height, Layout.Vertical, Layout.Horizontal)</code>                                    |
| Size                | <code>1 + CountRows(App.SizeBreakpoints) - CountIf(App.SizeBreakpoints, Value &gt;= Self.Width)</code>              |
| Width               | <code>Max(App.Width, App.MinScreenWidth)</code>                                                                     |

### Color Properties

| Property | Value                    |
| -------- | ------------------------ |
| Fill     | <code>Color.White</code> |

### Child & Parent Controls

| Property      | Value                     |
| ------------- | ------------------------- |
| Child Control | rectHeaderBackgroundStart |
| Child Control | lblContosoSchoolStart     |
| Child Control | icoContosoSchoolStart     |
| Child Control | lblAlertSenderStart       |
| Child Control | lblChannelsNeeded         |
| Child Control | inpAlertSenderRequest     |
| Child Control | lstChannelsNeeded         |
| Child Control | btnStart                  |

## btnStart

| Property                        | Value        |
| ------------------------------- | ------------ |
| ![button](resources/button.png) | Type: button |

### Behavior

| Property | Value                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><pre><code>Set(<br>    glbChannel,<br>    If(<br>        CountRows(lstChannelsNeeded.SelectedItems) &gt; 1,<br>        &quot;Both&quot;,<br>        If(<br>            First(lstChannelsNeeded.SelectedItemsText).Value = &quot;Email&quot;,<br>            &quot;Email&quot;,<br>            First(lstChannelsNeeded.SelectedItems).Value = &quot;SMS&quot;,<br>            &quot;SMS&quot;<br>        )<br>    )<br>);<br>Set(<br>    glbTemplates,<br>    CreateTemplate.Run(<br>        inpAlertSenderRequest.Text,<br>        glbChannel<br>    )<br>);<br>Navigate(<br>    &#39;Send Screen&#39;,<br>    Transition.Push<br>)</code></pre><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property | Value                                                                                                                                                                            |
| -------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Start&quot;</code><td style="background-color:#ffcccc; width:50%;">"Button"</td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                                        |
| ---------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <code>Align.Center</code>                                                                                                                                                                    |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                                                               |
| BorderThickness        | <code>2</code>                                                                                                                                                                               |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                                                |
| FocusedBorderThickness | <code>4</code>                                                                                                                                                                               |
| Font                   | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                                                        |
| FontWeight             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>FontWeight.Lighter</code><td style="background-color:#ffcccc; width:50%;">FontWeight.Semibold</td></tr></table> |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>51</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                                  |
| Italic                 | <code>false</code>                                                                                                                                                                           |
| RadiusBottomLeft       | <code>10</code>                                                                                                                                                                              |
| RadiusBottomRight      | <code>10</code>                                                                                                                                                                              |
| RadiusTopLeft          | <code>10</code>                                                                                                                                                                              |
| RadiusTopRight         | <code>10</code>                                                                                                                                                                              |
| Size                   | <code>15</code>                                                                                                                                                                              |
| Strikethrough          | <code>false</code>                                                                                                                                                                           |
| Underline              | <code>false</code>                                                                                                                                                                           |
| VerticalAlign          | <code>VerticalAlign.Middle</code>                                                                                                                                                            |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>554</code><td style="background-color:#ffcccc; width:50%;">160</td></tr></table>                                |
| X                      | <code>406</code>                                                                                                                                                                             |
| Y                      | <code>686</code>                                                                                                                                                                             |
| ZIndex                 | <code>6</code>                                                                                                                                                                               |

### Color Properties

| Property            | Value                                                                                                                 |
| ------------------- | --------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <code>ColorFade(Self.Fill, -15%)</code>                                                                               |
| Color               | <table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table> |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table> |
| DisabledColor       | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table> |
| DisabledFill        | <table border="0"><tr><td>RGBA(244, 244, 244, 1)</td></tr><tr><td style="background-color:#F4F4F4"></td></tr></table> |
| Fill                | <table border="0"><tr><td>RGBA(56, 96, 178, 1)</td></tr><tr><td style="background-color:#3860B2"></td></tr></table>   |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                         |
| HoverBorderColor    | <code>ColorFade(Self.BorderColor, 20%)</code>                                                                         |
| HoverColor          | <table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table> |
| HoverFill           | <code>ColorFade(RGBA(56, 96, 178, 1), -20%)</code>                                                                    |
| PressedBorderColor  | <code>Self.Fill</code>                                                                                                |
| PressedColor        | <code>Self.Fill</code>                                                                                                |
| PressedFill         | <code>Self.Color</code>                                                                                               |

### Child & Parent Controls

| Property       | Value        |
| -------------- | ------------ |
| Parent Control | Start Screen |

## icoContosoSchoolStart

| Property                    | Value      |
| --------------------------- | ---------- |
| ![icon](resources/icon.png) | Type: icon |

### Design

| Property               | Value                                                                                                                                                                    |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderStyle            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| BorderThickness        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| DisplayMode            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| FocusedBorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>2</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>64</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| Icon                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Icon.Printing3D</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>   |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>64</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X                      | <code>35</code>                                                                                                                                                          |
| Y                      | <code>34</code>                                                                                                                                                          |
| ZIndex                 | <code>3</code>                                                                                                                                                           |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| DisabledBorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| DisabledColor       | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(244, 244, 244, 1)</td></tr><tr><td style="background-color:#F4F4F4"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| DisabledFill        | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                     |
| Fill                | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <code>ColorFade(Self.BorderColor, 20%)</code>                                                                                                                                                                                                                                                                                              |
| HoverColor          | <code>ColorFade(Self.Color, 20%)</code>                                                                                                                                                                                                                                                                                                    |
| HoverFill           | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                     |
| PressedBorderColor  | <code>ColorFade(Self.BorderColor, -20%)</code>                                                                                                                                                                                                                                                                                             |
| PressedColor        | <code>ColorFade(Self.Color, -20%)</code>                                                                                                                                                                                                                                                                                                   |
| PressedFill         | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value        |
| -------------- | ------------ |
| Parent Control | Start Screen |

## inpAlertSenderRequest

| Property                    | Value      |
| --------------------------- | ---------- |
| ![text](resources/text.png) | Type: text |

### Data

| Property    | Value                                                                                                                                                                                                                |
| ----------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Default     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><td style="background-color:#ffcccc; width:50%;">"Text input"</td></tr></table>                                                               |
| DelayOutput | <code>false</code>                                                                                                                                                                                                   |
| HintText    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Enter a description of the alert you want to send&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                                        |
| ---------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <code>Align.Left</code>                                                                                                                                                                      |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                                                               |
| BorderThickness        | <code>2</code>                                                                                                                                                                               |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                                                |
| FocusedBorderThickness | <code>4</code>                                                                                                                                                                               |
| Font                   | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                                                        |
| FontWeight             | <code>FontWeight.Normal</code>                                                                                                                                                               |
| Format                 | <code>TextFormat.Text</code>                                                                                                                                                                 |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>387</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                                 |
| Italic                 | <code>false</code>                                                                                                                                                                           |
| Mode                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>TextMode.MultiLine</code><td style="background-color:#ffcccc; width:50%;">TextMode.SingleLine</td></tr></table> |
| RadiusBottomLeft       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                    |
| RadiusBottomRight      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                    |
| RadiusTopLeft          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                    |
| RadiusTopRight         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                    |
| Size                   | <code>13</code>                                                                                                                                                                              |
| Strikethrough          | <code>false</code>                                                                                                                                                                           |
| Underline              | <code>false</code>                                                                                                                                                                           |
| VirtualKeyboardMode    | <code>VirtualKeyboardMode.Auto</code>                                                                                                                                                        |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>630</code><td style="background-color:#ffcccc; width:50%;">320</td></tr></table>                                |
| X                      | <code>99</code>                                                                                                                                                                              |
| Y                      | <code>240</code>                                                                                                                                                                             |
| ZIndex                 | <code>5</code>                                                                                                                                                                               |

### Color Properties

| Property            | Value                                                                                                                 |
| ------------------- | --------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table>    |
| Color               | <table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table>       |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table> |
| DisabledColor       | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table> |
| DisabledFill        | <table border="0"><tr><td>RGBA(244, 244, 244, 1)</td></tr><tr><td style="background-color:#F4F4F4"></td></tr></table> |
| Fill                | <table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table> |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                         |
| HoverBorderColor    | <table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table>    |
| HoverColor          | <table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table>       |
| HoverFill           | <table border="0"><tr><td>RGBA(186, 202, 226, 1)</td></tr><tr><td style="background-color:#BACAE2"></td></tr></table> |
| PressedBorderColor  | <code>Self.HoverBorderColor</code>                                                                                    |
| PressedColor        | <code>Self.Color</code>                                                                                               |
| PressedFill         | <code>Self.Fill</code>                                                                                                |

### Child & Parent Controls

| Property       | Value        |
| -------------- | ------------ |
| Parent Control | Start Screen |

## lblAlertSenderStart

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![label](resources/label.png) | Type: label |

### Data

| Property | Value                                                                                                                                                                                 |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Live     | <code>Live.Off</code>                                                                                                                                                                 |
| Role     | <code>TextRole.Default</code>                                                                                                                                                         |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Alert Sender&quot;</code><td style="background-color:#ffcccc; width:50%;">"Text"</td></tr></table> |

### Design

| Property               | Value                                                                                                                                                         |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <code>Align.Left</code>                                                                                                                                       |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                                |
| BorderThickness        | <code>0</code>                                                                                                                                                |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                 |
| FocusedBorderThickness | <code>0</code>                                                                                                                                                |
| Font                   | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                         |
| FontWeight             | <code>FontWeight.Normal</code>                                                                                                                                |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>47</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>   |
| Italic                 | <code>false</code>                                                                                                                                            |
| LineHeight             | <code>1.2</code>                                                                                                                                              |
| Overflow               | <code>Overflow.Hidden</code>                                                                                                                                  |
| PaddingBottom          | <code>5</code>                                                                                                                                                |
| PaddingLeft            | <code>5</code>                                                                                                                                                |
| PaddingRight           | <code>5</code>                                                                                                                                                |
| PaddingTop             | <code>5</code>                                                                                                                                                |
| Size                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>20</code><td style="background-color:#ffcccc; width:50%;">13</td></tr></table>   |
| Strikethrough          | <code>false</code>                                                                                                                                            |
| Underline              | <code>false</code>                                                                                                                                            |
| VerticalAlign          | <code>VerticalAlign.Middle</code>                                                                                                                             |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>186</code><td style="background-color:#ffcccc; width:50%;">150</td></tr></table> |
| X                      | <code>99</code>                                                                                                                                               |
| Y                      | <code>169</code>                                                                                                                                              |
| ZIndex                 | <code>4</code>                                                                                                                                                |

### Color Properties

| Property            | Value                                                                                                                 |
| ------------------- | --------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table>    |
| Color               | <table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table>       |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(56, 56, 56, 1)</td></tr><tr><td style="background-color:#383838"></td></tr></table>    |
| DisabledColor       | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table> |
| DisabledFill        | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>       |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>       |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                         |
| HoverBorderColor    | <code>Self.BorderColor</code>                                                                                         |
| HoverColor          | <code>Self.Color</code>                                                                                               |
| HoverFill           | <code>Self.Fill</code>                                                                                                |
| PressedBorderColor  | <code>Self.BorderColor</code>                                                                                         |
| PressedColor        | <code>Self.Color</code>                                                                                               |
| PressedFill         | <code>Self.Fill</code>                                                                                                |

### Child & Parent Controls

| Property       | Value        |
| -------------- | ------------ |
| Parent Control | Start Screen |

## lblChannelsNeeded

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![label](resources/label.png) | Type: label |

### Data

| Property | Value                                                                                                                                                                                     |
| -------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Live     | <code>Live.Off</code>                                                                                                                                                                     |
| Role     | <code>TextRole.Default</code>                                                                                                                                                             |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Channels Needed:&quot;</code><td style="background-color:#ffcccc; width:50%;">"Text"</td></tr></table> |

### Design

| Property               | Value                                                                                                                                                         |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <code>Align.Left</code>                                                                                                                                       |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                                |
| BorderThickness        | <code>0</code>                                                                                                                                                |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                 |
| FocusedBorderThickness | <code>0</code>                                                                                                                                                |
| Font                   | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                         |
| FontWeight             | <code>FontWeight.Normal</code>                                                                                                                                |
| Height                 | <code>40</code>                                                                                                                                               |
| Italic                 | <code>false</code>                                                                                                                                            |
| LineHeight             | <code>1.2</code>                                                                                                                                              |
| Overflow               | <code>Overflow.Hidden</code>                                                                                                                                  |
| PaddingBottom          | <code>5</code>                                                                                                                                                |
| PaddingLeft            | <code>5</code>                                                                                                                                                |
| PaddingRight           | <code>5</code>                                                                                                                                                |
| PaddingTop             | <code>5</code>                                                                                                                                                |
| Size                   | <code>13</code>                                                                                                                                               |
| Strikethrough          | <code>false</code>                                                                                                                                            |
| Underline              | <code>false</code>                                                                                                                                            |
| VerticalAlign          | <code>VerticalAlign.Middle</code>                                                                                                                             |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>257</code><td style="background-color:#ffcccc; width:50%;">150</td></tr></table> |
| X                      | <code>885</code>                                                                                                                                              |
| Y                      | <code>200</code>                                                                                                                                              |
| ZIndex                 | <code>9</code>                                                                                                                                                |

### Color Properties

| Property            | Value                                                                                                                 |
| ------------------- | --------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table>    |
| Color               | <table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table>       |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(56, 56, 56, 1)</td></tr><tr><td style="background-color:#383838"></td></tr></table>    |
| DisabledColor       | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table> |
| DisabledFill        | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>       |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>       |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                         |
| HoverBorderColor    | <code>Self.BorderColor</code>                                                                                         |
| HoverColor          | <code>Self.Color</code>                                                                                               |
| HoverFill           | <code>Self.Fill</code>                                                                                                |
| PressedBorderColor  | <code>Self.BorderColor</code>                                                                                         |
| PressedColor        | <code>Self.Color</code>                                                                                               |
| PressedFill         | <code>Self.Fill</code>                                                                                                |

### Child & Parent Controls

| Property       | Value        |
| -------------- | ------------ |
| Parent Control | Start Screen |

## lblContosoSchoolStart

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![label](resources/label.png) | Type: label |

### Data

| Property | Value                                                                                                                                                                                   |
| -------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Live     | <code>Live.Off</code>                                                                                                                                                                   |
| Role     | <code>TextRole.Default</code>                                                                                                                                                           |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Contoso School&quot;</code><td style="background-color:#ffcccc; width:50%;">"Text"</td></tr></table> |

### Design

| Property               | Value                                                                                                                                                         |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <code>Align.Left</code>                                                                                                                                       |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                                |
| BorderThickness        | <code>0</code>                                                                                                                                                |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                 |
| FocusedBorderThickness | <code>0</code>                                                                                                                                                |
| Font                   | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                         |
| FontWeight             | <code>FontWeight.Normal</code>                                                                                                                                |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>84</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>   |
| Italic                 | <code>false</code>                                                                                                                                            |
| LineHeight             | <code>1.2</code>                                                                                                                                              |
| Overflow               | <code>Overflow.Hidden</code>                                                                                                                                  |
| PaddingBottom          | <code>5</code>                                                                                                                                                |
| PaddingLeft            | <code>5</code>                                                                                                                                                |
| PaddingRight           | <code>5</code>                                                                                                                                                |
| PaddingTop             | <code>5</code>                                                                                                                                                |
| Size                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">13</td></tr></table>   |
| Strikethrough          | <code>false</code>                                                                                                                                            |
| Underline              | <code>false</code>                                                                                                                                            |
| VerticalAlign          | <code>VerticalAlign.Middle</code>                                                                                                                             |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>378</code><td style="background-color:#ffcccc; width:50%;">150</td></tr></table> |
| X                      | <code>120</code>                                                                                                                                              |
| Y                      | <code>24</code>                                                                                                                                               |
| ZIndex                 | <code>2</code>                                                                                                                                                |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                         |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table> |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(56, 56, 56, 1)</td></tr><tr><td style="background-color:#383838"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| DisabledColor       | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table>                                                                                                                                                                                                                                                                                         |
| DisabledFill        | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                               |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                               |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                                 |
| HoverBorderColor    | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                                 |
| HoverColor          | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                       |
| HoverFill           | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                        |
| PressedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                                 |
| PressedColor        | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                       |
| PressedFill         | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                        |

### Child & Parent Controls

| Property       | Value        |
| -------------- | ------------ |
| Parent Control | Start Screen |

## lstChannelsNeeded

| Property                          | Value         |
| --------------------------------- | ------------- |
| ![listbox](resources/listbox.png) | Type: listbox |

### Data

| Property | Value                                                                                                                                                                                                    |
| -------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Items    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>[&quot;Email&quot;, &quot;SMS&quot;]</code><td style="background-color:#ffcccc; width:50%;">ListboxSample</td></tr></table> |

### Design

| Property               | Value                                                                                                                                                        |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                               |
| BorderThickness        | <code>2</code>                                                                                                                                               |
| DisabledSelectionColor | <table border="0"><tr><td>RGBA(244, 244, 244, 1)</td></tr><tr><td style="background-color:#F4F4F4"></td></tr></table>                                        |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                |
| FocusedBorderThickness | <code>4</code>                                                                                                                                               |
| Font                   | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                        |
| FontWeight             | <code>FontWeight.Normal</code>                                                                                                                               |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>89</code><td style="background-color:#ffcccc; width:50%;">135</td></tr></table> |
| PaddingBottom          | <code>0</code>                                                                                                                                               |
| PaddingLeft            | <code>0</code>                                                                                                                                               |
| PaddingRight           | <code>0</code>                                                                                                                                               |
| PaddingTop             | <code>0</code>                                                                                                                                               |
| Size                   | <code>13</code>                                                                                                                                              |
| Width                  | <code>328</code>                                                                                                                                             |
| X                      | <code>885</code>                                                                                                                                             |
| Y                      | <code>240</code>                                                                                                                                             |
| ZIndex                 | <code>8</code>                                                                                                                                               |

### Color Properties

| Property              | Value                                                                                                                 |
| --------------------- | --------------------------------------------------------------------------------------------------------------------- |
| BorderColor           | <table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table>    |
| Color                 | <table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table>       |
| DisabledBorderColor   | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table> |
| DisabledColor         | <table border="0"><tr><td>RGBA(186, 186, 186, 1)</td></tr><tr><td style="background-color:#BABABA"></td></tr></table> |
| DisabledFill          | <table border="0"><tr><td>RGBA(242, 242, 242, 1)</td></tr><tr><td style="background-color:#F2F2F2"></td></tr></table> |
| DisabledSelectionFill | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table> |
| Fill                  | <table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table> |
| FocusedBorderColor    | <code>Self.BorderColor</code>                                                                                         |
| HoverBorderColor      | <code>ColorFade(Self.BorderColor, 15%)</code>                                                                         |
| HoverColor            | <table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table>       |
| HoverFill             | <table border="0"><tr><td>RGBA(186, 202, 226, 1)</td></tr><tr><td style="background-color:#BACAE2"></td></tr></table> |
| PressedBorderColor    | <code>Self.HoverBorderColor</code>                                                                                    |
| PressedColor          | <table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table> |
| PressedFill           | <table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table>    |
| SelectionColor        | <table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table> |
| SelectionFill         | <table border="0"><tr><td>RGBA(56, 96, 178, 1)</td></tr><tr><td style="background-color:#3860B2"></td></tr></table>   |

### Child & Parent Controls

| Property       | Value        |
| -------------- | ------------ |
| Parent Control | Start Screen |

## rectHeaderBackgroundStart

| Property                              | Value           |
| ------------------------------------- | --------------- |
| ![rectangle](resources/rectangle.png) | Type: rectangle |

### Design

| Property               | Value                                                                                                                                                                    |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderStyle            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| BorderThickness        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| DisplayMode            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| FocusedBorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>2</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>124</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>               |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>1366</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>              |
| X                      | <code>0</code>                                                                                                                                                           |
| Y                      | <code>0</code>                                                                                                                                                           |
| ZIndex                 | <code>1</code>                                                                                                                                                           |

### Color Properties

| Property           | Value                                                                                                                                                                                                                                                                                                                                    |
| ------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>  |
| DisabledFill       | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                   |
| Fill               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(56, 96, 178, 1)</td></tr><tr><td style="background-color:#3860B2"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| FocusedBorderColor | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                            |
| HoverFill          | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                   |
| PressedFill        | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                   |

### Child & Parent Controls

| Property       | Value        |
| -------------- | ------------ |
| Parent Control | Start Screen |
