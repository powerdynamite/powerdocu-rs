# Power App Documentation - Prompt Manager

| Property                   | Value                                                                               |
| -------------------------- | ----------------------------------------------------------------------------------- |
| App Name                   | Prompt Manager                                                                      |
| App Logo                   | ![App Logo](resources/applogo.png)                                                  |
| Documentation generated at | Sunday, December 13, 2026 7:23 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.4.0) |

- [Solution](../solution-PromptManager.md)
- [Overview](index-Prompt-Manager.md)
- [App Details](appdetails-Prompt-Manager.md)
- [Variables](variables-Prompt-Manager.md)
- [DataSources](datasources-Prompt-Manager.md)
- [Resources](resources-Prompt-Manager.md)
- [Controls](controls-Prompt-Manager.md)

## MyProfile

| Property                        | Value        |
| ------------------------------- | ------------ |
| ![screen](resources/screen.png) | Type: screen |

### Behavior

| Property  | Value |
| --------- | ----- |
| OnVisible |       |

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

| Property      | Value               |
| ------------- | ------------------- |
| Child Control | ScreenContainer1\_1 |

## BackIconButton1\_1

| Property                    | Value      |
| --------------------------- | ---------- |
| ![icon](resources/icon.png) | Type: icon |

### Behavior

| Property | Value                                                                                                                                                                                         |
| -------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>UpdateContext({ itemSelected: false })</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property        | Value                                                                                                                                                                   |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Back&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                                                                                      |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderStyle            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                   |
| BorderThickness        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                   |
| DisplayMode            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                    |
| FocusedBorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                   |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>50</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                  |
| Icon                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Icon.ChevronLeft</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                    |
| PaddingBottom          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                  |
| PaddingLeft            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                  |
| PaddingRight           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                  |
| PaddingTop             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                  |
| TabIndex               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                   |
| Visible                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(MyProfile.Size = ScreenSize.Small, And(!editMode, !newMode, !deleteMode), false)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>50</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                  |
| X                      | <code>0</code>                                                                                                                                                                                                                             |
| Y                      | <code>0</code>                                                                                                                                                                                                                             |
| ZIndex                 | <code>1</code>                                                                                                                                                                                                                             |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 120, 212, 1)</td></tr><tr><td style="background-color:#0078D4"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>   |
| DisabledBorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(245, 245, 245, 1)</td></tr><tr><td style="background-color:#F5F5F5"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| DisabledColor       | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(225, 223, 221, 1)</td></tr><tr><td style="background-color:#E1DFDD"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| DisabledFill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Fill                | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| HoverColor          | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(16, 110, 190, 1)</td></tr><tr><td style="background-color:#106EBE"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>  |
| HoverFill           | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| PressedBorderColor  | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| PressedColor        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(16, 110, 190, 1)</td></tr><tr><td style="background-color:#106EBE"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>  |
| PressedFill         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |

### Child & Parent Controls

| Property       | Value                             |
| -------------- | --------------------------------- |
| Parent Control | SelectedRecordHeaderContainer1\_1 |

## BottomContainer1\_1

| Property                                                                      | Value                               |
| ----------------------------------------------------------------------------- | ----------------------------------- |
| ![horizontalAutoLayoutContainer](resources/horizontalAutoLayoutContainer.png) | Type: horizontalAutoLayoutContainer |

### Design

| Property             | Value                                                                                                                                                                             |
| -------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>          |
| ChildTabPriority     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                       |
| DisplayMode          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>           |
| DropShadow           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DropShadow.None</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>            |
| Height               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>200</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                        |
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Stretch</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>   |
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutDirection.Horizontal</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>16</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Auto</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>            |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                       |
| PaddingBottom        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>2</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| PaddingLeft          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>2</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| PaddingRight         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>2</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| PaddingTop           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>2</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| RadiusBottomLeft     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| RadiusBottomRight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| RadiusTopLeft        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| RadiusTopRight       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>500</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                        |
| X                    | <code>0</code>                                                                                                                                                                    |
| Y                    | <code>0</code>                                                                                                                                                                    |
| ZIndex               | <code>3</code>                                                                                                                                                                    |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                      |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(245, 245, 245, 1)</td></tr><tr><td style="background-color:#F5F5F5"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Child Control  | ResultsContainer\_1 |
| Child Control  | MainContainer1\_1   |
| Parent Control | ScreenContainer1\_1 |

## Button2\_1

| Property                        | Value        |
| ------------------------------- | ------------ |
| ![button](resources/button.png) | Type: button |

### Behavior

| Property | Value                                                                                                                                                                      |
| -------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Navigate(MyProfile)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property | Value                                                                                                                                                                                                                                                  |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Left(User().FullName,1) &amp; Left(Last(Split(User().FullName, &quot; &quot;)).Value,1)</code><td style="background-color:#ffcccc; width:50%;">"Button"</td></tr></table> |

### Design

| Property               | Value                                                                                                                                                        |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Align                  | <code>Align.Center</code>                                                                                                                                    |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                               |
| BorderThickness        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>1</code><td style="background-color:#ffcccc; width:50%;">2</td></tr></table>    |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                |
| FocusedBorderThickness | <code>4</code>                                                                                                                                               |
| Font                   | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                        |
| FontWeight             | <code>FontWeight.Semibold</code>                                                                                                                             |
| Height                 | <code>40</code>                                                                                                                                              |
| Italic                 | <code>false</code>                                                                                                                                           |
| PaddingBottom          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| PaddingLeft            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| PaddingRight           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| PaddingTop             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| RadiusBottomLeft       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>100</code><td style="background-color:#ffcccc; width:50%;">10</td></tr></table> |
| RadiusBottomRight      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>100</code><td style="background-color:#ffcccc; width:50%;">10</td></tr></table> |
| RadiusTopLeft          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>100</code><td style="background-color:#ffcccc; width:50%;">10</td></tr></table> |
| RadiusTopRight         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>100</code><td style="background-color:#ffcccc; width:50%;">10</td></tr></table> |
| Size                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;">15</td></tr></table>  |
| Strikethrough          | <code>false</code>                                                                                                                                           |
| Underline              | <code>false</code>                                                                                                                                           |
| VerticalAlign          | <code>VerticalAlign.Middle</code>                                                                                                                            |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>40</code><td style="background-color:#ffcccc; width:50%;">160</td></tr></table> |
| X                      | <code>0</code>                                                                                                                                               |
| Y                      | <code>0</code>                                                                                                                                               |
| ZIndex                 | <code>1</code>                                                                                                                                               |

### Color Properties

| Property            | Value                                                                                                                 |
| ------------------- | --------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <code>ColorFade(Self.Fill, -15%)</code>                                                                               |
| Color               | <table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table> |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table> |
| DisabledColor       | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table> |
| DisabledFill        | <table border="0"><tr><td>RGBA(244, 244, 244, 1)</td></tr><tr><td style="background-color:#F4F4F4"></td></tr></table> |
| Fill                | <code>ColorValue(&quot;#287086&quot;)</code>                                                                          |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                         |
| HoverBorderColor    | <code>ColorFade(Self.BorderColor, 20%)</code>                                                                         |
| HoverColor          | <table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table> |
| HoverFill           | <code>ColorFade(ColorValue(&quot;#287086&quot;), -20%)</code>                                                         |
| PressedBorderColor  | <code>Self.Fill</code>                                                                                                |
| PressedColor        | <code>Self.Fill</code>                                                                                                |
| PressedFill         | <code>Self.Color</code>                                                                                               |

### Child & Parent Controls

| Property       | Value         |
| -------------- | ------------- |
| Parent Control | Container3\_3 |

## Button2\_3

| Property                        | Value        |
| ------------------------------- | ------------ |
| ![button](resources/button.png) | Type: button |

### Behavior

| Property | Value                                                                                                                                                                      |
| -------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Navigate(MyProfile)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property | Value                                                                                                                                                                                                                                          |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(Landing.Size = ScreenSize.Small, &quot;Profile&quot;,&quot;My Profile&quot;)</code><td style="background-color:#ffcccc; width:50%;">"Button"</td></tr></table> |
| Tooltip  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;View your profile&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                           |

### Design

| Property               | Value                                                                                                                                                                                                   |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <code>Align.Center</code>                                                                                                                                                                               |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                                                                          |
| BorderThickness        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">2</td></tr></table>                                               |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                                                           |
| FocusedBorderThickness | <code>4</code>                                                                                                                                                                                          |
| Font                   | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                                                                   |
| FontWeight             | <code>FontWeight.Semibold</code>                                                                                                                                                                        |
| Height                 | <code>40</code>                                                                                                                                                                                         |
| Italic                 | <code>false</code>                                                                                                                                                                                      |
| PaddingBottom          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                |
| PaddingLeft            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                |
| PaddingRight           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                |
| PaddingTop             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                |
| RadiusBottomLeft       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">10</td></tr></table>                                              |
| RadiusBottomRight      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">10</td></tr></table>                                              |
| RadiusTopLeft          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">10</td></tr></table>                                              |
| RadiusTopRight         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">10</td></tr></table>                                              |
| Size                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;">15</td></tr></table>                                             |
| Strikethrough          | <code>false</code>                                                                                                                                                                                      |
| Underline              | <code>false</code>                                                                                                                                                                                      |
| VerticalAlign          | <code>VerticalAlign.Middle</code>                                                                                                                                                                       |
| Visible                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(Landing.Size = ScreenSize.Small, false, true)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>100</code><td style="background-color:#ffcccc; width:50%;">160</td></tr></table>                                           |
| X                      | <code>0</code>                                                                                                                                                                                          |
| Y                      | <code>0</code>                                                                                                                                                                                          |
| ZIndex                 | <code>2</code>                                                                                                                                                                                          |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                            |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <code>ColorFade(Self.Fill, -15%)</code>                                                                                                                                                                                                                                                                                                                                                                          |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(51, 51, 51, 1)</td></tr><tr><td style="background-color:#333333"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td></tr></table> |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| DisabledColor       | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| DisabledFill        | <table border="0"><tr><td>RGBA(244, 244, 244, 1)</td></tr><tr><td style="background-color:#F4F4F4"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| Fill                | <code>Color.Transparent</code>                                                                                                                                                                                                                                                                                                                                                                                   |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| HoverBorderColor    | <code>ColorFade(Self.BorderColor, 20%)</code>                                                                                                                                                                                                                                                                                                                                                                    |
| HoverColor          | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                          |
| HoverFill           | <code>Color.Transparent</code>                                                                                                                                                                                                                                                                                                                                                                                   |
| PressedBorderColor  | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                           |
| PressedColor        | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                          |
| PressedFill         | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                           |

### Child & Parent Controls

| Property       | Value         |
| -------------- | ------------- |
| Parent Control | Container3\_5 |

## ButtonCanvas1\_3

| Property                                                                                    | Value                                       |
| ------------------------------------------------------------------------------------------- | ------------------------------------------- |
| ![PowerApps\_CoreControls\_ButtonCanvas](resources/PowerApps_CoreControls_ButtonCanvas.png) | Type: PowerApps\_CoreControls\_ButtonCanvas |

### Behavior

| Property | Value                                                                                                                                                                                                    |
| -------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>NewForm(Form1); UpdateContext({ newMode: true });</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property        | Value                                                                                                                                                                                            |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Create new prompt&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>             |
| Appearance      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;ButtonCanvas.Appearance&#39;.Primary</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Text            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;+ NEW PROMPT&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                  |

### Design

| Property    | Value                                                                                                                                                                                                                             |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                                                                                     |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>36</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                                                                       |
| Visible     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataSourceInfo(&#39;Prompt Libraries&#39;,DataSourceInfo.CreatePermission)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>140</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table>                                                                      |
| X           | <code>0</code>                                                                                                                                                                                                                    |
| Y           | <code>0</code>                                                                                                                                                                                                                    |
| ZIndex      | <code>1</code>                                                                                                                                                                                                                    |

### Child & Parent Controls

| Property       | Value         |
| -------------- | ------------- |
| Parent Control | Container6\_1 |

## Category1\_1

| Property                                    | Value              |
| ------------------------------------------- | ------------------ |
| ![pcfDataField](resources/pcfDataField.png) | Type: pcfDataField |

### Data

| Property         | Value                                                                                                                                                                             |
| ---------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FieldDisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Category&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>       |
| FieldName        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;cr84c_category&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| FieldType        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;s&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>              |
| FieldVariantName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;textualColumn&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| Order            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>1</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |

### Design

| Property | Value                                                                                                                                                      |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Height   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>100</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>100</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| X        | <code>0</code>                                                                                                                                             |
| Y        | <code>0</code>                                                                                                                                             |
| ZIndex   | <code>9</code>                                                                                                                                             |

### Child & Parent Controls

| Property       | Value              |
| -------------- | ------------------ |
| Parent Control | ComboboxCanvas1\_1 |

## Category\_DataCard1\_1

| Property                                      | Value               |
| --------------------------------------------- | ------------------- |
| ![typedDataCard](resources/typedDataCard.png) | Type: typedDataCard |

### Data

| Property    | Value                                                                                                                                                                                                                                                      |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DataField   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;cr84c_Category&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                          |
| Default     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.Category</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                   |
| DisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataSourceInfo([@&#39;Prompt Libraries&#39;],DataSourceInfo.DisplayName,&quot;cr84c_Category&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Required    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                               |
| Update      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ComboboxCanvas1_1.Selected //DataCardValue2.Selected</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                |

### Design

| Property    | Value                                                                                                                                                                     |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>50</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>360</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X           | <code>0</code>                                                                                                                                                            |
| Y           | <code>1</code>                                                                                                                                                            |
| ZIndex      | <code>1</code>                                                                                                                                                            |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                   |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |

### Child & Parent Controls

| Property       | Value              |
| -------------- | ------------------ |
| Child Control  | StarVisible2\_1    |
| Child Control  | DataCardKey2\_1    |
| Child Control  | DataCardValue2\_1  |
| Child Control  | ComboboxCanvas1\_1 |
| Child Control  | ErrorMessage2\_1   |
| Parent Control | Form1\_1           |

## ComboboxCanvas1\_1

| Property                                                                                        | Value                                         |
| ----------------------------------------------------------------------------------------------- | --------------------------------------------- |
| ![PowerApps\_CoreControls\_ComboboxCanvas](resources/PowerApps_CoreControls_ComboboxCanvas.png) | Type: PowerApps\_CoreControls\_ComboboxCanvas |

### Data

| Property             | Value                                                                                                                                                                                                            |
| -------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Category&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                      |
| DefaultSelectedItems | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Default</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                            |
| Items                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;Prompt Categories&#39;</code><td style="background-color:#ffcccc; width:50%;">["Item 1", "Item 2", "Item 3"]</td></tr></table> |

### Design

| Property    | Value                                                                                                                                                                       |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                               |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>39</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                 |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 60</code><td style="background-color:#ffcccc; width:50%;">320</td></tr></table> |
| X           | <code>30</code>                                                                                                                                                             |
| Y           | <code>50</code>                                                                                                                                                             |
| ZIndex      | <code>5</code>                                                                                                                                                              |

### Child & Parent Controls

| Property       | Value                  |
| -------------- | ---------------------- |
| Child Control  | Category1\_1           |
| Child Control  | Created On1\_1         |
| Parent Control | Category\_DataCard1\_1 |

## ComboboxCanvas2\_1

| Property                                                                                        | Value                                         |
| ----------------------------------------------------------------------------------------------- | --------------------------------------------- |
| ![PowerApps\_CoreControls\_ComboboxCanvas](resources/PowerApps_CoreControls_ComboboxCanvas.png) | Type: PowerApps\_CoreControls\_ComboboxCanvas |

### Data

| Property             | Value                                                                                                                                                                                                          |
| -------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Product&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                     |
| DefaultSelectedItems | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Default</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                          |
| Items                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;Prompt Products&#39;</code><td style="background-color:#ffcccc; width:50%;">["Item 1", "Item 2", "Item 3"]</td></tr></table> |

### Design

| Property    | Value                                                                                                                                                                       |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                               |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>40</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                 |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 60</code><td style="background-color:#ffcccc; width:50%;">320</td></tr></table> |
| X           | <code>30</code>                                                                                                                                                             |
| Y           | <code>49</code>                                                                                                                                                             |
| ZIndex      | <code>5</code>                                                                                                                                                              |

### Child & Parent Controls

| Property       | Value                 |
| -------------- | --------------------- |
| Child Control  | Product1\_1           |
| Child Control  | Created On2\_1        |
| Parent Control | Product\_DataCard1\_1 |

## Container1\_1

| Property                                                                  | Value                             |
| ------------------------------------------------------------------------- | --------------------------------- |
| ![verticalAutoLayoutContainer](resources/verticalAutoLayoutContainer.png) | Type: verticalAutoLayoutContainer |

### Design

| Property             | Value                                                                                                                                                                              |
| -------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>           |
| ChildTabPriority     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                        |
| DisplayMode          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>            |
| DropShadow           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DropShadow.None</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>             |
| Height               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>70</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Stretch</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>    |
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutDirection.Vertical</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>    |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                           |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Auto</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>             |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>         |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>         |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                       |
| RadiusBottomLeft     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                           |
| RadiusBottomRight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                           |
| RadiusTopLeft        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                           |
| RadiusTopRight       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                           |
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>500</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| X                    | <code>0</code>                                                                                                                                                                     |
| Y                    | <code>0</code>                                                                                                                                                                     |
| ZIndex               | <code>2</code>                                                                                                                                                                     |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Child Control  | TextCanvas1\_2      |
| Parent Control | HeaderContainer1\_1 |

## Container1\_2

| Property                                                                  | Value                             |
| ------------------------------------------------------------------------- | --------------------------------- |
| ![verticalAutoLayoutContainer](resources/verticalAutoLayoutContainer.png) | Type: verticalAutoLayoutContainer |

### Design

| Property             | Value                                                                                                                                                                              |
| -------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>           |
| ChildTabPriority     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                        |
| DisplayMode          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>            |
| DropShadow           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DropShadow.None</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>             |
| Height               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>70</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Stretch</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>    |
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutDirection.Vertical</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>    |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                           |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Auto</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>             |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>         |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>         |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                       |
| RadiusBottomLeft     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                           |
| RadiusBottomRight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                           |
| RadiusTopLeft        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                           |
| RadiusTopRight       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                           |
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>500</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| X                    | <code>0</code>                                                                                                                                                                     |
| Y                    | <code>0</code>                                                                                                                                                                     |
| ZIndex               | <code>1</code>                                                                                                                                                                     |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Child Control  | Icon2               |
| Parent Control | HeaderContainer1\_1 |

## Container2\_1

| Property                                                                      | Value                               |
| ----------------------------------------------------------------------------- | ----------------------------------- |
| ![horizontalAutoLayoutContainer](resources/horizontalAutoLayoutContainer.png) | Type: horizontalAutoLayoutContainer |

### Design

| Property             | Value                                                                                                                                                                             |
| -------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>          |
| ChildTabPriority     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                       |
| DisplayMode          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>           |
| DropShadow           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DropShadow.Light</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>           |
| Height               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>40</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutDirection.Horizontal</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Auto</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>            |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                      |
| RadiusBottomLeft     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| RadiusBottomRight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| RadiusTopLeft        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| RadiusTopRight       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>500</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                        |
| X                    | <code>0</code>                                                                                                                                                                    |
| Y                    | <code>0</code>                                                                                                                                                                    |
| ZIndex               | <code>4</code>                                                                                                                                                                    |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Child Control  | TextCanvas2\_1      |
| Parent Control | ResultsContainer\_1 |

## Container3\_3

| Property                                                                  | Value                             |
| ------------------------------------------------------------------------- | --------------------------------- |
| ![verticalAutoLayoutContainer](resources/verticalAutoLayoutContainer.png) | Type: verticalAutoLayoutContainer |

### Design

| Property             | Value                                                                                                                                                                              |
| -------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>           |
| ChildTabPriority     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                        |
| DisplayMode          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>            |
| DropShadow           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DropShadow.None</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>             |
| Height               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>200</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutDirection.Vertical</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>    |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                           |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Auto</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>             |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>         |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>         |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                       |
| RadiusBottomLeft     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                           |
| RadiusBottomRight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                           |
| RadiusTopLeft        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                           |
| RadiusTopRight       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                           |
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>500</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| X                    | <code>0</code>                                                                                                                                                                     |
| Y                    | <code>0</code>                                                                                                                                                                     |
| ZIndex               | <code>4</code>                                                                                                                                                                     |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Child Control  | Button2\_1          |
| Parent Control | HeaderContainer1\_1 |

## Container3\_5

| Property                                                                  | Value                             |
| ------------------------------------------------------------------------- | --------------------------------- |
| ![verticalAutoLayoutContainer](resources/verticalAutoLayoutContainer.png) | Type: verticalAutoLayoutContainer |

### Design

| Property             | Value                                                                                                                                                                              |
| -------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>           |
| ChildTabPriority     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                        |
| DisplayMode          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>            |
| DropShadow           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DropShadow.None</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>             |
| Height               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>200</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutDirection.Vertical</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>    |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                           |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Auto</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>             |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>         |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>         |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                       |
| RadiusBottomLeft     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                           |
| RadiusBottomRight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                           |
| RadiusTopLeft        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                           |
| RadiusTopRight       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                           |
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>500</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| X                    | <code>0</code>                                                                                                                                                                     |
| Y                    | <code>0</code>                                                                                                                                                                     |
| ZIndex               | <code>5</code>                                                                                                                                                                     |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Child Control  | Button2\_3          |
| Parent Control | HeaderContainer1\_1 |

## Container5

| Property                                                                  | Value                             |
| ------------------------------------------------------------------------- | --------------------------------- |
| ![verticalAutoLayoutContainer](resources/verticalAutoLayoutContainer.png) | Type: verticalAutoLayoutContainer |

### Design

| Property             | Value                                                                                                                                                                             |
| -------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>          |
| ChildTabPriority     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                       |
| DisplayMode          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>           |
| DropShadow           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DropShadow.Light</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>           |
| Height               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>200</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                        |
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutDirection.Vertical</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>   |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Auto</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>            |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                      |
| RadiusBottomLeft     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| RadiusBottomRight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| RadiusTopLeft        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| RadiusTopRight       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>500</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                        |
| X                    | <code>0</code>                                                                                                                                                                    |
| Y                    | <code>0</code>                                                                                                                                                                    |
| ZIndex               | <code>5</code>                                                                                                                                                                    |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Child Control  | galAuthoredPrompts  |
| Child Control  | galFavPrompts       |
| Parent Control | ResultsContainer\_1 |

## Container6\_1

| Property                                                                      | Value                               |
| ----------------------------------------------------------------------------- | ----------------------------------- |
| ![horizontalAutoLayoutContainer](resources/horizontalAutoLayoutContainer.png) | Type: horizontalAutoLayoutContainer |

### Design

| Property             | Value                                                                                                                                                                             |
| -------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>          |
| ChildTabPriority     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                       |
| DisplayMode          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>           |
| DropShadow           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DropShadow.Light</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>           |
| Height               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>50</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutDirection.Horizontal</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Auto</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>            |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                      |
| PaddingBottom        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| PaddingLeft          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| PaddingTop           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| RadiusBottomLeft     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| RadiusBottomRight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| RadiusTopLeft        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| RadiusTopRight       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>500</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                        |
| X                    | <code>0</code>                                                                                                                                                                    |
| Y                    | <code>0</code>                                                                                                                                                                    |
| ZIndex               | <code>1</code>                                                                                                                                                                    |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Child Control  | ButtonCanvas1\_3    |
| Parent Control | ResultsContainer\_1 |

## CopyIconButton2

| Property                    | Value      |
| --------------------------- | ---------- |
| ![icon](resources/icon.png) | Type: icon |

### Behavior

| Property | Value                                                                                                                                                                                                                                                                    |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Copy(galAuthoredPrompts.Selected.Prompt);Notify(&quot;Prompt Copied to Clipboard!&quot;,NotificationType.Success)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property        | Value                                                                                                                                                                          |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Copy Prompt&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Tooltip         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Copy Prompt&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                                        |
| ---------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                     |
| BorderThickness        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                     |
| DisplayMode            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                      |
| FocusedBorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                     |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>50</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                    |
| Icon                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Icon.Copy</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                             |
| PaddingBottom          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                    |
| PaddingLeft            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                    |
| PaddingRight           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                    |
| PaddingTop             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                    |
| TabIndex               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                     |
| Visible                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>And(!editMode, !newMode, !deleteMode)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>50</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                    |
| X                      | <code>0</code>                                                                                                                                                                               |
| Y                      | <code>0</code>                                                                                                                                                                               |
| ZIndex                 | <code>7</code>                                                                                                                                                                               |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 120, 212, 1)</td></tr><tr><td style="background-color:#0078D4"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>   |
| DisabledBorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(245, 245, 245, 1)</td></tr><tr><td style="background-color:#F5F5F5"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| DisabledColor       | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(225, 223, 221, 1)</td></tr><tr><td style="background-color:#E1DFDD"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| DisabledFill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Fill                | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| HoverColor          | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(16, 110, 190, 1)</td></tr><tr><td style="background-color:#106EBE"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>  |
| HoverFill           | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| PressedBorderColor  | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| PressedColor        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(16, 110, 190, 1)</td></tr><tr><td style="background-color:#106EBE"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>  |
| PressedFill         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |

### Child & Parent Controls

| Property       | Value                             |
| -------------- | --------------------------------- |
| Parent Control | SelectedRecordHeaderContainer1\_1 |

## Created On1\_1

| Property                                    | Value              |
| ------------------------------------------- | ------------------ |
| ![pcfDataField](resources/pcfDataField.png) | Type: pcfDataField |

### Data

| Property         | Value                                                                                                                                                                            |
| ---------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FieldDisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Created On&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>    |
| FieldName        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;createdon&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| FieldType        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;d&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>             |
| FieldVariantName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;textualColumn&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Order            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>2</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |

### Design

| Property | Value                                                                                                                                                      |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Height   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>100</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>100</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| X        | <code>0</code>                                                                                                                                             |
| Y        | <code>0</code>                                                                                                                                             |
| ZIndex   | <code>10</code>                                                                                                                                            |

### Child & Parent Controls

| Property       | Value              |
| -------------- | ------------------ |
| Parent Control | ComboboxCanvas1\_1 |

## Created On2\_1

| Property                                    | Value              |
| ------------------------------------------- | ------------------ |
| ![pcfDataField](resources/pcfDataField.png) | Type: pcfDataField |

### Data

| Property         | Value                                                                                                                                                                            |
| ---------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FieldDisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Created On&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>    |
| FieldName        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;createdon&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| FieldType        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;d&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>             |
| FieldVariantName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;textualColumn&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Order            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>2</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |

### Design

| Property | Value                                                                                                                                                      |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Height   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>100</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>100</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| X        | <code>0</code>                                                                                                                                             |
| Y        | <code>0</code>                                                                                                                                             |
| ZIndex   | <code>12</code>                                                                                                                                            |

### Child & Parent Controls

| Property       | Value              |
| -------------- | ------------------ |
| Parent Control | ComboboxCanvas2\_1 |

## DataCard1\_1

| Property                                      | Value               |
| --------------------------------------------- | ------------------- |
| ![typedDataCard](resources/typedDataCard.png) | Type: typedDataCard |

### Design

| Property    | Value                                                                                                                                                                    |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderStyle | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>64</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>      |
| X           | <code>1</code>                                                                                                                                                           |
| Y           | <code>2</code>                                                                                                                                                           |
| ZIndex      | <code>1</code>                                                                                                                                                           |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                   |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Child Control  | TextCanvas5\_1 |
| Parent Control | Form1\_1       |

## DataCardKey1\_1

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![label](resources/label.png) | Type: label |

### Data

| Property | Value                                                                                                                                                                           |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Live     | <code>Live.Off</code>                                                                                                                                                           |
| Role     | <code>TextRole.Default</code>                                                                                                                                                   |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayName</code><td style="background-color:#ffcccc; width:50%;">"Text"</td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                       |
| ---------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <code>Align.Left</code>                                                                                                                                                     |
| AutoHeight             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                                              |
| BorderThickness        | <code>0</code>                                                                                                                                                              |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                               |
| FocusedBorderThickness | <code>0</code>                                                                                                                                                              |
| Font                   | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                                       |
| FontWeight             | <code>FontWeight.Normal</code>                                                                                                                                              |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>34</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                 |
| Italic                 | <code>false</code>                                                                                                                                                          |
| LineHeight             | <code>1.2</code>                                                                                                                                                            |
| Overflow               | <code>Overflow.Hidden</code>                                                                                                                                                |
| PaddingBottom          | <code>5</code>                                                                                                                                                              |
| PaddingLeft            | <code>5</code>                                                                                                                                                              |
| PaddingRight           | <code>5</code>                                                                                                                                                              |
| PaddingTop             | <code>5</code>                                                                                                                                                              |
| Size                   | <code>13</code>                                                                                                                                                             |
| Strikethrough          | <code>false</code>                                                                                                                                                          |
| Underline              | <code>false</code>                                                                                                                                                          |
| VerticalAlign          | <code>VerticalAlign.Middle</code>                                                                                                                                           |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 60</code><td style="background-color:#ffcccc; width:50%;">150</td></tr></table> |
| Wrap                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X                      | <code>30</code>                                                                                                                                                             |
| Y                      | <code>10</code>                                                                                                                                                             |
| ZIndex                 | <code>1</code>                                                                                                                                                              |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table> |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table> |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(56, 56, 56, 1)</td></tr><tr><td style="background-color:#383838"></td></tr></table>                                                                                                                                                                                                                                                                                         |
| DisabledColor       | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table>                                                                                                                                                                                                                                                                                      |
| DisabledFill        | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverColor          | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| HoverFill           | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |
| PressedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| PressedColor        | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| PressedFill         | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value              |
| -------------- | ------------------ |
| Parent Control | Name\_DataCard1\_1 |

## DataCardKey2\_1

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![label](resources/label.png) | Type: label |

### Data

| Property | Value                                                                                                                                                                           |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Live     | <code>Live.Off</code>                                                                                                                                                           |
| Role     | <code>TextRole.Default</code>                                                                                                                                                   |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayName</code><td style="background-color:#ffcccc; width:50%;">"Text"</td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                       |
| ---------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <code>Align.Left</code>                                                                                                                                                     |
| AutoHeight             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                                              |
| BorderThickness        | <code>0</code>                                                                                                                                                              |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                               |
| FocusedBorderThickness | <code>0</code>                                                                                                                                                              |
| Font                   | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                                       |
| FontWeight             | <code>FontWeight.Normal</code>                                                                                                                                              |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>34</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                 |
| Italic                 | <code>false</code>                                                                                                                                                          |
| LineHeight             | <code>1.2</code>                                                                                                                                                            |
| Overflow               | <code>Overflow.Hidden</code>                                                                                                                                                |
| PaddingBottom          | <code>5</code>                                                                                                                                                              |
| PaddingLeft            | <code>5</code>                                                                                                                                                              |
| PaddingRight           | <code>5</code>                                                                                                                                                              |
| PaddingTop             | <code>5</code>                                                                                                                                                              |
| Size                   | <code>13</code>                                                                                                                                                             |
| Strikethrough          | <code>false</code>                                                                                                                                                          |
| Underline              | <code>false</code>                                                                                                                                                          |
| VerticalAlign          | <code>VerticalAlign.Middle</code>                                                                                                                                           |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 60</code><td style="background-color:#ffcccc; width:50%;">150</td></tr></table> |
| Wrap                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X                      | <code>30</code>                                                                                                                                                             |
| Y                      | <code>10</code>                                                                                                                                                             |
| ZIndex                 | <code>1</code>                                                                                                                                                              |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table> |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table> |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(56, 56, 56, 1)</td></tr><tr><td style="background-color:#383838"></td></tr></table>                                                                                                                                                                                                                                                                                         |
| DisabledColor       | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table>                                                                                                                                                                                                                                                                                      |
| DisabledFill        | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverColor          | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| HoverFill           | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |
| PressedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| PressedColor        | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| PressedFill         | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value                  |
| -------------- | ---------------------- |
| Parent Control | Category\_DataCard1\_1 |

## DataCardKey3\_1

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![label](resources/label.png) | Type: label |

### Data

| Property | Value                                                                                                                                                                           |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Live     | <code>Live.Off</code>                                                                                                                                                           |
| Role     | <code>TextRole.Default</code>                                                                                                                                                   |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayName</code><td style="background-color:#ffcccc; width:50%;">"Text"</td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                       |
| ---------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <code>Align.Left</code>                                                                                                                                                     |
| AutoHeight             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                                              |
| BorderThickness        | <code>0</code>                                                                                                                                                              |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                               |
| FocusedBorderThickness | <code>0</code>                                                                                                                                                              |
| Font                   | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                                       |
| FontWeight             | <code>FontWeight.Normal</code>                                                                                                                                              |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>34</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                 |
| Italic                 | <code>false</code>                                                                                                                                                          |
| LineHeight             | <code>1.2</code>                                                                                                                                                            |
| Overflow               | <code>Overflow.Hidden</code>                                                                                                                                                |
| PaddingBottom          | <code>5</code>                                                                                                                                                              |
| PaddingLeft            | <code>5</code>                                                                                                                                                              |
| PaddingRight           | <code>5</code>                                                                                                                                                              |
| PaddingTop             | <code>5</code>                                                                                                                                                              |
| Size                   | <code>13</code>                                                                                                                                                             |
| Strikethrough          | <code>false</code>                                                                                                                                                          |
| Underline              | <code>false</code>                                                                                                                                                          |
| VerticalAlign          | <code>VerticalAlign.Middle</code>                                                                                                                                           |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 60</code><td style="background-color:#ffcccc; width:50%;">150</td></tr></table> |
| Wrap                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X                      | <code>30</code>                                                                                                                                                             |
| Y                      | <code>10</code>                                                                                                                                                             |
| ZIndex                 | <code>1</code>                                                                                                                                                              |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table> |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table> |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(56, 56, 56, 1)</td></tr><tr><td style="background-color:#383838"></td></tr></table>                                                                                                                                                                                                                                                                                         |
| DisabledColor       | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table>                                                                                                                                                                                                                                                                                      |
| DisabledFill        | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverColor          | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| HoverFill           | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |
| PressedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| PressedColor        | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| PressedFill         | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value                 |
| -------------- | --------------------- |
| Parent Control | Product\_DataCard1\_1 |

## DataCardKey4\_1

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![label](resources/label.png) | Type: label |

### Data

| Property | Value                                                                                                                                                                           |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Live     | <code>Live.Off</code>                                                                                                                                                           |
| Role     | <code>TextRole.Default</code>                                                                                                                                                   |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayName</code><td style="background-color:#ffcccc; width:50%;">"Text"</td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                       |
| ---------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <code>Align.Left</code>                                                                                                                                                     |
| AutoHeight             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                                              |
| BorderThickness        | <code>0</code>                                                                                                                                                              |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                               |
| FocusedBorderThickness | <code>0</code>                                                                                                                                                              |
| Font                   | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                                       |
| FontWeight             | <code>FontWeight.Normal</code>                                                                                                                                              |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>34</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                 |
| Italic                 | <code>false</code>                                                                                                                                                          |
| LineHeight             | <code>1.2</code>                                                                                                                                                            |
| Overflow               | <code>Overflow.Hidden</code>                                                                                                                                                |
| PaddingBottom          | <code>5</code>                                                                                                                                                              |
| PaddingLeft            | <code>5</code>                                                                                                                                                              |
| PaddingRight           | <code>5</code>                                                                                                                                                              |
| PaddingTop             | <code>5</code>                                                                                                                                                              |
| Size                   | <code>13</code>                                                                                                                                                             |
| Strikethrough          | <code>false</code>                                                                                                                                                          |
| Underline              | <code>false</code>                                                                                                                                                          |
| VerticalAlign          | <code>VerticalAlign.Middle</code>                                                                                                                                           |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 60</code><td style="background-color:#ffcccc; width:50%;">150</td></tr></table> |
| Wrap                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X                      | <code>30</code>                                                                                                                                                             |
| Y                      | <code>10</code>                                                                                                                                                             |
| ZIndex                 | <code>1</code>                                                                                                                                                              |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table> |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table> |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(56, 56, 56, 1)</td></tr><tr><td style="background-color:#383838"></td></tr></table>                                                                                                                                                                                                                                                                                         |
| DisabledColor       | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table>                                                                                                                                                                                                                                                                                      |
| DisabledFill        | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverColor          | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| HoverFill           | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |
| PressedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| PressedColor        | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| PressedFill         | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Parent Control | Notes\_DataCard1\_1 |

## DataCardKey6\_1

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![label](resources/label.png) | Type: label |

### Data

| Property | Value                                                                                                                                                                           |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Live     | <code>Live.Off</code>                                                                                                                                                           |
| Role     | <code>TextRole.Default</code>                                                                                                                                                   |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayName</code><td style="background-color:#ffcccc; width:50%;">"Text"</td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                       |
| ---------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <code>Align.Left</code>                                                                                                                                                     |
| AutoHeight             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                                              |
| BorderThickness        | <code>0</code>                                                                                                                                                              |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                               |
| FocusedBorderThickness | <code>0</code>                                                                                                                                                              |
| Font                   | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                                       |
| FontWeight             | <code>FontWeight.Normal</code>                                                                                                                                              |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>34</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                 |
| Italic                 | <code>false</code>                                                                                                                                                          |
| LineHeight             | <code>1.2</code>                                                                                                                                                            |
| Overflow               | <code>Overflow.Hidden</code>                                                                                                                                                |
| PaddingBottom          | <code>5</code>                                                                                                                                                              |
| PaddingLeft            | <code>5</code>                                                                                                                                                              |
| PaddingRight           | <code>5</code>                                                                                                                                                              |
| PaddingTop             | <code>5</code>                                                                                                                                                              |
| Size                   | <code>13</code>                                                                                                                                                             |
| Strikethrough          | <code>false</code>                                                                                                                                                          |
| Underline              | <code>false</code>                                                                                                                                                          |
| VerticalAlign          | <code>VerticalAlign.Middle</code>                                                                                                                                           |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 60</code><td style="background-color:#ffcccc; width:50%;">150</td></tr></table> |
| Wrap                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X                      | <code>30</code>                                                                                                                                                             |
| Y                      | <code>10</code>                                                                                                                                                             |
| ZIndex                 | <code>1</code>                                                                                                                                                              |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table> |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table> |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(56, 56, 56, 1)</td></tr><tr><td style="background-color:#383838"></td></tr></table>                                                                                                                                                                                                                                                                                         |
| DisabledColor       | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table>                                                                                                                                                                                                                                                                                      |
| DisabledFill        | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverColor          | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| HoverFill           | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |
| PressedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| PressedColor        | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| PressedFill         | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value                |
| -------------- | -------------------- |
| Parent Control | Prompt\_DataCard1\_1 |

## DataCardValue1\_1

| Property                    | Value      |
| --------------------------- | ---------- |
| ![text](resources/text.png) | Type: text |

### Data

| Property        | Value                                                                                                                                                                             |
| --------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Prompt Title&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>   |
| Default         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Default</code><td style="background-color:#ffcccc; width:50%;">"Text input"</td></tr></table> |
| DelayOutput     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;">false</td></tr></table>                  |
| MaxLength       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.MaxLength</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>           |
| Tooltip         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayName</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>         |

### Design

| Property               | Value                                                                                                                                                                                     |
| ---------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <code>Align.Left</code>                                                                                                                                                                   |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                                                            |
| BorderThickness        | <code>2</code>                                                                                                                                                                            |
| DisplayMode            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;">DisplayMode.Edit</td></tr></table> |
| FocusedBorderThickness | <code>4</code>                                                                                                                                                                            |
| Font                   | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                                                     |
| FontWeight             | <code>FontWeight.Normal</code>                                                                                                                                                            |
| Format                 | <code>TextFormat.Text</code>                                                                                                                                                              |
| Height                 | <code>40</code>                                                                                                                                                                           |
| Italic                 | <code>false</code>                                                                                                                                                                        |
| Mode                   | <code>TextMode.SingleLine</code>                                                                                                                                                          |
| PaddingBottom          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>5</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                  |
| PaddingLeft            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>5</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                  |
| PaddingRight           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>5</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                  |
| PaddingTop             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>5</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                  |
| RadiusBottomLeft       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                 |
| RadiusBottomRight      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                 |
| RadiusTopLeft          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                 |
| RadiusTopRight         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                 |
| Size                   | <code>13</code>                                                                                                                                                                           |
| Strikethrough          | <code>false</code>                                                                                                                                                                        |
| Underline              | <code>false</code>                                                                                                                                                                        |
| VirtualKeyboardMode    | <code>VirtualKeyboardMode.Auto</code>                                                                                                                                                     |
| Visible                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                              |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 60</code><td style="background-color:#ffcccc; width:50%;">320</td></tr></table>               |
| X                      | <code>30</code>                                                                                                                                                                           |
| Y                      | <code>DataCardKey1_1.Y + DataCardKey1_1.Height + 5</code>                                                                                                                                 |
| ZIndex                 | <code>2</code>                                                                                                                                                                            |

### Color Properties

| Property            | Value                                                                                                                 |
| ------------------- | --------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <code>If(IsBlank(Parent.Error), Parent.BorderColor, Color.Red)</code>                                                 |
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

| Property       | Value              |
| -------------- | ------------------ |
| Parent Control | Name\_DataCard1\_1 |

## DataCardValue2\_1

| Property                            | Value          |
| ----------------------------------- | -------------- |
| ![combobox](resources/combobox.png) | Type: combobox |

### Data

| Property             | Value                                                                                                                                                                                                                                                                                                                           |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Category&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                     |
| DefaultSelectedItems | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Default</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                           |
| DisplayFields        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>[&quot;cr84c_category&quot;]</code><td style="background-color:#ffcccc; width:50%;">["Value1"]</td></tr></table>                                                                                                                                   |
| Items                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Choices([@&#39;Prompt Libraries&#39;].cr84c_Category)</code><td style="background-color:#ffcccc; width:50%;">ComboBoxSample</td></tr></table>                                                                                                      |
| NavigateFields       | <code>[]</code>                                                                                                                                                                                                                                                                                                                 |
| SearchFields         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>[&quot;cr84c_category&quot;]</code><td style="background-color:#ffcccc; width:50%;">["Value1"]</td></tr></table>                                                                                                                                   |
| SearchItems          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Search(Choices([@&#39;Prompt Libraries&#39;].cr84c_Category),DataCardValue2_1.SearchText,&quot;cr84c_category&quot;)</code><td style="background-color:#ffcccc; width:50%;">Search(ComboBoxSample,ComboBox1.SearchText,"Value1")</td></tr></table> |
| SelectMultiple       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                    |
| Tooltip              | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayName</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                       |

### Design

| Property                  | Value                                                                                                                                                                                                |
| ------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle               | <code>BorderStyle.Solid</code>                                                                                                                                                                       |
| BorderThickness           | <code>2</code>                                                                                                                                                                                       |
| ChevronBackground         | <table border="0"><tr><td>RGBA(56, 96, 178, 1)</td></tr><tr><td style="background-color:#3860B2"></td></tr></table>                                                                                  |
| ChevronDisabledBackground | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table>                                                                                |
| ChevronDisabledFill       | <table border="0"><tr><td>RGBA(244, 244, 244, 1)</td></tr><tr><td style="background-color:#F4F4F4"></td></tr></table>                                                                                |
| ChevronFill               | <table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table>                                                                                |
| ChevronHoverBackground    | <code>ColorFade(RGBA(56, 96, 178, 1), -20%)</code>                                                                                                                                                   |
| ChevronHoverFill          | <table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table>                                                                                |
| DisplayMode               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;">DisplayMode.Edit</td></tr></table>            |
| FocusedBorderThickness    | <code>4</code>                                                                                                                                                                                       |
| Font                      | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                                                                |
| FontWeight                | <code>FontWeight.Normal</code>                                                                                                                                                                       |
| Height                    | <code>40</code>                                                                                                                                                                                      |
| MoreItemsButtonColor      | <code>Self.ChevronBackground</code>                                                                                                                                                                  |
| PaddingBottom             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>5</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                             |
| PaddingLeft               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(Self.DisplayMode = DisplayMode.Edit, 5, 0)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| PaddingRight              | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>5</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                             |
| PaddingTop                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>5</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                             |
| SelectionTagColor         | <code>Self.HoverColor</code>                                                                                                                                                                         |
| SelectionTagFill          | <code>Self.HoverFill</code>                                                                                                                                                                          |
| Size                      | <code>13</code>                                                                                                                                                                                      |
| Template                  | <code>ListItemTemplate.Single</code>                                                                                                                                                                 |
| Visible                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                         |
| Width                     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 60</code><td style="background-color:#ffcccc; width:50%;">328</td></tr></table>                          |
| X                         | <code>30</code>                                                                                                                                                                                      |
| Y                         | <code>DataCardKey2_1.Y + DataCardKey2_1.Height + 5</code>                                                                                                                                            |
| ZIndex                    | <code>2</code>                                                                                                                                                                                       |

### Color Properties

| Property            | Value                                                                                                                 |
| ------------------- | --------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <code>If(IsBlank(Parent.Error), Parent.BorderColor, Color.Red)</code>                                                 |
| Color               | <table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table>       |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table> |
| DisabledColor       | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table> |
| DisabledFill        | <table border="0"><tr><td>RGBA(244, 244, 244, 1)</td></tr><tr><td style="background-color:#F4F4F4"></td></tr></table> |
| Fill                | <table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table> |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                         |
| HoverBorderColor    | <code>ColorFade(Self.BorderColor, 15%)</code>                                                                         |
| HoverColor          | <table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table>       |
| HoverFill           | <table border="0"><tr><td>RGBA(186, 202, 226, 1)</td></tr><tr><td style="background-color:#BACAE2"></td></tr></table> |
| PressedBorderColor  | <code>Self.HoverBorderColor</code>                                                                                    |
| PressedColor        | <table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table> |
| PressedFill         | <table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table>    |
| SelectionColor      | <table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table> |
| SelectionFill       | <table border="0"><tr><td>RGBA(56, 96, 178, 1)</td></tr><tr><td style="background-color:#3860B2"></td></tr></table>   |

### Child & Parent Controls

| Property       | Value                  |
| -------------- | ---------------------- |
| Parent Control | Category\_DataCard1\_1 |

## DataCardValue3\_1

| Property                            | Value          |
| ----------------------------------- | -------------- |
| ![combobox](resources/combobox.png) | Type: combobox |

### Data

| Property             | Value                                                                                                                                                                                                                                                                                                                         |
| -------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Product&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                    |
| DefaultSelectedItems | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Default</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                         |
| DisplayFields        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>[&quot;cr84c_product&quot;]</code><td style="background-color:#ffcccc; width:50%;">["Value1"]</td></tr></table>                                                                                                                                  |
| Items                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Choices([@&#39;Prompt Libraries&#39;].cr84c_Product)</code><td style="background-color:#ffcccc; width:50%;">ComboBoxSample</td></tr></table>                                                                                                     |
| NavigateFields       | <code>[]</code>                                                                                                                                                                                                                                                                                                               |
| SearchFields         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>[&quot;cr84c_product&quot;]</code><td style="background-color:#ffcccc; width:50%;">["Value1"]</td></tr></table>                                                                                                                                  |
| SearchItems          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Search(Choices([@&#39;Prompt Libraries&#39;].cr84c_Product),DataCardValue3_1.SearchText,&quot;cr84c_product&quot;)</code><td style="background-color:#ffcccc; width:50%;">Search(ComboBoxSample,ComboBox1.SearchText,"Value1")</td></tr></table> |
| SelectMultiple       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                  |
| Tooltip              | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayName</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                     |

### Design

| Property                  | Value                                                                                                                                                                                                |
| ------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle               | <code>BorderStyle.Solid</code>                                                                                                                                                                       |
| BorderThickness           | <code>2</code>                                                                                                                                                                                       |
| ChevronBackground         | <table border="0"><tr><td>RGBA(56, 96, 178, 1)</td></tr><tr><td style="background-color:#3860B2"></td></tr></table>                                                                                  |
| ChevronDisabledBackground | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table>                                                                                |
| ChevronDisabledFill       | <table border="0"><tr><td>RGBA(244, 244, 244, 1)</td></tr><tr><td style="background-color:#F4F4F4"></td></tr></table>                                                                                |
| ChevronFill               | <table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table>                                                                                |
| ChevronHoverBackground    | <code>ColorFade(RGBA(56, 96, 178, 1), -20%)</code>                                                                                                                                                   |
| ChevronHoverFill          | <table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table>                                                                                |
| DisplayMode               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;">DisplayMode.Edit</td></tr></table>            |
| FocusedBorderThickness    | <code>4</code>                                                                                                                                                                                       |
| Font                      | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                                                                |
| FontWeight                | <code>FontWeight.Normal</code>                                                                                                                                                                       |
| Height                    | <code>40</code>                                                                                                                                                                                      |
| MoreItemsButtonColor      | <code>Self.ChevronBackground</code>                                                                                                                                                                  |
| PaddingBottom             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>5</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                             |
| PaddingLeft               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(Self.DisplayMode = DisplayMode.Edit, 5, 0)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| PaddingRight              | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>5</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                             |
| PaddingTop                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>5</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                             |
| SelectionTagColor         | <code>Self.HoverColor</code>                                                                                                                                                                         |
| SelectionTagFill          | <code>Self.HoverFill</code>                                                                                                                                                                          |
| Size                      | <code>13</code>                                                                                                                                                                                      |
| Template                  | <code>ListItemTemplate.Single</code>                                                                                                                                                                 |
| Visible                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                         |
| Width                     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 60</code><td style="background-color:#ffcccc; width:50%;">328</td></tr></table>                          |
| X                         | <code>30</code>                                                                                                                                                                                      |
| Y                         | <code>DataCardKey3_1.Y + DataCardKey3_1.Height + 5</code>                                                                                                                                            |
| ZIndex                    | <code>2</code>                                                                                                                                                                                       |

### Color Properties

| Property            | Value                                                                                                                 |
| ------------------- | --------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <code>If(IsBlank(Parent.Error), Parent.BorderColor, Color.Red)</code>                                                 |
| Color               | <table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table>       |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table> |
| DisabledColor       | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table> |
| DisabledFill        | <table border="0"><tr><td>RGBA(244, 244, 244, 1)</td></tr><tr><td style="background-color:#F4F4F4"></td></tr></table> |
| Fill                | <table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table> |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                         |
| HoverBorderColor    | <code>ColorFade(Self.BorderColor, 15%)</code>                                                                         |
| HoverColor          | <table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table>       |
| HoverFill           | <table border="0"><tr><td>RGBA(186, 202, 226, 1)</td></tr><tr><td style="background-color:#BACAE2"></td></tr></table> |
| PressedBorderColor  | <code>Self.HoverBorderColor</code>                                                                                    |
| PressedColor        | <table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table> |
| PressedFill         | <table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table>    |
| SelectionColor      | <table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table> |
| SelectionFill       | <table border="0"><tr><td>RGBA(56, 96, 178, 1)</td></tr><tr><td style="background-color:#3860B2"></td></tr></table>   |

### Child & Parent Controls

| Property       | Value                 |
| -------------- | --------------------- |
| Parent Control | Product\_DataCard1\_1 |

## DataCardValue4\_1

| Property                    | Value      |
| --------------------------- | ---------- |
| ![text](resources/text.png) | Type: text |

### Data

| Property        | Value                                                                                                                                                                             |
| --------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Notes&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>          |
| Default         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Default</code><td style="background-color:#ffcccc; width:50%;">"Text input"</td></tr></table> |
| DelayOutput     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;">false</td></tr></table>                  |
| MaxLength       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.MaxLength</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>           |
| Tooltip         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayName</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>         |

### Design

| Property               | Value                                                                                                                                                                                     |
| ---------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <code>Align.Left</code>                                                                                                                                                                   |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                                                            |
| BorderThickness        | <code>2</code>                                                                                                                                                                            |
| DisplayMode            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;">DisplayMode.Edit</td></tr></table> |
| FocusedBorderThickness | <code>4</code>                                                                                                                                                                            |
| Font                   | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                                                     |
| FontWeight             | <code>FontWeight.Normal</code>                                                                                                                                                            |
| Format                 | <code>TextFormat.Text</code>                                                                                                                                                              |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>76</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                               |
| Italic                 | <code>false</code>                                                                                                                                                                        |
| Mode                   | <code>TextMode.SingleLine</code>                                                                                                                                                          |
| PaddingBottom          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>5</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                  |
| PaddingLeft            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>5</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                  |
| PaddingRight           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>5</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                  |
| PaddingTop             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>5</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                  |
| RadiusBottomLeft       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                 |
| RadiusBottomRight      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                 |
| RadiusTopLeft          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                 |
| RadiusTopRight         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                 |
| Size                   | <code>13</code>                                                                                                                                                                           |
| Strikethrough          | <code>false</code>                                                                                                                                                                        |
| Underline              | <code>false</code>                                                                                                                                                                        |
| VirtualKeyboardMode    | <code>VirtualKeyboardMode.Auto</code>                                                                                                                                                     |
| Visible                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                              |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 60</code><td style="background-color:#ffcccc; width:50%;">320</td></tr></table>               |
| X                      | <code>30</code>                                                                                                                                                                           |
| Y                      | <code>DataCardKey4_1.Y + DataCardKey4_1.Height + 5</code>                                                                                                                                 |
| ZIndex                 | <code>2</code>                                                                                                                                                                            |

### Color Properties

| Property            | Value                                                                                                                 |
| ------------------- | --------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <code>If(IsBlank(Parent.Error), Parent.BorderColor, Color.Red)</code>                                                 |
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

| Property       | Value               |
| -------------- | ------------------- |
| Parent Control | Notes\_DataCard1\_1 |

## DataCardValue6\_1

| Property                    | Value      |
| --------------------------- | ---------- |
| ![text](resources/text.png) | Type: text |

### Data

| Property        | Value                                                                                                                                                                             |
| --------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Prompt&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>         |
| Default         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Default</code><td style="background-color:#ffcccc; width:50%;">"Text input"</td></tr></table> |
| DelayOutput     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;">false</td></tr></table>                  |
| Tooltip         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayName</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>         |

### Design

| Property               | Value                                                                                                                                                                                        |
| ---------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <code>Align.Left</code>                                                                                                                                                                      |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                                                               |
| BorderThickness        | <code>2</code>                                                                                                                                                                               |
| DisplayMode            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;">DisplayMode.Edit</td></tr></table>    |
| FocusedBorderThickness | <code>4</code>                                                                                                                                                                               |
| Font                   | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                                                        |
| FontWeight             | <code>FontWeight.Normal</code>                                                                                                                                                               |
| Format                 | <code>TextFormat.Text</code>                                                                                                                                                                 |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>174</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                                 |
| Italic                 | <code>false</code>                                                                                                                                                                           |
| Mode                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>TextMode.MultiLine</code><td style="background-color:#ffcccc; width:50%;">TextMode.SingleLine</td></tr></table> |
| PaddingBottom          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>5</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                     |
| PaddingLeft            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>5</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                     |
| PaddingRight           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>5</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                     |
| PaddingTop             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>5</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                     |
| RadiusBottomLeft       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                    |
| RadiusBottomRight      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                    |
| RadiusTopLeft          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                    |
| RadiusTopRight         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                    |
| Size                   | <code>13</code>                                                                                                                                                                              |
| Strikethrough          | <code>false</code>                                                                                                                                                                           |
| Underline              | <code>false</code>                                                                                                                                                                           |
| VirtualKeyboardMode    | <code>VirtualKeyboardMode.Auto</code>                                                                                                                                                        |
| Visible                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                 |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 60</code><td style="background-color:#ffcccc; width:50%;">320</td></tr></table>                  |
| X                      | <code>30</code>                                                                                                                                                                              |
| Y                      | <code>DataCardKey6_1.Y + DataCardKey6_1.Height + 5</code>                                                                                                                                    |
| ZIndex                 | <code>2</code>                                                                                                                                                                               |

### Color Properties

| Property            | Value                                                                                                                 |
| ------------------- | --------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <code>If(IsBlank(Parent.Error), Parent.BorderColor, Color.Red)</code>                                                 |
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

| Property       | Value                |
| -------------- | -------------------- |
| Parent Control | Prompt\_DataCard1\_1 |

## DeleteIconButton1\_1

| Property                    | Value      |
| --------------------------- | ---------- |
| ![icon](resources/icon.png) | Type: icon |

### Behavior

| Property | Value                                                                                                                                                                                                                                                           |
| -------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>UpdateContext({ deleteMode: true, deleteCancelled: false, selectedRecord: galAuthoredPrompts.Selected })</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property        | Value                                                                                                                                                                            |
| --------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Delete Prompt&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Tooltip         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Delete Prompt&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                                                                                          |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                       |
| BorderThickness        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                       |
| DisplayMode            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                        |
| FocusedBorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                       |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>50</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                      |
| Icon                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Icon.Trash</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                              |
| PaddingBottom          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                      |
| PaddingLeft            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                      |
| PaddingRight           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                      |
| PaddingTop             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                      |
| TabIndex               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                       |
| Visible                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataSourceInfo(&#39;Prompt Libraries&#39;,DataSourceInfo.DeletePermission) And editMode</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>50</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                      |
| X                      | <code>0</code>                                                                                                                                                                                                                                 |
| Y                      | <code>0</code>                                                                                                                                                                                                                                 |
| ZIndex                 | <code>9</code>                                                                                                                                                                                                                                 |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 120, 212, 1)</td></tr><tr><td style="background-color:#0078D4"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>   |
| DisabledBorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(245, 245, 245, 1)</td></tr><tr><td style="background-color:#F5F5F5"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| DisabledColor       | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(225, 223, 221, 1)</td></tr><tr><td style="background-color:#E1DFDD"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| DisabledFill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Fill                | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| HoverColor          | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(16, 110, 190, 1)</td></tr><tr><td style="background-color:#106EBE"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>  |
| HoverFill           | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| PressedBorderColor  | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| PressedColor        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(16, 110, 190, 1)</td></tr><tr><td style="background-color:#106EBE"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>  |
| PressedFill         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |

### Child & Parent Controls

| Property       | Value                             |
| -------------- | --------------------------------- |
| Parent Control | SelectedRecordHeaderContainer1\_1 |

## EditIconButton1\_4

| Property                    | Value      |
| --------------------------- | ---------- |
| ![icon](resources/icon.png) | Type: icon |

### Behavior

| Property | Value                                                                                                                                                                                                                                |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>UpdateContext({selectedRecord: galAuthoredPrompts.Selected, editMode: true })</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property        | Value                                                                                                                                                                          |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Edit Prompt&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Tooltip         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Edit Prompt&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                                                                                                                      |
| ---------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                   |
| BorderThickness        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                   |
| DisplayMode            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                    |
| FocusedBorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                   |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>50</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                  |
| Icon                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Icon.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                           |
| PaddingBottom          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                  |
| PaddingLeft            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                  |
| PaddingRight           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                  |
| PaddingTop             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                  |
| TabIndex               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                   |
| Visible                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataSourceInfo(&#39;Prompt Libraries&#39;,DataSourceInfo.EditPermission) And !editMode And !newMode And !deleteMode</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>50</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                  |
| X                      | <code>0</code>                                                                                                                                                                                                                                                             |
| Y                      | <code>0</code>                                                                                                                                                                                                                                                             |
| ZIndex                 | <code>8</code>                                                                                                                                                                                                                                                             |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 120, 212, 1)</td></tr><tr><td style="background-color:#0078D4"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>   |
| DisabledBorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(245, 245, 245, 1)</td></tr><tr><td style="background-color:#F5F5F5"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| DisabledColor       | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(225, 223, 221, 1)</td></tr><tr><td style="background-color:#E1DFDD"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| DisabledFill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Fill                | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| HoverColor          | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(16, 110, 190, 1)</td></tr><tr><td style="background-color:#106EBE"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>  |
| HoverFill           | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| PressedBorderColor  | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| PressedColor        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(16, 110, 190, 1)</td></tr><tr><td style="background-color:#106EBE"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>  |
| PressedFill         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |

### Child & Parent Controls

| Property       | Value                             |
| -------------- | --------------------------------- |
| Parent Control | SelectedRecordHeaderContainer1\_1 |

## ErrorMessage1\_1

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![label](resources/label.png) | Type: label |

### Data

| Property | Value                                                                                                                                                                         |
| -------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Live     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Live.Assertive</code><td style="background-color:#ffcccc; width:50%;">Live.Off</td></tr></table> |
| Role     | <code>TextRole.Default</code>                                                                                                                                                 |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Error</code><td style="background-color:#ffcccc; width:50%;">"Text"</td></tr></table>     |

### Design

| Property               | Value                                                                                                                                                                                       |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <code>Align.Left</code>                                                                                                                                                                     |
| AutoHeight             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                 |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                                                              |
| BorderThickness        | <code>0</code>                                                                                                                                                                              |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                                               |
| FocusedBorderThickness | <code>0</code>                                                                                                                                                                              |
| Font                   | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                                                       |
| FontWeight             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>FontWeight.Semibold</code><td style="background-color:#ffcccc; width:50%;">FontWeight.Normal</td></tr></table> |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                                 |
| Italic                 | <code>false</code>                                                                                                                                                                          |
| LineHeight             | <code>1.2</code>                                                                                                                                                                            |
| Overflow               | <code>Overflow.Hidden</code>                                                                                                                                                                |
| PaddingBottom          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                   |
| PaddingLeft            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                   |
| PaddingRight           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                   |
| PaddingTop             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                   |
| Size                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>14</code><td style="background-color:#ffcccc; width:50%;">13</td></tr></table>                                 |
| Strikethrough          | <code>false</code>                                                                                                                                                                          |
| Underline              | <code>false</code>                                                                                                                                                                          |
| VerticalAlign          | <code>VerticalAlign.Middle</code>                                                                                                                                                           |
| Visible                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode=DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 60</code><td style="background-color:#ffcccc; width:50%;">150</td></tr></table>                 |
| X                      | <code>30</code>                                                                                                                                                                             |
| Y                      | <code>DataCardValue1_1.Y + DataCardValue1_1.Height</code>                                                                                                                                   |
| ZIndex                 | <code>3</code>                                                                                                                                                                              |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table> |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(168, 0, 0, 1)</td></tr><tr><td style="background-color:#A80000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table>  |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(56, 56, 56, 1)</td></tr><tr><td style="background-color:#383838"></td></tr></table>                                                                                                                                                                                                                                                                                         |
| DisabledColor       | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table>                                                                                                                                                                                                                                                                                      |
| DisabledFill        | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverColor          | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| HoverFill           | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |
| PressedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| PressedColor        | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| PressedFill         | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value              |
| -------------- | ------------------ |
| Parent Control | Name\_DataCard1\_1 |

## ErrorMessage2\_1

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![label](resources/label.png) | Type: label |

### Data

| Property | Value                                                                                                                                                                         |
| -------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Live     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Live.Assertive</code><td style="background-color:#ffcccc; width:50%;">Live.Off</td></tr></table> |
| Role     | <code>TextRole.Default</code>                                                                                                                                                 |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Error</code><td style="background-color:#ffcccc; width:50%;">"Text"</td></tr></table>     |

### Design

| Property               | Value                                                                                                                                                                                       |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <code>Align.Left</code>                                                                                                                                                                     |
| AutoHeight             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                 |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                                                              |
| BorderThickness        | <code>0</code>                                                                                                                                                                              |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                                               |
| FocusedBorderThickness | <code>0</code>                                                                                                                                                                              |
| Font                   | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                                                       |
| FontWeight             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>FontWeight.Semibold</code><td style="background-color:#ffcccc; width:50%;">FontWeight.Normal</td></tr></table> |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                                 |
| Italic                 | <code>false</code>                                                                                                                                                                          |
| LineHeight             | <code>1.2</code>                                                                                                                                                                            |
| Overflow               | <code>Overflow.Hidden</code>                                                                                                                                                                |
| PaddingBottom          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                   |
| PaddingLeft            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                   |
| PaddingRight           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                   |
| PaddingTop             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                   |
| Size                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>14</code><td style="background-color:#ffcccc; width:50%;">13</td></tr></table>                                 |
| Strikethrough          | <code>false</code>                                                                                                                                                                          |
| Underline              | <code>false</code>                                                                                                                                                                          |
| VerticalAlign          | <code>VerticalAlign.Middle</code>                                                                                                                                                           |
| Visible                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode=DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 60</code><td style="background-color:#ffcccc; width:50%;">150</td></tr></table>                 |
| X                      | <code>30</code>                                                                                                                                                                             |
| Y                      | <code>DataCardValue2_1.Y + DataCardValue2_1.Height</code>                                                                                                                                   |
| ZIndex                 | <code>3</code>                                                                                                                                                                              |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table> |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(168, 0, 0, 1)</td></tr><tr><td style="background-color:#A80000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table>  |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(56, 56, 56, 1)</td></tr><tr><td style="background-color:#383838"></td></tr></table>                                                                                                                                                                                                                                                                                         |
| DisabledColor       | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table>                                                                                                                                                                                                                                                                                      |
| DisabledFill        | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverColor          | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| HoverFill           | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |
| PressedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| PressedColor        | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| PressedFill         | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value                  |
| -------------- | ---------------------- |
| Parent Control | Category\_DataCard1\_1 |

## ErrorMessage3\_1

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![label](resources/label.png) | Type: label |

### Data

| Property | Value                                                                                                                                                                         |
| -------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Live     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Live.Assertive</code><td style="background-color:#ffcccc; width:50%;">Live.Off</td></tr></table> |
| Role     | <code>TextRole.Default</code>                                                                                                                                                 |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Error</code><td style="background-color:#ffcccc; width:50%;">"Text"</td></tr></table>     |

### Design

| Property               | Value                                                                                                                                                                                       |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <code>Align.Left</code>                                                                                                                                                                     |
| AutoHeight             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                 |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                                                              |
| BorderThickness        | <code>0</code>                                                                                                                                                                              |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                                               |
| FocusedBorderThickness | <code>0</code>                                                                                                                                                                              |
| Font                   | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                                                       |
| FontWeight             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>FontWeight.Semibold</code><td style="background-color:#ffcccc; width:50%;">FontWeight.Normal</td></tr></table> |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                                 |
| Italic                 | <code>false</code>                                                                                                                                                                          |
| LineHeight             | <code>1.2</code>                                                                                                                                                                            |
| Overflow               | <code>Overflow.Hidden</code>                                                                                                                                                                |
| PaddingBottom          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                   |
| PaddingLeft            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                   |
| PaddingRight           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                   |
| PaddingTop             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                   |
| Size                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>14</code><td style="background-color:#ffcccc; width:50%;">13</td></tr></table>                                 |
| Strikethrough          | <code>false</code>                                                                                                                                                                          |
| Underline              | <code>false</code>                                                                                                                                                                          |
| VerticalAlign          | <code>VerticalAlign.Middle</code>                                                                                                                                                           |
| Visible                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode=DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 60</code><td style="background-color:#ffcccc; width:50%;">150</td></tr></table>                 |
| X                      | <code>30</code>                                                                                                                                                                             |
| Y                      | <code>DataCardValue4_1.Y + DataCardValue4_1.Height</code>                                                                                                                                   |
| ZIndex                 | <code>3</code>                                                                                                                                                                              |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table> |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(168, 0, 0, 1)</td></tr><tr><td style="background-color:#A80000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table>  |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(56, 56, 56, 1)</td></tr><tr><td style="background-color:#383838"></td></tr></table>                                                                                                                                                                                                                                                                                         |
| DisabledColor       | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table>                                                                                                                                                                                                                                                                                      |
| DisabledFill        | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverColor          | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| HoverFill           | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |
| PressedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| PressedColor        | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| PressedFill         | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Parent Control | Notes\_DataCard1\_1 |

## ErrorMessage4\_1

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![label](resources/label.png) | Type: label |

### Data

| Property | Value                                                                                                                                                                         |
| -------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Live     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Live.Assertive</code><td style="background-color:#ffcccc; width:50%;">Live.Off</td></tr></table> |
| Role     | <code>TextRole.Default</code>                                                                                                                                                 |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Error</code><td style="background-color:#ffcccc; width:50%;">"Text"</td></tr></table>     |

### Design

| Property               | Value                                                                                                                                                                                       |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <code>Align.Left</code>                                                                                                                                                                     |
| AutoHeight             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                 |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                                                              |
| BorderThickness        | <code>0</code>                                                                                                                                                                              |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                                               |
| FocusedBorderThickness | <code>0</code>                                                                                                                                                                              |
| Font                   | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                                                       |
| FontWeight             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>FontWeight.Semibold</code><td style="background-color:#ffcccc; width:50%;">FontWeight.Normal</td></tr></table> |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                                 |
| Italic                 | <code>false</code>                                                                                                                                                                          |
| LineHeight             | <code>1.2</code>                                                                                                                                                                            |
| Overflow               | <code>Overflow.Hidden</code>                                                                                                                                                                |
| PaddingBottom          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                   |
| PaddingLeft            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                   |
| PaddingRight           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                   |
| PaddingTop             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                   |
| Size                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>14</code><td style="background-color:#ffcccc; width:50%;">13</td></tr></table>                                 |
| Strikethrough          | <code>false</code>                                                                                                                                                                          |
| Underline              | <code>false</code>                                                                                                                                                                          |
| VerticalAlign          | <code>VerticalAlign.Middle</code>                                                                                                                                                           |
| Visible                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode=DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 60</code><td style="background-color:#ffcccc; width:50%;">150</td></tr></table>                 |
| X                      | <code>30</code>                                                                                                                                                                             |
| Y                      | <code>DataCardValue3_1.Y + DataCardValue3_1.Height</code>                                                                                                                                   |
| ZIndex                 | <code>3</code>                                                                                                                                                                              |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table> |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(168, 0, 0, 1)</td></tr><tr><td style="background-color:#A80000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table>  |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(56, 56, 56, 1)</td></tr><tr><td style="background-color:#383838"></td></tr></table>                                                                                                                                                                                                                                                                                         |
| DisabledColor       | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table>                                                                                                                                                                                                                                                                                      |
| DisabledFill        | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverColor          | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| HoverFill           | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |
| PressedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| PressedColor        | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| PressedFill         | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value                 |
| -------------- | --------------------- |
| Parent Control | Product\_DataCard1\_1 |

## ErrorMessage5\_1

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![label](resources/label.png) | Type: label |

### Data

| Property | Value                                                                                                                                                                         |
| -------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Live     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Live.Assertive</code><td style="background-color:#ffcccc; width:50%;">Live.Off</td></tr></table> |
| Role     | <code>TextRole.Default</code>                                                                                                                                                 |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Error</code><td style="background-color:#ffcccc; width:50%;">"Text"</td></tr></table>     |

### Design

| Property               | Value                                                                                                                                                                                       |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <code>Align.Left</code>                                                                                                                                                                     |
| AutoHeight             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                 |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                                                              |
| BorderThickness        | <code>0</code>                                                                                                                                                                              |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                                               |
| FocusedBorderThickness | <code>0</code>                                                                                                                                                                              |
| Font                   | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                                                       |
| FontWeight             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>FontWeight.Semibold</code><td style="background-color:#ffcccc; width:50%;">FontWeight.Normal</td></tr></table> |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                                 |
| Italic                 | <code>false</code>                                                                                                                                                                          |
| LineHeight             | <code>1.2</code>                                                                                                                                                                            |
| Overflow               | <code>Overflow.Hidden</code>                                                                                                                                                                |
| PaddingBottom          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                   |
| PaddingLeft            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                   |
| PaddingRight           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                   |
| PaddingTop             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                   |
| Size                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>14</code><td style="background-color:#ffcccc; width:50%;">13</td></tr></table>                                 |
| Strikethrough          | <code>false</code>                                                                                                                                                                          |
| Underline              | <code>false</code>                                                                                                                                                                          |
| VerticalAlign          | <code>VerticalAlign.Middle</code>                                                                                                                                                           |
| Visible                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode=DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 60</code><td style="background-color:#ffcccc; width:50%;">150</td></tr></table>                 |
| X                      | <code>30</code>                                                                                                                                                                             |
| Y                      | <code>DataCardValue6_1.Y + DataCardValue6_1.Height</code>                                                                                                                                   |
| ZIndex                 | <code>3</code>                                                                                                                                                                              |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table> |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(168, 0, 0, 1)</td></tr><tr><td style="background-color:#A80000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table>  |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(56, 56, 56, 1)</td></tr><tr><td style="background-color:#383838"></td></tr></table>                                                                                                                                                                                                                                                                                         |
| DisabledColor       | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table>                                                                                                                                                                                                                                                                                      |
| DisabledFill        | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverColor          | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| HoverFill           | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |
| PressedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| PressedColor        | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| PressedFill         | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value                |
| -------------- | -------------------- |
| Parent Control | Prompt\_DataCard1\_1 |

## FavoriteIconButton2

| Property                    | Value      |
| --------------------------- | ---------- |
| ![icon](resources/icon.png) | Type: icon |

### Behavior

| Property | Value                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><pre><code>With(<br>    {<br>        promptLookup: LookUp(<br>            &#39;Prompt Favorites&#39;,<br>            Prompt.&#39;Prompt Library&#39; = galAuthoredPrompts.Selected.&#39;Prompt Library&#39; &amp;&amp; &#39;User Email&#39; = User().Email<br>        )<br>    },<br>    If(<br>        IsBlank(promptLookup),<br>        Patch(<br>            &#39;Prompt Favorites&#39;,<br>            Defaults(&#39;Prompt Favorites&#39;),<br>            {<br>                User: User().FullName,<br>                &#39;User Email&#39;: User().Email,<br>                Prompt: galAuthoredPrompts.Selected<br>            }<br>        );<br>        Notify(<br>            &quot;Prompt Saved to your Favorites!&quot;,<br>            NotificationType.Success<br>        ),<br>        Remove(<br>            &#39;Prompt Favorites&#39;,<br>            promptLookup<br>        );<br>        Notify(<br>            &quot;Prompt Removed from your Favorites!&quot;,<br>            NotificationType.Success<br>        )<br>    )<br>)</code></pre><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property        | Value                                                                                                                                                                               |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Favorite Prompt&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| Tooltip         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Add to Favorites&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| BorderThickness        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| DisplayMode            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| FocusedBorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>50</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| Icon                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><pre><code>If(<br>    IsBlank(<br>        LookUp(<br>            &#39;Prompt Favorites&#39;,<br>            Prompt.&#39;Prompt Library&#39; = galAuthoredPrompts.Selected.&#39;Prompt Library&#39; &amp;&amp; &#39;User Email&#39; = User().Email<br>        )<br>    ) Or<br>     IsBlank(<br>        LookUp(<br>            &#39;Prompt Favorites&#39;,<br>            Prompt.&#39;Prompt Library&#39; = galFavPrompts.Selected.Prompt.&#39;Prompt Library&#39; &amp;&amp; &#39;User Email&#39; = User().Email<br>        )<br>    ),<br>    Icon.Bookmark,<br>    Icon.BookmarkFilled<br>)</code></pre><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| PaddingBottom          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| PaddingLeft            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| PaddingRight           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| PaddingTop             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| TabIndex               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| Visible                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>And(!editMode, !newMode, !deleteMode)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>50</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| X                      | <code>0</code>                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| Y                      | <code>0</code>                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| ZIndex                 | <code>6</code>                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 120, 212, 1)</td></tr><tr><td style="background-color:#0078D4"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>   |
| DisabledBorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(245, 245, 245, 1)</td></tr><tr><td style="background-color:#F5F5F5"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| DisabledColor       | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(225, 223, 221, 1)</td></tr><tr><td style="background-color:#E1DFDD"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| DisabledFill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Fill                | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| HoverColor          | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(16, 110, 190, 1)</td></tr><tr><td style="background-color:#106EBE"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>  |
| HoverFill           | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| PressedBorderColor  | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| PressedColor        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(16, 110, 190, 1)</td></tr><tr><td style="background-color:#106EBE"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>  |
| PressedFill         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |

### Child & Parent Controls

| Property       | Value                             |
| -------------- | --------------------------------- |
| Parent Control | SelectedRecordHeaderContainer1\_1 |

## Form1\_1

| Property                    | Value      |
| --------------------------- | ---------- |
| ![form](resources/form.png) | Type: form |

### Behavior

| Property  | Value                                                                                                                                                                                                                                                         |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnFailure | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Notify(&quot;Cannot save. Please check if there are errors in the form.&quot;, NotificationType.Error)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| OnSuccess | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>UpdateContext({ CurrentItem: Self.LastSubmit, editMode: false, newMode: false })</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                       |

### Data

| Property    | Value                                                                                                                                                                                                                                 |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DataSource  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;Prompt Libraries&#39;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                     |
| DefaultMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(newMode, FormMode.New, editMode, FormMode.Edit, FormMode.View)</code><td style="background-color:#ffcccc; width:50%;">FormMode.Edit</td></tr></table> |
| Item        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>CurrentItem</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                    |

### Design

| Property        | Value                                                                                                                                                    |
| --------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle     | <code>BorderStyle.Solid</code>                                                                                                                           |
| Height          | <code>500</code>                                                                                                                                         |
| NumberOfColumns | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>2</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width           | <code>800</code>                                                                                                                                         |
| X               | <code>0</code>                                                                                                                                           |
| Y               | <code>0</code>                                                                                                                                           |
| ZIndex          | <code>3</code>                                                                                                                                           |

### Color Properties

| Property           | Value                                                                                                              |
| ------------------ | ------------------------------------------------------------------------------------------------------------------ |
| BorderColor        | <table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table> |
| Fill               | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>    |
| FocusedBorderColor | <code>Self.BorderColor</code>                                                                                      |

### Child & Parent Controls

| Property       | Value                  |
| -------------- | ---------------------- |
| Child Control  | Name\_DataCard1\_1     |
| Child Control  | Prompt\_DataCard1\_1   |
| Child Control  | Category\_DataCard1\_1 |
| Child Control  | Product\_DataCard1\_1  |
| Child Control  | Notes\_DataCard1\_1    |
| Child Control  | DataCard1\_1           |
| Parent Control | MainContainer1\_1      |

## galAuthoredPrompts

| Property                          | Value         |
| --------------------------------- | ------------- |
| ![gallery](resources/gallery.png) | Type: gallery |

### Data

| Property        | Value                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| --------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Authored Prompts List&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| Items           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><pre><code>If(<br>    TabList1_1.Selected.Value = &quot;AUTHORED&quot;,<br>    Search(<br>        Filter(<br>            &#39;Prompt Libraries&#39;,<br>            &#39;Created By&#39;.&#39;Primary Email&#39; = User().Email<br>        ),<br>        SearchInput1_2.Text,<br>        &quot;cr84c_name&quot;<br>    ),<br>   Search(<br>        Filter(<br>            &#39;Prompt Libraries&#39;,<br>            &#39;Created By&#39;.&#39;Primary Email&#39; = User().Email<br>        ),<br>        SearchInput1_2.Text,<br>        &quot;cr84c_name&quot;<br>    )<br>)</code></pre><td style="background-color:#ffcccc; width:50%;">CustomGallerySample</td></tr></table> |
| WrapCount       | <code>1</code>                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |

### Design

| Property            | Value                                                                                                                                                                                                   |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle         | <code>BorderStyle.Solid</code>                                                                                                                                                                          |
| DelayItemLoading    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                             |
| DisplayMode         | <code>DisplayMode.Edit</code>                                                                                                                                                                           |
| Height              | <code>575</code>                                                                                                                                                                                        |
| Layout              | <code>Layout.Vertical</code>                                                                                                                                                                            |
| LoadingSpinner      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LoadingSpinner.Data</code><td style="background-color:#ffcccc; width:50%;">LoadingSpinner.None</td></tr></table>           |
| LoadingSpinnerColor | <code>Self.BorderColor</code>                                                                                                                                                                           |
| TabIndex            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                |
| TemplatePadding     | <code>0</code>                                                                                                                                                                                          |
| TemplateSize        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>104</code><td style="background-color:#ffcccc; width:50%;">Min(160, Self.Height - 60)</td></tr></table>                    |
| Transition          | <code>Transition.None</code>                                                                                                                                                                            |
| Visible             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>TabList1_1.Selected.Value = &quot;AUTHORED&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width</code><td style="background-color:#ffcccc; width:50%;">640</td></tr></table>                                  |
| X                   | <code>0</code>                                                                                                                                                                                          |
| Y                   | <code>0</code>                                                                                                                                                                                          |
| ZIndex              | <code>1</code>                                                                                                                                                                                          |

### Color Properties

| Property            | Value                                                                                                              |
| ------------------- | ------------------------------------------------------------------------------------------------------------------ |
| BorderColor         | <table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table> |
| DisabledBorderColor | <code>Self.BorderColor</code>                                                                                      |
| DisabledFill        | <code>Self.Fill</code>                                                                                             |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>    |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                      |
| HoverBorderColor    | <code>Self.BorderColor</code>                                                                                      |
| HoverFill           | <code>Self.Fill</code>                                                                                             |
| PressedBorderColor  | <code>Self.BorderColor</code>                                                                                      |
| PressedFill         | <code>Self.Fill</code>                                                                                             |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Child Control  | galleryTemplate3\_1 |
| Child Control  | Rectangle3\_1       |
| Child Control  | NextArrow3\_1       |
| Child Control  | Image3\_1           |
| Child Control  | Title3\_1           |
| Child Control  | Separator3\_1       |
| Parent Control | Container5          |

## galFavPrompts

| Property                          | Value         |
| --------------------------------- | ------------- |
| ![gallery](resources/gallery.png) | Type: gallery |

### Data

| Property        | Value                                                                                                                                                                                                                                                                                                                       |
| --------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Favorited Prompts List&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                   |
| Items           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><pre><code><br>        Filter(<br>            &#39;Prompt Favorites&#39;,<br>            &#39;User Email&#39; = User().Email<br>        )<br><br></code></pre><td style="background-color:#ffcccc; width:50%;">CustomGallerySample</td></tr></table> |
| WrapCount       | <code>1</code>                                                                                                                                                                                                                                                                                                              |

### Design

| Property            | Value                                                                                                                                                                                                    |
| ------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle         | <code>BorderStyle.Solid</code>                                                                                                                                                                           |
| DelayItemLoading    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                              |
| DisplayMode         | <code>DisplayMode.Edit</code>                                                                                                                                                                            |
| Height              | <code>575</code>                                                                                                                                                                                         |
| Layout              | <code>Layout.Vertical</code>                                                                                                                                                                             |
| LoadingSpinner      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LoadingSpinner.Data</code><td style="background-color:#ffcccc; width:50%;">LoadingSpinner.None</td></tr></table>            |
| LoadingSpinnerColor | <code>Self.BorderColor</code>                                                                                                                                                                            |
| TabIndex            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                 |
| TemplatePadding     | <code>0</code>                                                                                                                                                                                           |
| TemplateSize        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>104</code><td style="background-color:#ffcccc; width:50%;">Min(160, Self.Height - 60)</td></tr></table>                     |
| Transition          | <code>Transition.None</code>                                                                                                                                                                             |
| Visible             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>TabList1_1.Selected.Value = &quot;FAVORITED&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width</code><td style="background-color:#ffcccc; width:50%;">640</td></tr></table>                                   |
| X                   | <code>0</code>                                                                                                                                                                                           |
| Y                   | <code>0</code>                                                                                                                                                                                           |
| ZIndex              | <code>2</code>                                                                                                                                                                                           |

### Color Properties

| Property            | Value                                                                                                              |
| ------------------- | ------------------------------------------------------------------------------------------------------------------ |
| BorderColor         | <table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table> |
| DisabledBorderColor | <code>Self.BorderColor</code>                                                                                      |
| DisabledFill        | <code>Self.Fill</code>                                                                                             |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>    |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                      |
| HoverBorderColor    | <code>Self.BorderColor</code>                                                                                      |
| HoverFill           | <code>Self.Fill</code>                                                                                             |
| PressedBorderColor  | <code>Self.BorderColor</code>                                                                                      |
| PressedFill         | <code>Self.Fill</code>                                                                                             |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Child Control  | galleryTemplate3\_2 |
| Child Control  | Rectangle3\_2       |
| Child Control  | NextArrow3\_2       |
| Child Control  | Image3\_2           |
| Child Control  | Title3\_2           |
| Child Control  | Separator3\_2       |
| Parent Control | Container5          |

## galleryTemplate3\_1

| Property                                          | Value                 |
| ------------------------------------------------- | --------------------- |
| ![galleryTemplate](resources/galleryTemplate.png) | Type: galleryTemplate |

### Behavior

| Property | Value                                                                                                                                                                                                               |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>UpdateContext({ itemSelected: true, CurrentItem: ThisItem })</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property     | Value                                                                                                                                                                                                                                                                                                                                |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| TemplateFill | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value              |
| -------------- | ------------------ |
| Parent Control | galAuthoredPrompts |

## galleryTemplate3\_2

| Property                                          | Value                 |
| ------------------------------------------------- | --------------------- |
| ![galleryTemplate](resources/galleryTemplate.png) | Type: galleryTemplate |

### Behavior

| Property | Value                                                                                                                                                                                                                                                                                                                                                                                                                           |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><pre><code>UpdateContext(<br>    {<br>        itemSelected: true,<br>        CurrentItem: LookUp(<br>            &#39;Prompt Libraries&#39;,<br>            &#39;Prompt Library&#39; = galFavPrompts.Selected.Prompt.&#39;Prompt Library&#39;<br>        )<br>    }<br>)</code></pre><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property     | Value                                                                                                                                                                                                                                                                                                                                |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| TemplateFill | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value         |
| -------------- | ------------- |
| Parent Control | galFavPrompts |

## HeaderContainer1\_1

| Property                                                                      | Value                               |
| ----------------------------------------------------------------------------- | ----------------------------------- |
| ![horizontalAutoLayoutContainer](resources/horizontalAutoLayoutContainer.png) | Type: horizontalAutoLayoutContainer |

### Design

| Property             | Value                                                                                                                                                                             |
| -------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>          |
| ChildTabPriority     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                       |
| DisplayMode          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>           |
| DropShadow           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DropShadow.Light</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>           |
| Height               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>75</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutDirection.Horizontal</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Auto</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>            |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                      |
| RadiusBottomLeft     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| RadiusBottomRight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| RadiusTopLeft        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| RadiusTopRight       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>500</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                        |
| X                    | <code>0</code>                                                                                                                                                                    |
| Y                    | <code>0</code>                                                                                                                                                                    |
| ZIndex               | <code>2</code>                                                                                                                                                                    |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                      |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Child Control  | Container1\_2       |
| Child Control  | Container1\_1       |
| Child Control  | Container3\_3       |
| Child Control  | Container3\_5       |
| Parent Control | ScreenContainer1\_1 |

## Icon2

| Property                    | Value      |
| --------------------------- | ---------- |
| ![icon](resources/icon.png) | Type: icon |

### Behavior

| Property | Value                                                                                                                                                         |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Back()</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property        | Value                                                                                                                                                                   |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Back&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                    |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderStyle            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| BorderThickness        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| DisplayMode            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| FocusedBorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>2</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>40</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| Icon                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Icon.BackArrow</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>    |
| TabIndex               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>64</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X                      | <code>0</code>                                                                                                                                                           |
| Y                      | <code>0</code>                                                                                                                                                           |
| ZIndex                 | <code>1</code>                                                                                                                                                           |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |
| Color               | <code>ColorValue(&quot;#287086&quot;)</code>                                                                                                                                                                                                                                                                                               |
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

| Property       | Value         |
| -------------- | ------------- |
| Parent Control | Container1\_2 |

## Image3\_1

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![image](resources/image.png) | Type: image |

### Behavior

| Property | Value                                                                                                                                                                 |
| -------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Select(Parent)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property | Value                                                                                                                                                                    |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Image    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>prompt</code><td style="background-color:#ffcccc; width:50%;">SampleImage</td></tr></table> |

### Design

| Property               | Value                                                                                                                                                        |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                               |
| BorderThickness        | <code>0</code>                                                                                                                                               |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                |
| FocusedBorderThickness | <code>2</code>                                                                                                                                               |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>40</code><td style="background-color:#ffcccc; width:50%;">100</td></tr></table> |
| ImagePosition          | <code>ImagePosition.Fit</code>                                                                                                                               |
| ImageRotation          | <code>ImageRotation.None</code>                                                                                                                              |
| PaddingBottom          | <code>0</code>                                                                                                                                               |
| PaddingLeft            | <code>0</code>                                                                                                                                               |
| PaddingRight           | <code>0</code>                                                                                                                                               |
| PaddingTop             | <code>0</code>                                                                                                                                               |
| RadiusBottomLeft       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;">0</td></tr></table>    |
| RadiusBottomRight      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;">0</td></tr></table>    |
| RadiusTopLeft          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;">0</td></tr></table>    |
| RadiusTopRight         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;">0</td></tr></table>    |
| TabIndex               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>-1</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>    |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>40</code><td style="background-color:#ffcccc; width:50%;">100</td></tr></table> |
| X                      | <code>16</code>                                                                                                                                              |
| Y                      | <code>(Parent.TemplateHeight / 2) - (Self.Height / 2)</code>                                                                                                 |
| ZIndex                 | <code>1</code>                                                                                                                                               |

### Color Properties

| Property            | Value                                                                                                                 |
| ------------------- | --------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table>    |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table> |
| DisabledFill        | <table border="0"><tr><td>RGBA(244, 244, 244, 1)</td></tr><tr><td style="background-color:#F4F4F4"></td></tr></table> |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>       |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                         |
| HoverBorderColor    | <code>ColorFade(Self.BorderColor, 20%)</code>                                                                         |
| HoverFill           | <code>ColorFade(Self.Fill, 20%)</code>                                                                                |
| PressedBorderColor  | <code>ColorFade(Self.BorderColor, -20%)</code>                                                                        |
| PressedFill         | <code>ColorFade(Self.Fill, -20%)</code>                                                                               |

### Child & Parent Controls

| Property       | Value              |
| -------------- | ------------------ |
| Parent Control | galAuthoredPrompts |

## Image3\_2

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![image](resources/image.png) | Type: image |

### Behavior

| Property | Value                                                                                                                                                                 |
| -------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Select(Parent)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property | Value                                                                                                                                                                    |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Image    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>prompt</code><td style="background-color:#ffcccc; width:50%;">SampleImage</td></tr></table> |

### Design

| Property               | Value                                                                                                                                                        |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                               |
| BorderThickness        | <code>0</code>                                                                                                                                               |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                |
| FocusedBorderThickness | <code>2</code>                                                                                                                                               |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>40</code><td style="background-color:#ffcccc; width:50%;">100</td></tr></table> |
| ImagePosition          | <code>ImagePosition.Fit</code>                                                                                                                               |
| ImageRotation          | <code>ImageRotation.None</code>                                                                                                                              |
| PaddingBottom          | <code>0</code>                                                                                                                                               |
| PaddingLeft            | <code>0</code>                                                                                                                                               |
| PaddingRight           | <code>0</code>                                                                                                                                               |
| PaddingTop             | <code>0</code>                                                                                                                                               |
| RadiusBottomLeft       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;">0</td></tr></table>    |
| RadiusBottomRight      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;">0</td></tr></table>    |
| RadiusTopLeft          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;">0</td></tr></table>    |
| RadiusTopRight         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;">0</td></tr></table>    |
| TabIndex               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>-1</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>    |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>40</code><td style="background-color:#ffcccc; width:50%;">100</td></tr></table> |
| X                      | <code>16</code>                                                                                                                                              |
| Y                      | <code>(Parent.TemplateHeight / 2) - (Self.Height / 2)</code>                                                                                                 |
| ZIndex                 | <code>1</code>                                                                                                                                               |

### Color Properties

| Property            | Value                                                                                                                 |
| ------------------- | --------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table>    |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table> |
| DisabledFill        | <table border="0"><tr><td>RGBA(244, 244, 244, 1)</td></tr><tr><td style="background-color:#F4F4F4"></td></tr></table> |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>       |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                         |
| HoverBorderColor    | <code>ColorFade(Self.BorderColor, 20%)</code>                                                                         |
| HoverFill           | <code>ColorFade(Self.Fill, 20%)</code>                                                                                |
| PressedBorderColor  | <code>ColorFade(Self.BorderColor, -20%)</code>                                                                        |
| PressedFill         | <code>ColorFade(Self.Fill, -20%)</code>                                                                               |

### Child & Parent Controls

| Property       | Value         |
| -------------- | ------------- |
| Parent Control | galFavPrompts |

## MainContainer1\_1

| Property                                                                  | Value                             |
| ------------------------------------------------------------------------- | --------------------------------- |
| ![verticalAutoLayoutContainer](resources/verticalAutoLayoutContainer.png) | Type: verticalAutoLayoutContainer |

### Design

| Property             | Value                                                                                                                                                                                                                                                              |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderStyle          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                           |
| ChildTabPriority     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                        |
| DisplayMode          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                            |
| DropShadow           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DropShadow.Light</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                            |
| Height               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>200</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                         |
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                      |
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutDirection.Vertical</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                    |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                           |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                  |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Auto</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                             |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                         |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                         |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                       |
| RadiusBottomLeft     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                           |
| RadiusBottomRight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                           |
| RadiusTopLeft        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                           |
| RadiusTopRight       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                           |
| Visible              | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(Or(deleteMode, And(MyProfile.Size = ScreenSize.Small, !newMode, !editMode, !itemSelected)), false, true)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>500</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                         |
| X                    | <code>0</code>                                                                                                                                                                                                                                                     |
| Y                    | <code>0</code>                                                                                                                                                                                                                                                     |
| ZIndex               | <code>3</code>                                                                                                                                                                                                                                                     |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                      |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value                             |
| -------------- | --------------------------------- |
| Child Control  | SelectedRecordHeaderContainer1\_1 |
| Child Control  | Form1\_1                          |
| Parent Control | BottomContainer1\_1               |

## Name\_DataCard1\_1

| Property                                      | Value               |
| --------------------------------------------- | ------------------- |
| ![typedDataCard](resources/typedDataCard.png) | Type: typedDataCard |

### Data

| Property    | Value                                                                                                                                                                                                                                                  |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| DataField   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;cr84c_name&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                          |
| Default     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.Name</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                   |
| DisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataSourceInfo([@&#39;Prompt Libraries&#39;],DataSourceInfo.DisplayName,&quot;cr84c_name&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| MaxLength   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataSourceInfo([@&#39;Prompt Libraries&#39;], DataSourceInfo.MaxLength, &quot;cr84c_name&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Required    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                            |
| Update      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>TextInputCanvas2_1.Value //DataCardValue1.Text</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                  |

### Design

| Property    | Value                                                                                                                                                                     |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>50</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>       |
| X           | <code>0</code>                                                                                                                                                            |
| Y           | <code>0</code>                                                                                                                                                            |
| ZIndex      | <code>3</code>                                                                                                                                                            |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                   |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Child Control  | StarVisible1\_1     |
| Child Control  | DataCardKey1\_1     |
| Child Control  | DataCardValue1\_1   |
| Child Control  | TextInputCanvas2\_1 |
| Child Control  | ErrorMessage1\_1    |
| Parent Control | Form1\_1            |

## NextArrow3\_1

| Property                    | Value      |
| --------------------------- | ---------- |
| ![icon](resources/icon.png) | Type: icon |

### Behavior

| Property | Value                                                                                                                                                                 |
| -------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Select(Parent)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property        | Value                                                                                                                                                                                |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Self.Tooltip</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                  |
| Tooltip         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;View item details&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property      | Value                                                                                                                                                                    |
| ------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderStyle   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| DisplayMode   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| Height        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>50</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| Icon          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Icon.ChevronRight</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| PaddingBottom | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>16</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| PaddingLeft   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>16</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| PaddingRight  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>16</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| PaddingTop    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>16</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| TabIndex      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>-1</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| Width         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>50</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X             | <code>Parent.TemplateWidth - Self.Width - 12</code>                                                                                                                      |
| Y             | <code>(Parent.TemplateHeight / 2) - (Self.Height / 2)</code>                                                                                                             |
| ZIndex        | <code>4</code>                                                                                                                                                           |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| DisabledBorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(56, 56, 56, 1)</td></tr><tr><td style="background-color:#383838"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |
| DisabledColor       | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(119, 119, 119, 1)</td></tr><tr><td style="background-color:#777777"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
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

| Property       | Value              |
| -------------- | ------------------ |
| Parent Control | galAuthoredPrompts |

## NextArrow3\_2

| Property                    | Value      |
| --------------------------- | ---------- |
| ![icon](resources/icon.png) | Type: icon |

### Behavior

| Property | Value                                                                                                                                                                 |
| -------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Select(Parent)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property        | Value                                                                                                                                                                                |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Self.Tooltip</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                  |
| Tooltip         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;View item details&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property      | Value                                                                                                                                                                    |
| ------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderStyle   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| DisplayMode   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| Height        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>50</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| Icon          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Icon.ChevronRight</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| PaddingBottom | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>16</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| PaddingLeft   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>16</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| PaddingRight  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>16</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| PaddingTop    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>16</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| TabIndex      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>-1</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| Width         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>50</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X             | <code>Parent.TemplateWidth - Self.Width - 12</code>                                                                                                                      |
| Y             | <code>(Parent.TemplateHeight / 2) - (Self.Height / 2)</code>                                                                                                             |
| ZIndex        | <code>4</code>                                                                                                                                                           |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| DisabledBorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(56, 56, 56, 1)</td></tr><tr><td style="background-color:#383838"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |
| DisabledColor       | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(119, 119, 119, 1)</td></tr><tr><td style="background-color:#777777"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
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

| Property       | Value         |
| -------------- | ------------- |
| Parent Control | galFavPrompts |

## Notes\_DataCard1\_1

| Property                                      | Value               |
| --------------------------------------------- | ------------------- |
| ![typedDataCard](resources/typedDataCard.png) | Type: typedDataCard |

### Data

| Property    | Value                                                                                                                                                                                                                                                   |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DataField   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;cr84c_notes&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                          |
| Default     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.Notes</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                   |
| DisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataSourceInfo([@&#39;Prompt Libraries&#39;],DataSourceInfo.DisplayName,&quot;cr84c_notes&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| MaxLength   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataSourceInfo([@&#39;Prompt Libraries&#39;], DataSourceInfo.MaxLength, &quot;cr84c_notes&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Required    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                            |
| Update      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>TextInputCanvas3_1.Value //DataCardValue4.Text</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                   |

### Design

| Property    | Value                                                                                                                                                                     |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>101</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>       |
| X           | <code>0</code>                                                                                                                                                            |
| Y           | <code>2</code>                                                                                                                                                            |
| ZIndex      | <code>1</code>                                                                                                                                                            |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                   |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Child Control  | StarVisible3\_1     |
| Child Control  | DataCardKey4\_1     |
| Child Control  | DataCardValue4\_1   |
| Child Control  | TextInputCanvas3\_1 |
| Child Control  | ErrorMessage3\_1    |
| Parent Control | Form1\_1            |

## Product1\_1

| Property                                    | Value              |
| ------------------------------------------- | ------------------ |
| ![pcfDataField](resources/pcfDataField.png) | Type: pcfDataField |

### Data

| Property         | Value                                                                                                                                                                            |
| ---------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FieldDisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Product&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>       |
| FieldName        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;cr84c_product&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| FieldType        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;s&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>             |
| FieldVariantName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;textualColumn&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Order            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>1</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |

### Design

| Property | Value                                                                                                                                                      |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Height   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>100</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>100</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| X        | <code>0</code>                                                                                                                                             |
| Y        | <code>0</code>                                                                                                                                             |
| ZIndex   | <code>11</code>                                                                                                                                            |

### Child & Parent Controls

| Property       | Value              |
| -------------- | ------------------ |
| Parent Control | ComboboxCanvas2\_1 |

## Product\_DataCard1\_1

| Property                                      | Value               |
| --------------------------------------------- | ------------------- |
| ![typedDataCard](resources/typedDataCard.png) | Type: typedDataCard |

### Data

| Property    | Value                                                                                                                                                                                                                                                     |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DataField   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;cr84c_Product&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                          |
| Default     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.Product</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                   |
| DisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataSourceInfo([@&#39;Prompt Libraries&#39;],DataSourceInfo.DisplayName,&quot;cr84c_Product&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Required    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                              |
| Update      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ComboboxCanvas2_1.Selected //DataCardValue3.Selected</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                               |

### Design

| Property    | Value                                                                                                                                                                     |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>50</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>360</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X           | <code>1</code>                                                                                                                                                            |
| Y           | <code>1</code>                                                                                                                                                            |
| ZIndex      | <code>1</code>                                                                                                                                                            |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                   |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |

### Child & Parent Controls

| Property       | Value              |
| -------------- | ------------------ |
| Child Control  | StarVisible4\_1    |
| Child Control  | DataCardKey3\_1    |
| Child Control  | DataCardValue3\_1  |
| Child Control  | ComboboxCanvas2\_1 |
| Child Control  | ErrorMessage4\_1   |
| Parent Control | Form1\_1           |

## Prompt\_DataCard1\_1

| Property                                      | Value               |
| --------------------------------------------- | ------------------- |
| ![typedDataCard](resources/typedDataCard.png) | Type: typedDataCard |

### Data

| Property    | Value                                                                                                                                                                                                                                                    |
| ----------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DataField   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;cr84c_prompt&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                          |
| Default     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.Prompt</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                   |
| DisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataSourceInfo([@&#39;Prompt Libraries&#39;],DataSourceInfo.DisplayName,&quot;cr84c_prompt&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Required    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                             |
| Update      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>TextInputCanvas1_1.Value //DataCardValue6.Text</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                    |

### Design

| Property    | Value                                                                                                                                                                     |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>234</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>       |
| X           | <code>1</code>                                                                                                                                                            |
| Y           | <code>0</code>                                                                                                                                                            |
| ZIndex      | <code>1</code>                                                                                                                                                            |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                   |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Child Control  | StarVisible5\_1     |
| Child Control  | DataCardKey6\_1     |
| Child Control  | DataCardValue6\_1   |
| Child Control  | TextInputCanvas1\_1 |
| Child Control  | ErrorMessage5\_1    |
| Parent Control | Form1\_1            |

## Rectangle3\_1

| Property                              | Value           |
| ------------------------------------- | --------------- |
| ![rectangle](resources/rectangle.png) | Type: rectangle |

### Behavior

| Property | Value                                                                                                                                                                 |
| -------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Select(Parent)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property        | Value                                                                                                                                                                                              |
| --------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                           |
| BorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                           |
| DisplayMode     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                            |
| Height          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.TemplateHeight - Separator3_1.Height</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| TabIndex        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>-1</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                          |
| Visible         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.IsSelected</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| Width           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                           |
| X               | <code>0</code>                                                                                                                                                                                     |
| Y               | <code>0</code>                                                                                                                                                                                     |
| ZIndex          | <code>6</code>                                                                                                                                                                                     |

### Color Properties

| Property           | Value                                                                                                                                                                                                                                                                                                                                   |
| ------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| DisabledFill       | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                  |
| Fill               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| FocusedBorderColor | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                           |
| HoverFill          | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                  |
| PressedFill        | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                  |

### Child & Parent Controls

| Property       | Value              |
| -------------- | ------------------ |
| Parent Control | galAuthoredPrompts |

## Rectangle3\_2

| Property                              | Value           |
| ------------------------------------- | --------------- |
| ![rectangle](resources/rectangle.png) | Type: rectangle |

### Behavior

| Property | Value                                                                                                                                                                 |
| -------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Select(Parent)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property        | Value                                                                                                                                                                                              |
| --------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                           |
| BorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                           |
| DisplayMode     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                            |
| Height          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.TemplateHeight - Separator3_2.Height</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| TabIndex        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>-1</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                          |
| Visible         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.IsSelected</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| Width           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                           |
| X               | <code>0</code>                                                                                                                                                                                     |
| Y               | <code>0</code>                                                                                                                                                                                     |
| ZIndex          | <code>6</code>                                                                                                                                                                                     |

### Color Properties

| Property           | Value                                                                                                                                                                                                                                                                                                                                   |
| ------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| DisabledFill       | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                  |
| Fill               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| FocusedBorderColor | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                           |
| HoverFill          | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                  |
| PressedFill        | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                  |

### Child & Parent Controls

| Property       | Value         |
| -------------- | ------------- |
| Parent Control | galFavPrompts |

## ResetFormButton1\_1

| Property                    | Value      |
| --------------------------- | ---------- |
| ![icon](resources/icon.png) | Type: icon |

### Behavior

| Property | Value                                                                                                                                                                                                                          |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ResetForm(Form1_1); UpdateContext({ editMode: false, newMode: false });</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property        | Value                                                                                                                                                                    |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Reset&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                        |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| BorderThickness        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                     |
| DisplayMode            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>      |
| FocusedBorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                     |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>50</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                    |
| Icon                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Icon.Cancel</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>           |
| PaddingBottom          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                    |
| PaddingLeft            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                    |
| PaddingRight           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                    |
| PaddingTop             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                    |
| TabIndex               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                     |
| Visible                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Or(editMode, newMode)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>50</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                    |
| X                      | <code>0</code>                                                                                                                                                               |
| Y                      | <code>0</code>                                                                                                                                                               |
| ZIndex                 | <code>4</code>                                                                                                                                                               |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 120, 212, 1)</td></tr><tr><td style="background-color:#0078D4"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>   |
| DisabledBorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(245, 245, 245, 1)</td></tr><tr><td style="background-color:#F5F5F5"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| DisabledColor       | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(225, 223, 221, 1)</td></tr><tr><td style="background-color:#E1DFDD"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| DisabledFill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Fill                | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| HoverColor          | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(16, 110, 190, 1)</td></tr><tr><td style="background-color:#106EBE"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>  |
| HoverFill           | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| PressedBorderColor  | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| PressedColor        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(16, 110, 190, 1)</td></tr><tr><td style="background-color:#106EBE"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>  |
| PressedFill         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |

### Child & Parent Controls

| Property       | Value                             |
| -------------- | --------------------------------- |
| Parent Control | SelectedRecordHeaderContainer1\_1 |

## ResultsContainer\_1

| Property                                                                  | Value                             |
| ------------------------------------------------------------------------- | --------------------------------- |
| ![verticalAutoLayoutContainer](resources/verticalAutoLayoutContainer.png) | Type: verticalAutoLayoutContainer |

### Design

| Property             | Value                                                                                                                                                                                                                                               |
| -------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                            |
| ChildTabPriority     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                         |
| DisplayMode          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                             |
| DropShadow           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DropShadow.Light</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                             |
| Height               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>200</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                          |
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                       |
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutDirection.Vertical</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                     |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                            |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                   |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Auto</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                              |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                          |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                          |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                        |
| RadiusBottomLeft     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                            |
| RadiusBottomRight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                            |
| RadiusTopLeft        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                            |
| RadiusTopRight       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                            |
| Visible              | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(And(MyProfile.Size = ScreenSize.Small, Or(newMode, editMode, itemSelected)), false, true)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>500</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                          |
| X                    | <code>0</code>                                                                                                                                                                                                                                      |
| Y                    | <code>0</code>                                                                                                                                                                                                                                      |
| ZIndex               | <code>2</code>                                                                                                                                                                                                                                      |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                      |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Child Control  | Container6\_1       |
| Child Control  | SearchContainer1\_1 |
| Child Control  | TabList1\_1         |
| Child Control  | Container2\_1       |
| Child Control  | Container5          |
| Parent Control | BottomContainer1\_1 |

## ScreenContainer1\_1

| Property                                                                  | Value                             |
| ------------------------------------------------------------------------- | --------------------------------- |
| ![verticalAutoLayoutContainer](resources/verticalAutoLayoutContainer.png) | Type: verticalAutoLayoutContainer |

### Design

| Property             | Value                                                                                                                                                                             |
| -------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>          |
| ChildTabPriority     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                       |
| DisplayMode          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>           |
| DropShadow           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DropShadow.Light</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>           |
| Height               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Height</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>              |
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Stretch</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>   |
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutDirection.Vertical</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>   |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>16</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Auto</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>            |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                      |
| PaddingBottom        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>16</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| PaddingLeft          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>16</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| PaddingRight         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>16</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| PaddingTop           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>16</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| RadiusBottomLeft     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| RadiusBottomRight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| RadiusTopLeft        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| RadiusTopRight       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>               |
| X                    | <code>0</code>                                                                                                                                                                    |
| Y                    | <code>0</code>                                                                                                                                                                    |
| ZIndex               | <code>1</code>                                                                                                                                                                    |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                      |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(245, 245, 245, 1)</td></tr><tr><td style="background-color:#F5F5F5"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Child Control  | HeaderContainer1\_1 |
| Child Control  | BottomContainer1\_1 |
| Parent Control | MyProfile           |

## SearchContainer1\_1

| Property                                                                      | Value                               |
| ----------------------------------------------------------------------------- | ----------------------------------- |
| ![horizontalAutoLayoutContainer](resources/horizontalAutoLayoutContainer.png) | Type: horizontalAutoLayoutContainer |

### Design

| Property             | Value                                                                                                                                                                             |
| -------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>          |
| ChildTabPriority     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                       |
| DisplayMode          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>           |
| DropShadow           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DropShadow.None</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>            |
| Height               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>44</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutDirection.Horizontal</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Auto</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>            |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                      |
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>500</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                        |
| X                    | <code>0</code>                                                                                                                                                                    |
| Y                    | <code>0</code>                                                                                                                                                                    |
| ZIndex               | <code>2</code>                                                                                                                                                                    |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                      |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(245, 245, 245, 1)</td></tr><tr><td style="background-color:#F5F5F5"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Child Control  | SearchInput1\_2     |
| Child Control  | SearchIcon1\_2      |
| Parent Control | ResultsContainer\_1 |

## SearchIcon1\_2

| Property                    | Value      |
| --------------------------- | ---------- |
| ![icon](resources/icon.png) | Type: icon |

### Design

| Property      | Value                                                                                                                                                                    |
| ------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderStyle   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| DisplayMode   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| Height        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>44</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| Icon          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Icon.Search</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>       |
| PaddingBottom | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| PaddingLeft   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| PaddingRight  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| PaddingTop    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| Width         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>44</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X             | <code>0</code>                                                                                                                                                           |
| Y             | <code>0</code>                                                                                                                                                           |
| ZIndex        | <code>8</code>                                                                                                                                                           |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 120, 212, 1)</td></tr><tr><td style="background-color:#0078D4"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>   |
| DisabledBorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(56, 56, 56, 1)</td></tr><tr><td style="background-color:#383838"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |
| DisabledColor       | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(119, 119, 119, 1)</td></tr><tr><td style="background-color:#777777"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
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

| Property       | Value               |
| -------------- | ------------------- |
| Parent Control | SearchContainer1\_1 |

## SearchInput1\_2

| Property                    | Value      |
| --------------------------- | ---------- |
| ![text](resources/text.png) | Type: text |

### Data

| Property        | Value                                                                                                                                                                           |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Search Box&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>   |
| Default         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;&quot;</code><td style="background-color:#ffcccc; width:50%;">"Text input"</td></tr></table> |
| DelayOutput     | <code>false</code>                                                                                                                                                              |
| HintText        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Search&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>       |

### Design

| Property            | Value                                                                                                                                                                                    |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align               | <code>Align.Left</code>                                                                                                                                                                  |
| BorderStyle         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.None</code><td style="background-color:#ffcccc; width:50%;">BorderStyle.Solid</td></tr></table> |
| DisplayMode         | <code>DisplayMode.Edit</code>                                                                                                                                                            |
| Font                | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                                                    |
| FontWeight          | <code>FontWeight.Normal</code>                                                                                                                                                           |
| Format              | <code>TextFormat.Text</code>                                                                                                                                                             |
| Height              | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>44</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                              |
| Mode                | <code>TextMode.SingleLine</code>                                                                                                                                                         |
| VirtualKeyboardMode | <code>VirtualKeyboardMode.Auto</code>                                                                                                                                                    |
| Width               | <code>320</code>                                                                                                                                                                         |
| X                   | <code>0</code>                                                                                                                                                                           |
| Y                   | <code>0</code>                                                                                                                                                                           |
| ZIndex              | <code>7</code>                                                                                                                                                                           |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                         |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table>    |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(70, 68, 64, 1)</td></tr><tr><td style="background-color:#464440"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table>    |
| DisabledBorderColor | <code>ColorFade(Self.BorderColor, 40%)</code>                                                                                                                                                                                                                                                                                                                                                                 |
| DisabledColor       | <code>ColorFade(Self.Color, 40%)</code>                                                                                                                                                                                                                                                                                                                                                                       |
| DisabledFill        | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                        |
| Fill                | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td></tr></table> |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                                 |
| HoverBorderColor    | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                       |
| HoverColor          | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                       |
| HoverFill           | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(186, 202, 226, 1)</td></tr><tr><td style="background-color:#BACAE2"></td></tr></table></td></tr></table> |
| PressedBorderColor  | <code>Self.HoverBorderColor</code>                                                                                                                                                                                                                                                                                                                                                                            |
| PressedColor        | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                       |
| PressedFill         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>Self.Fill</td></tr></table></td></tr></table>                                                                 |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Parent Control | SearchContainer1\_1 |

## SelectedRecordHeaderContainer1\_1

| Property                                                                      | Value                               |
| ----------------------------------------------------------------------------- | ----------------------------------- |
| ![horizontalAutoLayoutContainer](resources/horizontalAutoLayoutContainer.png) | Type: horizontalAutoLayoutContainer |

### Design

| Property             | Value                                                                                                                                                                             |
| -------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>          |
| ChildTabPriority     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                       |
| DisplayMode          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>           |
| DropShadow           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DropShadow.Light</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>           |
| Height               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>50</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>    |
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutDirection.Horizontal</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Auto</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>            |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                      |
| RadiusBottomLeft     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| RadiusBottomRight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| RadiusTopLeft        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| RadiusTopRight       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>500</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                        |
| X                    | <code>0</code>                                                                                                                                                                    |
| Y                    | <code>0</code>                                                                                                                                                                    |
| ZIndex               | <code>1</code>                                                                                                                                                                    |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                      |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value                   |
| -------------- | ----------------------- |
| Child Control  | BackIconButton1\_1      |
| Child Control  | SelectedRecordTitle1\_1 |
| Child Control  | SubmitFormButton1\_1    |
| Child Control  | ResetFormButton1\_1     |
| Child Control  | DeleteIconButton1\_1    |
| Child Control  | FavoriteIconButton2     |
| Child Control  | CopyIconButton2         |
| Child Control  | EditIconButton1\_4      |
| Parent Control | MainContainer1\_1       |

## SelectedRecordTitle1\_1

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![label](resources/label.png) | Type: label |

### Data

| Property | Value                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Live     | <code>Live.Off</code>                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| Role     | <code>TextRole.Default</code>                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><pre><code>If(<br>    newMode,<br>    &quot;New Prompt&quot;,<br>    If(<br>        Len(CurrentItem.Name) &gt;= 9 &amp;&amp; Landing.Size = ScreenSize.Small,<br>        Left(<br>            CurrentItem.Name,<br>            8<br>        ) &amp; &quot;...&quot;,<br>        CurrentItem.Name<br>    )<br>)<br>//If(newMode, &quot;New Prompt&quot;, galAuthoredPrompts.Selected.Title3_1)</code></pre><td style="background-color:#ffcccc; width:50%;">"Text"</td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                                          |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <code>Align.Left</code>                                                                                                                                                                        |
| BorderStyle            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.None</code><td style="background-color:#ffcccc; width:50%;">BorderStyle.Solid</td></tr></table>       |
| BorderThickness        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>2</code><td style="background-color:#ffcccc; width:50%;">0</td></tr></table>                                      |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                                                  |
| FocusedBorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;">0</td></tr></table>                                      |
| Font                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Font.&#39;Segoe UI&#39;</code><td style="background-color:#ffcccc; width:50%;">Font.'Open Sans'</td></tr></table> |
| FontWeight             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>FontWeight.Semibold</code><td style="background-color:#ffcccc; width:50%;">FontWeight.Normal</td></tr></table>    |
| Height                 | <code>40</code>                                                                                                                                                                                |
| Italic                 | <code>false</code>                                                                                                                                                                             |
| LineHeight             | <code>1.2</code>                                                                                                                                                                               |
| Overflow               | <code>Overflow.Hidden</code>                                                                                                                                                                   |
| PaddingBottom          | <code>5</code>                                                                                                                                                                                 |
| PaddingLeft            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                     |
| PaddingRight           | <code>5</code>                                                                                                                                                                                 |
| PaddingTop             | <code>5</code>                                                                                                                                                                                 |
| Size                   | <code>13</code>                                                                                                                                                                                |
| Strikethrough          | <code>false</code>                                                                                                                                                                             |
| Underline              | <code>false</code>                                                                                                                                                                             |
| VerticalAlign          | <code>VerticalAlign.Middle</code>                                                                                                                                                              |
| Width                  | <code>150</code>                                                                                                                                                                               |
| X                      | <code>0</code>                                                                                                                                                                                 |
| Y                      | <code>0</code>                                                                                                                                                                                 |
| ZIndex                 | <code>2</code>                                                                                                                                                                                 |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                               |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table>          |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(50, 49, 48, 1)</td></tr><tr><td style="background-color:#323130"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table>          |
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

| Property       | Value                             |
| -------------- | --------------------------------- |
| Parent Control | SelectedRecordHeaderContainer1\_1 |

## Separator3\_1

| Property                              | Value           |
| ------------------------------------- | --------------- |
| ![rectangle](resources/rectangle.png) | Type: rectangle |

### Behavior

| Property | Value                                                                                                                                                                 |
| -------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Select(Parent)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property        | Value                                                                                                                                                                       |
| --------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>    |
| BorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                    |
| DisplayMode     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| Height          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                    |
| TabIndex        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>-1</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                   |
| Width           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.TemplateWidth</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| X               | <code>0</code>                                                                                                                                                              |
| Y               | <code>Parent.TemplateHeight - Self.Height</code>                                                                                                                            |
| ZIndex          | <code>5</code>                                                                                                                                                              |

### Color Properties

| Property           | Value                                                                                                                                                                                                                                                                                                                                      |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |
| DisabledFill       | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                     |
| Fill               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| FocusedBorderColor | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                              |
| HoverFill          | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                     |
| PressedFill        | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value              |
| -------------- | ------------------ |
| Parent Control | galAuthoredPrompts |

## Separator3\_2

| Property                              | Value           |
| ------------------------------------- | --------------- |
| ![rectangle](resources/rectangle.png) | Type: rectangle |

### Behavior

| Property | Value                                                                                                                                                                 |
| -------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Select(Parent)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property        | Value                                                                                                                                                                       |
| --------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>    |
| BorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                    |
| DisplayMode     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| Height          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                    |
| TabIndex        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>-1</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                   |
| Width           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.TemplateWidth</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| X               | <code>0</code>                                                                                                                                                              |
| Y               | <code>Parent.TemplateHeight - Self.Height</code>                                                                                                                            |
| ZIndex          | <code>5</code>                                                                                                                                                              |

### Color Properties

| Property           | Value                                                                                                                                                                                                                                                                                                                                      |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |
| DisabledFill       | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                     |
| Fill               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| FocusedBorderColor | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                              |
| HoverFill          | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                     |
| PressedFill        | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value         |
| -------------- | ------------- |
| Parent Control | galFavPrompts |

## StarVisible1\_1

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![label](resources/label.png) | Type: label |

### Data

| Property | Value                                                                                                                                                                      |
| -------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Live     | <code>Live.Off</code>                                                                                                                                                      |
| Role     | <code>TextRole.Default</code>                                                                                                                                              |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;*&quot;</code><td style="background-color:#ffcccc; width:50%;">"Text"</td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                                                            |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Align.Center</code><td style="background-color:#ffcccc; width:50%;">Align.Left</td></tr></table>                                    |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                                                                                   |
| BorderThickness        | <code>0</code>                                                                                                                                                                                                   |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                                                                    |
| FocusedBorderThickness | <code>0</code>                                                                                                                                                                                                   |
| Font                   | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                                                                            |
| FontWeight             | <code>FontWeight.Normal</code>                                                                                                                                                                                   |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataCardKey1_1.Height</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                                   |
| Italic                 | <code>false</code>                                                                                                                                                                                               |
| LineHeight             | <code>1.2</code>                                                                                                                                                                                                 |
| Overflow               | <code>Overflow.Hidden</code>                                                                                                                                                                                     |
| PaddingBottom          | <code>5</code>                                                                                                                                                                                                   |
| PaddingLeft            | <code>5</code>                                                                                                                                                                                                   |
| PaddingRight           | <code>5</code>                                                                                                                                                                                                   |
| PaddingTop             | <code>5</code>                                                                                                                                                                                                   |
| Size                   | <code>13</code>                                                                                                                                                                                                  |
| Strikethrough          | <code>false</code>                                                                                                                                                                                               |
| Underline              | <code>false</code>                                                                                                                                                                                               |
| VerticalAlign          | <code>VerticalAlign.Middle</code>                                                                                                                                                                                |
| Visible                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>And(Parent.Required, Parent.DisplayMode=DisplayMode.Edit)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">150</td></tr></table>                                                     |
| Wrap                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                     |
| X                      | <code>0</code>                                                                                                                                                                                                   |
| Y                      | <code>DataCardKey1_1.Y</code>                                                                                                                                                                                    |
| ZIndex                 | <code>4</code>                                                                                                                                                                                                   |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table> |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table> |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(56, 56, 56, 1)</td></tr><tr><td style="background-color:#383838"></td></tr></table>                                                                                                                                                                                                                                                                                         |
| DisabledColor       | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table>                                                                                                                                                                                                                                                                                      |
| DisabledFill        | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverColor          | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| HoverFill           | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |
| PressedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| PressedColor        | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| PressedFill         | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value              |
| -------------- | ------------------ |
| Parent Control | Name\_DataCard1\_1 |

## StarVisible2\_1

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![label](resources/label.png) | Type: label |

### Data

| Property | Value                                                                                                                                                                      |
| -------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Live     | <code>Live.Off</code>                                                                                                                                                      |
| Role     | <code>TextRole.Default</code>                                                                                                                                              |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;*&quot;</code><td style="background-color:#ffcccc; width:50%;">"Text"</td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                                                            |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Align.Center</code><td style="background-color:#ffcccc; width:50%;">Align.Left</td></tr></table>                                    |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                                                                                   |
| BorderThickness        | <code>0</code>                                                                                                                                                                                                   |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                                                                    |
| FocusedBorderThickness | <code>0</code>                                                                                                                                                                                                   |
| Font                   | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                                                                            |
| FontWeight             | <code>FontWeight.Normal</code>                                                                                                                                                                                   |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataCardKey2_1.Height</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                                   |
| Italic                 | <code>false</code>                                                                                                                                                                                               |
| LineHeight             | <code>1.2</code>                                                                                                                                                                                                 |
| Overflow               | <code>Overflow.Hidden</code>                                                                                                                                                                                     |
| PaddingBottom          | <code>5</code>                                                                                                                                                                                                   |
| PaddingLeft            | <code>5</code>                                                                                                                                                                                                   |
| PaddingRight           | <code>5</code>                                                                                                                                                                                                   |
| PaddingTop             | <code>5</code>                                                                                                                                                                                                   |
| Size                   | <code>13</code>                                                                                                                                                                                                  |
| Strikethrough          | <code>false</code>                                                                                                                                                                                               |
| Underline              | <code>false</code>                                                                                                                                                                                               |
| VerticalAlign          | <code>VerticalAlign.Middle</code>                                                                                                                                                                                |
| Visible                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>And(Parent.Required, Parent.DisplayMode=DisplayMode.Edit)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">150</td></tr></table>                                                     |
| Wrap                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                     |
| X                      | <code>0</code>                                                                                                                                                                                                   |
| Y                      | <code>DataCardKey2_1.Y</code>                                                                                                                                                                                    |
| ZIndex                 | <code>4</code>                                                                                                                                                                                                   |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table> |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table> |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(56, 56, 56, 1)</td></tr><tr><td style="background-color:#383838"></td></tr></table>                                                                                                                                                                                                                                                                                         |
| DisabledColor       | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table>                                                                                                                                                                                                                                                                                      |
| DisabledFill        | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverColor          | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| HoverFill           | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |
| PressedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| PressedColor        | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| PressedFill         | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value                  |
| -------------- | ---------------------- |
| Parent Control | Category\_DataCard1\_1 |

## StarVisible3\_1

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![label](resources/label.png) | Type: label |

### Data

| Property | Value                                                                                                                                                                      |
| -------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Live     | <code>Live.Off</code>                                                                                                                                                      |
| Role     | <code>TextRole.Default</code>                                                                                                                                              |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;*&quot;</code><td style="background-color:#ffcccc; width:50%;">"Text"</td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                                                            |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Align.Center</code><td style="background-color:#ffcccc; width:50%;">Align.Left</td></tr></table>                                    |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                                                                                   |
| BorderThickness        | <code>0</code>                                                                                                                                                                                                   |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                                                                    |
| FocusedBorderThickness | <code>0</code>                                                                                                                                                                                                   |
| Font                   | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                                                                            |
| FontWeight             | <code>FontWeight.Normal</code>                                                                                                                                                                                   |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataCardKey4_1.Height</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                                   |
| Italic                 | <code>false</code>                                                                                                                                                                                               |
| LineHeight             | <code>1.2</code>                                                                                                                                                                                                 |
| Overflow               | <code>Overflow.Hidden</code>                                                                                                                                                                                     |
| PaddingBottom          | <code>5</code>                                                                                                                                                                                                   |
| PaddingLeft            | <code>5</code>                                                                                                                                                                                                   |
| PaddingRight           | <code>5</code>                                                                                                                                                                                                   |
| PaddingTop             | <code>5</code>                                                                                                                                                                                                   |
| Size                   | <code>13</code>                                                                                                                                                                                                  |
| Strikethrough          | <code>false</code>                                                                                                                                                                                               |
| Underline              | <code>false</code>                                                                                                                                                                                               |
| VerticalAlign          | <code>VerticalAlign.Middle</code>                                                                                                                                                                                |
| Visible                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>And(Parent.Required, Parent.DisplayMode=DisplayMode.Edit)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">150</td></tr></table>                                                     |
| Wrap                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                     |
| X                      | <code>0</code>                                                                                                                                                                                                   |
| Y                      | <code>DataCardKey4_1.Y</code>                                                                                                                                                                                    |
| ZIndex                 | <code>4</code>                                                                                                                                                                                                   |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table> |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table> |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(56, 56, 56, 1)</td></tr><tr><td style="background-color:#383838"></td></tr></table>                                                                                                                                                                                                                                                                                         |
| DisabledColor       | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table>                                                                                                                                                                                                                                                                                      |
| DisabledFill        | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverColor          | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| HoverFill           | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |
| PressedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| PressedColor        | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| PressedFill         | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Parent Control | Notes\_DataCard1\_1 |

## StarVisible4\_1

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![label](resources/label.png) | Type: label |

### Data

| Property | Value                                                                                                                                                                      |
| -------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Live     | <code>Live.Off</code>                                                                                                                                                      |
| Role     | <code>TextRole.Default</code>                                                                                                                                              |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;*&quot;</code><td style="background-color:#ffcccc; width:50%;">"Text"</td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                                                            |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Align.Center</code><td style="background-color:#ffcccc; width:50%;">Align.Left</td></tr></table>                                    |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                                                                                   |
| BorderThickness        | <code>0</code>                                                                                                                                                                                                   |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                                                                    |
| FocusedBorderThickness | <code>0</code>                                                                                                                                                                                                   |
| Font                   | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                                                                            |
| FontWeight             | <code>FontWeight.Normal</code>                                                                                                                                                                                   |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataCardKey3_1.Height</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                                   |
| Italic                 | <code>false</code>                                                                                                                                                                                               |
| LineHeight             | <code>1.2</code>                                                                                                                                                                                                 |
| Overflow               | <code>Overflow.Hidden</code>                                                                                                                                                                                     |
| PaddingBottom          | <code>5</code>                                                                                                                                                                                                   |
| PaddingLeft            | <code>5</code>                                                                                                                                                                                                   |
| PaddingRight           | <code>5</code>                                                                                                                                                                                                   |
| PaddingTop             | <code>5</code>                                                                                                                                                                                                   |
| Size                   | <code>13</code>                                                                                                                                                                                                  |
| Strikethrough          | <code>false</code>                                                                                                                                                                                               |
| Underline              | <code>false</code>                                                                                                                                                                                               |
| VerticalAlign          | <code>VerticalAlign.Middle</code>                                                                                                                                                                                |
| Visible                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>And(Parent.Required, Parent.DisplayMode=DisplayMode.Edit)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">150</td></tr></table>                                                     |
| Wrap                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                     |
| X                      | <code>0</code>                                                                                                                                                                                                   |
| Y                      | <code>DataCardKey3_1.Y</code>                                                                                                                                                                                    |
| ZIndex                 | <code>4</code>                                                                                                                                                                                                   |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table> |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table> |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(56, 56, 56, 1)</td></tr><tr><td style="background-color:#383838"></td></tr></table>                                                                                                                                                                                                                                                                                         |
| DisabledColor       | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table>                                                                                                                                                                                                                                                                                      |
| DisabledFill        | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverColor          | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| HoverFill           | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |
| PressedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| PressedColor        | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| PressedFill         | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value                 |
| -------------- | --------------------- |
| Parent Control | Product\_DataCard1\_1 |

## StarVisible5\_1

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![label](resources/label.png) | Type: label |

### Data

| Property | Value                                                                                                                                                                      |
| -------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Live     | <code>Live.Off</code>                                                                                                                                                      |
| Role     | <code>TextRole.Default</code>                                                                                                                                              |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;*&quot;</code><td style="background-color:#ffcccc; width:50%;">"Text"</td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                                                            |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Align.Center</code><td style="background-color:#ffcccc; width:50%;">Align.Left</td></tr></table>                                    |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                                                                                   |
| BorderThickness        | <code>0</code>                                                                                                                                                                                                   |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                                                                    |
| FocusedBorderThickness | <code>0</code>                                                                                                                                                                                                   |
| Font                   | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                                                                            |
| FontWeight             | <code>FontWeight.Normal</code>                                                                                                                                                                                   |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataCardKey6_1.Height</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                                   |
| Italic                 | <code>false</code>                                                                                                                                                                                               |
| LineHeight             | <code>1.2</code>                                                                                                                                                                                                 |
| Overflow               | <code>Overflow.Hidden</code>                                                                                                                                                                                     |
| PaddingBottom          | <code>5</code>                                                                                                                                                                                                   |
| PaddingLeft            | <code>5</code>                                                                                                                                                                                                   |
| PaddingRight           | <code>5</code>                                                                                                                                                                                                   |
| PaddingTop             | <code>5</code>                                                                                                                                                                                                   |
| Size                   | <code>13</code>                                                                                                                                                                                                  |
| Strikethrough          | <code>false</code>                                                                                                                                                                                               |
| Underline              | <code>false</code>                                                                                                                                                                                               |
| VerticalAlign          | <code>VerticalAlign.Middle</code>                                                                                                                                                                                |
| Visible                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>And(Parent.Required, Parent.DisplayMode=DisplayMode.Edit)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">150</td></tr></table>                                                     |
| Wrap                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                     |
| X                      | <code>0</code>                                                                                                                                                                                                   |
| Y                      | <code>DataCardKey6_1.Y</code>                                                                                                                                                                                    |
| ZIndex                 | <code>4</code>                                                                                                                                                                                                   |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table> |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table> |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(56, 56, 56, 1)</td></tr><tr><td style="background-color:#383838"></td></tr></table>                                                                                                                                                                                                                                                                                         |
| DisabledColor       | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table>                                                                                                                                                                                                                                                                                      |
| DisabledFill        | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverColor          | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| HoverFill           | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |
| PressedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| PressedColor        | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| PressedFill         | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value                |
| -------------- | -------------------- |
| Parent Control | Prompt\_DataCard1\_1 |

## SubmitFormButton1\_1

| Property                    | Value      |
| --------------------------- | ---------- |
| ![icon](resources/icon.png) | Type: icon |

### Behavior

| Property | Value                                                                                                                                                                      |
| -------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>SubmitForm(Form1_1)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property        | Value                                                                                                                                                                     |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Submit&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                        |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| BorderThickness        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                     |
| DisplayMode            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>      |
| FocusedBorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                     |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>50</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                    |
| Icon                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Icon.Check</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>            |
| PaddingBottom          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                    |
| PaddingLeft            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                    |
| PaddingRight           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                    |
| PaddingTop             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                    |
| TabIndex               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                     |
| Visible                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Or(editMode, newMode)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>50</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                    |
| X                      | <code>0</code>                                                                                                                                                               |
| Y                      | <code>0</code>                                                                                                                                                               |
| ZIndex                 | <code>3</code>                                                                                                                                                               |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 120, 212, 1)</td></tr><tr><td style="background-color:#0078D4"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>   |
| DisabledBorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(245, 245, 245, 1)</td></tr><tr><td style="background-color:#F5F5F5"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| DisabledColor       | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(225, 223, 221, 1)</td></tr><tr><td style="background-color:#E1DFDD"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| DisabledFill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Fill                | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| HoverColor          | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(16, 110, 190, 1)</td></tr><tr><td style="background-color:#106EBE"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>  |
| HoverFill           | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| PressedBorderColor  | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| PressedColor        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(16, 110, 190, 1)</td></tr><tr><td style="background-color:#106EBE"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>  |
| PressedFill         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |

### Child & Parent Controls

| Property       | Value                             |
| -------------- | --------------------------------- |
| Parent Control | SelectedRecordHeaderContainer1\_1 |

## TabList1\_1

| Property                                                                          | Value                                  |
| --------------------------------------------------------------------------------- | -------------------------------------- |
| ![PowerApps\_CoreControls\_TabList](resources/PowerApps_CoreControls_TabList.png) | Type: PowerApps\_CoreControls\_TabList |

### Data

| Property        | Value                                                                                                                                                                                                                             |
| --------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;My Profile Tabs&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                |
| Items           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>[&quot;AUTHORED&quot;,&quot;FAVORITED&quot;]</code><td style="background-color:#ffcccc; width:50%;">["Item 1", "Item 2", "Item 3"]</td></tr></table> |

### Design

| Property    | Value                                                                                                                                                         |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                 |
| Height      | <code>55</code>                                                                                                                                               |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>300</code><td style="background-color:#ffcccc; width:50%;">280</td></tr></table> |
| X           | <code>0</code>                                                                                                                                                |
| Y           | <code>0</code>                                                                                                                                                |
| ZIndex      | <code>3</code>                                                                                                                                                |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Parent Control | ResultsContainer\_1 |

## TextCanvas1\_2

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property      | Value                                                                                                                                                                                            |
| ------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Align         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Align&#39;.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>          |
| Size          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>21</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                        |
| Text          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;   MY PROFILE&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| VerticalAlign | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.VerticalAlign&#39;.Middle</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Weight        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Semibold</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>      |
| Wrap          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                     |

### Design

| Property    | Value                                                                                                                                                        |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                |
| Height      | <code>32</code>                                                                                                                                              |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>400</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>0</code>                                                                                                                                               |
| Y           | <code>0</code>                                                                                                                                               |
| ZIndex      | <code>2</code>                                                                                                                                               |

### Child & Parent Controls

| Property       | Value         |
| -------------- | ------------- |
| Parent Control | Container1\_1 |

## TextCanvas2\_1

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property      | Value                                                                                                                                                                                                                                                                                                                                        |
| ------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Align&#39;.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                     |
| Text          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(TabList1_1.Selected.Value = &quot;AUTHORED&quot;, CountRows(galAuthoredPrompts.AllItems) &amp; &quot; results&quot;, CountRows(galFavPrompts.AllItems) &amp; &quot; results&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| VerticalAlign | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.VerticalAlign&#39;.Middle</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                             |
| Weight        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Semibold</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                  |

### Design

| Property    | Value                         |
| ----------- | ----------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code> |
| Height      | <code>32</code>               |
| Width       | <code>96</code>               |
| X           | <code>0</code>                |
| Y           | <code>0</code>                |
| ZIndex      | <code>1</code>                |

### Child & Parent Controls

| Property       | Value         |
| -------------- | ------------- |
| Parent Control | Container2\_1 |

## TextCanvas5\_1

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property | Value                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| -------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Align&#39;.End</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                                                                                                                                                                                      |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><pre><code>If(<br>    TabList1_1.Selected.Value = &quot;AUTHORED&quot;,&quot;Created On &quot; &amp; DateValue(galAuthoredPrompts.Selected.&#39;Created On&#39;) &amp; &quot; by &quot; &amp; galAuthoredPrompts.Selected.&#39;Created By&#39;.&#39;Full Name&#39;,<br>    &quot;Favorited On &quot; &amp; DateValue(galFavPrompts.Selected.&#39;Created On&#39;) )</code></pre><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property    | Value                                                                                                                                                                      |
| ----------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                              |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>46</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 60</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>360</code>                                                                                                                                                           |
| Y           | <code>8</code>                                                                                                                                                             |
| ZIndex      | <code>1</code>                                                                                                                                                             |

### Child & Parent Controls

| Property       | Value        |
| -------------- | ------------ |
| Parent Control | DataCard1\_1 |

## TextInputCanvas1\_1

| Property                                                                                          | Value                                          |
| ------------------------------------------------------------------------------------------------- | ---------------------------------------------- |
| ![PowerApps\_CoreControls\_TextInputCanvas](resources/PowerApps_CoreControls_TextInputCanvas.png) | Type: PowerApps\_CoreControls\_TextInputCanvas |

### Data

| Property        | Value                                                                                                                                                                                           |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Prompt&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                       |
| Mode            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextInputCanvas.Mode&#39;.Multiline</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Value           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Default</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                           |

### Design

| Property    | Value                                                                                                                                                                                     |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;">DisplayMode.Edit</td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>171</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                              |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 60</code><td style="background-color:#ffcccc; width:50%;">320</td></tr></table>               |
| X           | <code>30</code>                                                                                                                                                                           |
| Y           | <code>52</code>                                                                                                                                                                           |
| ZIndex      | <code>6</code>                                                                                                                                                                            |

### Child & Parent Controls

| Property       | Value                |
| -------------- | -------------------- |
| Parent Control | Prompt\_DataCard1\_1 |

## TextInputCanvas2\_1

| Property                                                                                          | Value                                          |
| ------------------------------------------------------------------------------------------------- | ---------------------------------------------- |
| ![PowerApps\_CoreControls\_TextInputCanvas](resources/PowerApps_CoreControls_TextInputCanvas.png) | Type: PowerApps\_CoreControls\_TextInputCanvas |

### Data

| Property        | Value                                                                                                                                                                           |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Prompt Title&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Value           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Default</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>           |

### Design

| Property    | Value                                                                                                                                                                                     |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;">DisplayMode.Edit</td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>36</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                               |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 60</code><td style="background-color:#ffcccc; width:50%;">320</td></tr></table>               |
| X           | <code>30</code>                                                                                                                                                                           |
| Y           | <code>53</code>                                                                                                                                                                           |
| ZIndex      | <code>5</code>                                                                                                                                                                            |

### Child & Parent Controls

| Property       | Value              |
| -------------- | ------------------ |
| Parent Control | Name\_DataCard1\_1 |

## TextInputCanvas3\_1

| Property                                                                                          | Value                                          |
| ------------------------------------------------------------------------------------------------- | ---------------------------------------------- |
| ![PowerApps\_CoreControls\_TextInputCanvas](resources/PowerApps_CoreControls_TextInputCanvas.png) | Type: PowerApps\_CoreControls\_TextInputCanvas |

### Data

| Property        | Value                                                                                                                                                                    |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Notes&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Value           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Default</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>    |

### Design

| Property    | Value                                                                                                                                                                                     |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;">DisplayMode.Edit</td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>63</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                               |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 60</code><td style="background-color:#ffcccc; width:50%;">320</td></tr></table>               |
| X           | <code>30</code>                                                                                                                                                                           |
| Y           | <code>49</code>                                                                                                                                                                           |
| ZIndex      | <code>6</code>                                                                                                                                                                            |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Parent Control | Notes\_DataCard1\_1 |

## Title3\_1

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![label](resources/label.png) | Type: label |

### Behavior

| Property | Value                                                                                                                                                                 |
| -------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Select(Parent)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property | Value                                                                                                                                                                      |
| -------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Live     | <code>Live.Off</code>                                                                                                                                                      |
| Role     | <code>TextRole.Default</code>                                                                                                                                              |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.Name</code><td style="background-color:#ffcccc; width:50%;">"Text"</td></tr></table> |

### Design

| Property      | Value                                                                                                                                                                                                                                   |
| ------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align         | <code>Align.Left</code>                                                                                                                                                                                                                 |
| BorderStyle   | <code>BorderStyle.Solid</code>                                                                                                                                                                                                          |
| DisplayMode   | <code>DisplayMode.Edit</code>                                                                                                                                                                                                           |
| Font          | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                                                                                                   |
| FontWeight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(ThisItem.IsSelected, FontWeight.Semibold, FontWeight.Normal)</code><td style="background-color:#ffcccc; width:50%;">FontWeight.Normal</td></tr></table> |
| Height        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Self.Size * 1.8</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                                                                |
| Overflow      | <code>Overflow.Hidden</code>                                                                                                                                                                                                            |
| PaddingBottom | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                                                               |
| PaddingLeft   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                                                               |
| PaddingRight  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                                                               |
| PaddingTop    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                                                               |
| Size          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;">13</td></tr></table>                                                                             |
| TabIndex      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>-1</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                               |
| VerticalAlign | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>VerticalAlign.Top</code><td style="background-color:#ffcccc; width:50%;">VerticalAlign.Middle</td></tr></table>                                            |
| Width         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.TemplateWidth - 173</code><td style="background-color:#ffcccc; width:50%;">150</td></tr></table>                                                    |
| X             | <code>80</code>                                                                                                                                                                                                                         |
| Y             | <code>(Parent.TemplateHeight - (Self.Size * 1.8)) / 2</code>                                                                                                                                                                            |
| ZIndex        | <code>2</code>                                                                                                                                                                                                                          |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table> |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(50, 49, 48, 1)</td></tr><tr><td style="background-color:#323130"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table> |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(56, 56, 56, 1)</td></tr><tr><td style="background-color:#383838"></td></tr></table>                                                                                                                                                                                                                                                                                         |
| DisabledColor       | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table>                                                                                                                                                                                                                                                                                      |
| DisabledFill        | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverColor          | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| HoverFill           | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |
| PressedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| PressedColor        | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| PressedFill         | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value              |
| -------------- | ------------------ |
| Parent Control | galAuthoredPrompts |

## Title3\_2

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![label](resources/label.png) | Type: label |

### Behavior

| Property | Value                                                                                                                                                                 |
| -------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Select(Parent)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property | Value                                                                                                                                                                             |
| -------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Live     | <code>Live.Off</code>                                                                                                                                                             |
| Role     | <code>TextRole.Default</code>                                                                                                                                                     |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.Prompt.Name</code><td style="background-color:#ffcccc; width:50%;">"Text"</td></tr></table> |

### Design

| Property      | Value                                                                                                                                                                                                                                   |
| ------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align         | <code>Align.Left</code>                                                                                                                                                                                                                 |
| BorderStyle   | <code>BorderStyle.Solid</code>                                                                                                                                                                                                          |
| DisplayMode   | <code>DisplayMode.Edit</code>                                                                                                                                                                                                           |
| Font          | <code>Font.&#39;Open Sans&#39;</code>                                                                                                                                                                                                   |
| FontWeight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(ThisItem.IsSelected, FontWeight.Semibold, FontWeight.Normal)</code><td style="background-color:#ffcccc; width:50%;">FontWeight.Normal</td></tr></table> |
| Height        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Self.Size * 1.8</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                                                                |
| Overflow      | <code>Overflow.Hidden</code>                                                                                                                                                                                                            |
| PaddingBottom | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                                                               |
| PaddingLeft   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                                                               |
| PaddingRight  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                                                               |
| PaddingTop    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                                                               |
| Size          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;">13</td></tr></table>                                                                             |
| TabIndex      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>-1</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                               |
| VerticalAlign | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>VerticalAlign.Top</code><td style="background-color:#ffcccc; width:50%;">VerticalAlign.Middle</td></tr></table>                                            |
| Width         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.TemplateWidth - 173</code><td style="background-color:#ffcccc; width:50%;">150</td></tr></table>                                                    |
| X             | <code>80</code>                                                                                                                                                                                                                         |
| Y             | <code>(Parent.TemplateHeight - (Self.Size * 1.8)) / 2</code>                                                                                                                                                                            |
| ZIndex        | <code>2</code>                                                                                                                                                                                                                          |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table> |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(50, 49, 48, 1)</td></tr><tr><td style="background-color:#323130"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table> |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(56, 56, 56, 1)</td></tr><tr><td style="background-color:#383838"></td></tr></table>                                                                                                                                                                                                                                                                                         |
| DisabledColor       | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table>                                                                                                                                                                                                                                                                                      |
| DisabledFill        | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverColor          | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| HoverFill           | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |
| PressedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| PressedColor        | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| PressedFill         | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value         |
| -------------- | ------------- |
| Parent Control | galFavPrompts |
