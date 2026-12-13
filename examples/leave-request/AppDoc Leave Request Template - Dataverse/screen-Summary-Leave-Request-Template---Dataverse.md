# Power App Documentation - Leave Request Template - Dataverse

| Property                   | Value                                                                               |
| -------------------------- | ----------------------------------------------------------------------------------- |
| App Name                   | Leave Request Template - Dataverse                                                  |
| App Logo                   | ![App Logo](resources/applogoSmall.png)                                             |
| Documentation generated at | Sunday, December 13, 2026 8:27 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |

- [Solution](../solution-LeaveRequestTemplateDataverse.md)
- [Overview](index-Leave-Request-Template---Dataverse.md)
- [App Details](appdetails-Leave-Request-Template---Dataverse.md)
- [Variables](variables-Leave-Request-Template---Dataverse.md)
- [DataSources](datasources-Leave-Request-Template---Dataverse.md)
- [Resources](resources-Leave-Request-Template---Dataverse.md)
- [Controls](controls-Leave-Request-Template---Dataverse.md)

## Summary

| Property                        | Value        |
| ------------------------------- | ------------ |
| ![screen](resources/screen.png) | Type: screen |

### Behavior

| Property  | Value                                                                                                                                                                                                                        |
| --------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnVisible | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>UpdateContext({varTab:{name:&quot;Request Leave&quot;,Screen:Type}});</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property        | Value                                                                                                                                                                      |
| --------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BackgroundImage | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;157503709&#39;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property            | Value                                                                                                                                                                                      |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Height              | <code>Max(App.Height, App.MinScreenHeight)</code>                                                                                                                                          |
| ImagePosition       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ImagePosition.Fill</code><td style="background-color:#ffcccc; width:50%;">ImagePosition.Fit</td></tr></table> |
| LoadingSpinner      | <code>LoadingSpinner.None</code>                                                                                                                                                           |
| LoadingSpinnerColor | <table border="0"><tr><td>RGBA(56, 96, 178, 1)</td></tr><tr><td style="background-color:#3860B2"></td></tr></table>                                                                        |
| Orientation         | <code>If(Self.Width &lt; Self.Height, Layout.Vertical, Layout.Horizontal)</code>                                                                                                           |
| Size                | <code>1 + CountRows(App.SizeBreakpoints) - CountIf(App.SizeBreakpoints, Value &gt;= Self.Width)</code>                                                                                     |
| Width               | <code>Max(App.Width, App.MinScreenWidth)</code>                                                                                                                                            |

### Color Properties

| Property | Value                                                                                                                                                                                                                                                                                                                                                                                              |
| -------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Fill     | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>White</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property      | Value               |
| ------------- | ------------------- |
| Child Control | ScreenContainer1\_2 |

## BottomContainer1\_2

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
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>500</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                        |
| X                    | <code>0</code>                                                                                                                                                                    |
| Y                    | <code>0</code>                                                                                                                                                                    |
| ZIndex               | <code>3</code>                                                                                                                                                                    |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value                |
| -------------- | -------------------- |
| Child Control  | SidebarContainer1\_2 |
| Child Control  | MainContainer1\_2    |
| Parent Control | ScreenContainer1\_2  |

## ButtonCanvas1\_4

| Property                                                                                    | Value                                       |
| ------------------------------------------------------------------------------------------- | ------------------------------------------- |
| ![PowerApps\_CoreControls\_ButtonCanvas](resources/PowerApps_CoreControls_ButtonCanvas.png) | Type: PowerApps\_CoreControls\_ButtonCanvas |

### Behavior

| Property | Value                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| -------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><pre><code>//Add the Request to the SP List<br>Patch(<br>    &#39;Leave Requests&#39;,<br>    {<br>        Title: curUser.FullName,<br>        From: First(DateRange).Date,<br>        To: Last(DateRange).Date,<br>        &#39;Leave Type&#39;: LookUp(&#39;Leave Types&#39;,Title = selectedType.Title),<br>        Days: Sum(<br>            DateRange,<br>            Hours<br>        ) / 8,<br>        Hours: Sum(<br>            DateRange,<br>            Hours<br>        ),<br>        Employee: LookUp(Users,&#39;Primary Email&#39; = curUser.Email),<br>        Manager: LookUp(Users,&#39;Primary Email&#39; = curUserMgr.mail),<br>        Detail: Concat(<br>            DateRange,<br>            Text(<br>                Date,<br>                &quot;mmmm dd yyyy&quot;<br>            ) &amp; &quot; - &quot; &amp; Hours &amp; &quot; hours&quot;,<br>            &quot;, &quot;<br>        )<br>    }<br>);<br>//Update Their Time Off Balance<br>Patch(<br>    &#39;Leave Balances&#39;,<br>    LookUp(<br>        &#39;Leave Balances&#39;,<br>        Employee.&#39;Primary Email&#39; = curUser.Email &amp;&amp; &#39;Leave Type&#39;.Title = selectedType.Title<br>    ),<br>    {<br>        Requested: LookUp(<br>            &#39;Leave Balances&#39;,<br>            Employee.&#39;Primary Email&#39; = curUser.Email &amp;&amp; &#39;Leave Type&#39;.Title = selectedType.Title<br>        ).Requested + Sum(<br>            DateRange,<br>            Hours<br>        )<br>    }<br>);<br>Navigate(<br>    SuccessScreen,<br>    ScreenTransition.Fade,<br>    {varMessage: &quot;Leave Request Submitted Successfully&quot;}<br>)<br>//If you want to skip approval process and automatically reduce balance uncomment this<br>//Patch(&#39;Leave Requests&#39;,LookUp(&#39;Leave Requests&#39;,Employee.&#39;Primary Email&#39;=curUserEmail&amp;&amp;TimeOffType.Value=selectedType.Title),{RequestedTimeOff:LookUp(&#39;Leave Requests&#39;,Employee.&#39;Primary Email&#39;=curUserEmail&amp;&amp;TimeOffType.Value=selectedType.Title).RequestedTimeOff+daysRequested});</code></pre><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property         | Value                                                                                                                                                                     |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Submit&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| BasePaletteColor |                                                                                                                                                                           |
| FontColor        |                                                                                                                                                                           |
| Text             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Submit&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property    | Value                                                                                                                                                                                                                                                          |
| ----------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(TextCanvas4_3.Text - daysRequested*8 &lt; 0, DisplayMode.Disabled, DisplayMode.Edit)</code><td style="background-color:#ffcccc; width:50%;">DisplayMode.Edit</td></tr></table> |
| Height      | <code>32</code>                                                                                                                                                                                                                                                |
| Width       | <code>96</code>                                                                                                                                                                                                                                                |
| X           | <code>1200</code>                                                                                                                                                                                                                                              |
| Y           | <code>20</code>                                                                                                                                                                                                                                                |
| ZIndex      | <code>2</code>                                                                                                                                                                                                                                                 |

### Child & Parent Controls

| Property       | Value       |
| -------------- | ----------- |
| Parent Control | Container11 |

## ButtonCanvas1\_9

| Property                                                                                    | Value                                       |
| ------------------------------------------------------------------------------------------- | ------------------------------------------- |
| ![PowerApps\_CoreControls\_ButtonCanvas](resources/PowerApps_CoreControls_ButtonCanvas.png) | Type: PowerApps\_CoreControls\_ButtonCanvas |

### Behavior

| Property | Value                                                                                                                                                                          |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Clear(DateRange);Back()</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property         | Value                                                                                                                                                                                              |
| ---------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Cancel&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| Appearance       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;ButtonCanvas.Appearance&#39;.Secondary</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| BasePaletteColor |                                                                                                                                                                                                    |
| FontColor        |                                                                                                                                                                                                    |
| Text             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Cancel&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |

### Design

| Property    | Value                         |
| ----------- | ----------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code> |
| Height      | <code>32</code>               |
| Width       | <code>96</code>               |
| X           | <code>969</code>              |
| Y           | <code>19</code>               |
| ZIndex      | <code>1</code>                |

### Child & Parent Controls

| Property       | Value       |
| -------------- | ----------- |
| Parent Control | Container11 |

## Container10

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
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>    |
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutDirection.Horizontal</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Auto</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>            |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                      |
| PaddingLeft          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>500</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                        |
| X                    | <code>0</code>                                                                                                                                                                    |
| Y                    | <code>0</code>                                                                                                                                                                    |
| ZIndex               | <code>3</code>                                                                                                                                                                    |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value             |
| -------------- | ----------------- |
| Child Control  | TextCanvas1\_2    |
| Parent Control | MainContainer1\_2 |

## Container11

| Property                                                                  | Value                             |
| ------------------------------------------------------------------------- | --------------------------------- |
| ![verticalAutoLayoutContainer](resources/verticalAutoLayoutContainer.png) | Type: verticalAutoLayoutContainer |

### Design

| Property             | Value                                                                                                                                                                             |
| -------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>          |
| ChildTabPriority     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                       |
| DisplayMode          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>           |
| DropShadow           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DropShadow.None</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>            |
| Height               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>200</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                        |
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>    |
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutDirection.Horizontal</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>15</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.End</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>   |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Auto</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>            |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                      |
| PaddingRight         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>20</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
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

| Property       | Value             |
| -------------- | ----------------- |
| Child Control  | ButtonCanvas1\_9  |
| Child Control  | ButtonCanvas1\_4  |
| Parent Control | MainContainer1\_2 |

## Container5

| Property                                                      | Value                       |
| ------------------------------------------------------------- | --------------------------- |
| ![manualLayoutContainer](resources/manualLayoutContainer.png) | Type: manualLayoutContainer |

### Design

| Property             | Value                                                                                                                                                                             |
| -------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>          |
| DisplayMode          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>           |
| DropShadow           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DropShadow.Regular</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>         |
| Height               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Height - 30</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>         |
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutDirection.Horizontal</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Manual</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>          |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                      |
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width/3</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>             |
| X                    | <code>0</code>                                                                                                                                                                    |
| Y                    | <code>0</code>                                                                                                                                                                    |
| ZIndex               | <code>1</code>                                                                                                                                                                    |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <code>App.Theme.Colors.Lighter80</code>                                                                                                                                                                                                                                                                                              |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Child Control  | TextCanvas4    |
| Child Control  | TextCanvas4\_1 |
| Parent Control | Container6     |

## Container6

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
| Height               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>198</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                        |
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutDirection.Horizontal</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>15</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Auto</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>            |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                      |
| PaddingTop           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>20</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>500</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                        |
| X                    | <code>40</code>                                                                                                                                                                   |
| Y                    | <code>0</code>                                                                                                                                                                    |
| ZIndex               | <code>1</code>                                                                                                                                                                    |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value             |
| -------------- | ----------------- |
| Child Control  | Container5        |
| Child Control  | Container7        |
| Child Control  | Container8        |
| Parent Control | MainContainer1\_2 |

## Container7

| Property                                                      | Value                       |
| ------------------------------------------------------------- | --------------------------- |
| ![manualLayoutContainer](resources/manualLayoutContainer.png) | Type: manualLayoutContainer |

### Design

| Property             | Value                                                                                                                                                                             |
| -------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>          |
| DisplayMode          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>           |
| DropShadow           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DropShadow.Regular</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>         |
| Height               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Container5.Height</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>          |
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutDirection.Horizontal</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Manual</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>          |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                      |
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width/3</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>             |
| X                    | <code>0</code>                                                                                                                                                                    |
| Y                    | <code>0</code>                                                                                                                                                                    |
| ZIndex               | <code>3</code>                                                                                                                                                                    |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <code>Container5.Fill</code>                                                                                                                                                                                                                                                                                                         |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Child Control  | TextCanvas4\_2 |
| Child Control  | TextCanvas4\_3 |
| Parent Control | Container6     |

## Container8

| Property                                                      | Value                       |
| ------------------------------------------------------------- | --------------------------- |
| ![manualLayoutContainer](resources/manualLayoutContainer.png) | Type: manualLayoutContainer |

### Design

| Property             | Value                                                                                                                                                                             |
| -------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>          |
| DisplayMode          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>           |
| DropShadow           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DropShadow.Regular</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>         |
| Height               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Container5.Height</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>          |
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutDirection.Horizontal</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Manual</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>          |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                      |
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width/3</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>             |
| X                    | <code>0</code>                                                                                                                                                                    |
| Y                    | <code>0</code>                                                                                                                                                                    |
| ZIndex               | <code>4</code>                                                                                                                                                                    |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <code>Container5.Fill</code>                                                                                                                                                                                                                                                                                                         |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Child Control  | TextCanvas4\_4 |
| Child Control  | TextCanvas4\_5 |
| Parent Control | Container6     |

## Container9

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
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutDirection.Vertical</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>   |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Auto</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>            |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                      |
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

| Property       | Value             |
| -------------- | ----------------- |
| Child Control  | galleryDays\_1    |
| Parent Control | MainContainer1\_2 |

## galleryDays\_1

| Property                          | Value         |
| --------------------------------- | ------------- |
| ![gallery](resources/gallery.png) | Type: gallery |

### Data

| Property        | Value                                                                                                                                                                                                      |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Gallery Time Off Days Requested Summary&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| ContentLanguage | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                        |
| Items           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DateRange</code><td style="background-color:#ffcccc; width:50%;">CustomGallerySample</td></tr></table>                        |
| WrapCount       | <code>1</code>                                                                                                                                                                                             |

### Design

| Property               | Value                                                                                                                                                                               |
| ---------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                                                      |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                                       |
| FocusedBorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                            |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>401</code><td style="background-color:#ffcccc; width:50%;">575</td></tr></table>                       |
| Layout                 | <code>Layout.Vertical</code>                                                                                                                                                        |
| LoadingSpinner         | <code>LoadingSpinner.None</code>                                                                                                                                                    |
| LoadingSpinnerColor    | <code>Self.BorderColor</code>                                                                                                                                                       |
| MaxTemplateSize        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>5000</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| ShowScrollbar          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| TabIndex               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>15</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                           |
| TemplatePadding        | <code>0</code>                                                                                                                                                                      |
| TemplateSize           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>85</code><td style="background-color:#ffcccc; width:50%;">Min(160, Self.Height - 60)</td></tr></table> |
| Transition             | <code>Transition.None</code>                                                                                                                                                        |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>1013</code><td style="background-color:#ffcccc; width:50%;">640</td></tr></table>                      |
| X                      | <code>24</code>                                                                                                                                                                     |
| Y                      | <code>4</code>                                                                                                                                                                      |
| ZIndex                 | <code>1</code>                                                                                                                                                                      |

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
| Child Control  | galleryTemplate9\_1 |
| Child Control  | TextCanvas1         |
| Child Control  | NextArrow5\_1       |
| Child Control  | TextCanvas1\_3      |
| Child Control  | TextInputCanvas1    |
| Child Control  | TextCanvas1\_1      |
| Child Control  | Separator7\_1       |
| Parent Control | Container9          |

## galleryTemplate9\_1

| Property                                          | Value                 |
| ------------------------------------------------- | --------------------- |
| ![galleryTemplate](resources/galleryTemplate.png) | Type: galleryTemplate |

### Design

| Property     | Value                                                                                                                                                                                                                                                                                                                                |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| TemplateFill | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Parent Control | galleryDays\_1 |

## Header1\_11

| Property                        | Value        |
| ------------------------------- | ------------ |
| ![Header](resources/Header.png) | Type: Header |

### Behavior

| Property     | Value              |
| ------------ | ------------------ |
| OnSelectLogo | <code>false</code> |

### Data

| Property         | Value                                                                                                                                                                                                |
| ---------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BasePaletteColor |                                                                                                                                                                                                      |
| FontColor        |                                                                                                                                                                                                      |
| Logo             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>stickeromgunicorn</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                             |
| Title            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Confirmation&quot;</code><td style="background-color:#ffcccc; width:50%;">App.ActiveScreen.Name</td></tr></table> |
| TitleFontSize    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>26</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                            |
| UserEmail        | <code>User().Email</code>                                                                                                                                                                            |
| UserImage        | <code>User().Image</code>                                                                                                                                                                            |
| UserName         | <code>User().FullName</code>                                                                                                                                                                         |

### Design

| Property    | Value                         |
| ----------- | ----------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code> |
| Height      | <code>75</code>               |
| Width       | <code>Parent.Width</code>     |
| X           | <code>0</code>                |
| Y           | <code>0</code>                |
| ZIndex      | <code>1</code>                |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Parent Control | HeaderContainer1\_2 |

## HeaderContainer1\_2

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
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                       |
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
| Child Control  | Header1\_11         |
| Parent Control | ScreenContainer1\_2 |

## MainContainer1\_2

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
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>    |
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutDirection.Vertical</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>   |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Auto</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>            |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Scroll</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>      |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                      |
| PaddingLeft          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>20</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| PaddingRight         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>20</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| RadiusBottomLeft     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| RadiusBottomRight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| RadiusTopLeft        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| RadiusTopRight       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>500</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                        |
| X                    | <code>0</code>                                                                                                                                                                    |
| Y                    | <code>0</code>                                                                                                                                                                    |
| ZIndex               | <code>5</code>                                                                                                                                                                    |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                      |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Child Control  | Container6          |
| Child Control  | Container10         |
| Child Control  | Container9          |
| Child Control  | Container11         |
| Parent Control | BottomContainer1\_2 |

## name1\_6

| Property                                    | Value              |
| ------------------------------------------- | ------------------ |
| ![pcfDataField](resources/pcfDataField.png) | Type: pcfDataField |

### Data

| Property         | Value                                                                                                                                                                            |
| ---------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FieldDisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;name&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>          |
| FieldName        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;name&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>          |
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
| ZIndex   | <code>5</code>                                                                                                                                             |

### Child & Parent Controls

| Property       | Value       |
| -------------- | ----------- |
| Parent Control | TabList1\_6 |

## NextArrow5\_1

| Property                    | Value      |
| --------------------------- | ---------- |
| ![icon](resources/icon.png) | Type: icon |

### Behavior

| Property | Value                                                                                                                                                                                            |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Select(Parent);Remove(DateRange,ThisItem)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property        | Value                                                                                                                                                                          |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Self.Tooltip</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>            |
| ContentLanguage | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>            |
| Tooltip         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Delete item&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                    |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderStyle            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| BorderThickness        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| DisplayMode            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| FocusedBorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>2</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>45</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| Icon                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Icon.Trash</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| PaddingBottom          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| PaddingLeft            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| PaddingRight           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| PaddingTop             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| TabIndex               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>20</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>45</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X                      | <code>403</code>                                                                                                                                                         |
| Y                      | <code>15</code>                                                                                                                                                          |
| ZIndex                 | <code>3</code>                                                                                                                                                           |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |
| Color               | <code>App.Theme.Colors.Darker20</code>                                                                                                                                                                                                                                                                                                     |
| DisabledBorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| DisabledColor       | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(244, 244, 244, 1)</td></tr><tr><td style="background-color:#F4F4F4"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| DisabledFill        | <code>NextArrow5_1.Fill</code>                                                                                                                                                                                                                                                                                                             |
| Fill                | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <code>ColorFade(NextArrow5_1.BorderColor, 20%)</code>                                                                                                                                                                                                                                                                                      |
| HoverColor          | <code>ColorFade(NextArrow5_1.Color, 20%)</code>                                                                                                                                                                                                                                                                                            |
| HoverFill           | <code>NextArrow5_1.Fill</code>                                                                                                                                                                                                                                                                                                             |
| PressedBorderColor  | <code>ColorFade(NextArrow5_1.BorderColor, -20%)</code>                                                                                                                                                                                                                                                                                     |
| PressedColor        | <code>ColorFade(NextArrow5_1.Color, -20%)</code>                                                                                                                                                                                                                                                                                           |
| PressedFill         | <code>NextArrow5_1.Fill</code>                                                                                                                                                                                                                                                                                                             |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Parent Control | galleryDays\_1 |

## ScreenContainer1\_2

| Property                                                                  | Value                             |
| ------------------------------------------------------------------------- | --------------------------------- |
| ![verticalAutoLayoutContainer](resources/verticalAutoLayoutContainer.png) | Type: verticalAutoLayoutContainer |

### Design

| Property             | Value                                                                                                                                                                             |
| -------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>          |
| ChildTabPriority     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                       |
| DisplayMode          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>           |
| DropShadow           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DropShadow.None</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>            |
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
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>               |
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
| Child Control  | HeaderContainer1\_2 |
| Child Control  | BottomContainer1\_2 |
| Parent Control | Summary             |

## Separator7\_1

| Property                              | Value           |
| ------------------------------------- | --------------- |
| ![rectangle](resources/rectangle.png) | Type: rectangle |

### Behavior

| Property | Value                                                                                                                                                                 |
| -------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Select(Parent)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property        | Value                                                                                                                                                               |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| ContentLanguage | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property        | Value                                                                                                                                                                       |
| --------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>    |
| BorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                    |
| DisplayMode     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| Height          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>1</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                    |
| Width           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.TemplateWidth</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| X               | <code>0</code>                                                                                                                                                              |
| Y               | <code>Parent.TemplateHeight - 1</code>                                                                                                                                      |
| ZIndex          | <code>4</code>                                                                                                                                                              |

### Color Properties

| Property           | Value                                                                                                                                                                                                                                                                                                                                   |
| ------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| DisabledFill       | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                  |
| Fill               | <code>App.Theme.Colors.Darker10</code>                                                                                                                                                                                                                                                                                                  |
| FocusedBorderColor | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                           |
| HoverFill          | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                  |
| PressedFill        | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                  |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Parent Control | galleryDays\_1 |

## SidebarContainer1\_2

| Property                                                                  | Value                             |
| ------------------------------------------------------------------------- | --------------------------------- |
| ![verticalAutoLayoutContainer](resources/verticalAutoLayoutContainer.png) | Type: verticalAutoLayoutContainer |

### Design

| Property             | Value                                                                                                                                                                                                       |
| -------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                    |
| ChildTabPriority     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                 |
| DisplayMode          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                     |
| DropShadow           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DropShadow.Light</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                     |
| Height               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(Summary.Size = ScreenSize.Small,80,Parent.Height)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                               |
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutDirection.Vertical</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                             |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                    |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                           |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Auto</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                      |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                  |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                  |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                |
| PaddingLeft          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>20</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                   |
| PaddingTop           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>5</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                    |
| RadiusBottomLeft     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                    |
| RadiusBottomRight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                    |
| RadiusTopLeft        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                    |
| RadiusTopRight       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                    |
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>500</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                  |
| X                    | <code>0</code>                                                                                                                                                                                              |
| Y                    | <code>0</code>                                                                                                                                                                                              |
| ZIndex               | <code>4</code>                                                                                                                                                                                              |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                      |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Child Control  | TabList1\_6         |
| Parent Control | BottomContainer1\_2 |

## TabList1\_6

| Property                                                                          | Value                                  |
| --------------------------------------------------------------------------------- | -------------------------------------- |
| ![PowerApps\_CoreControls\_TabList](resources/PowerApps_CoreControls_TabList.png) | Type: PowerApps\_CoreControls\_TabList |

### Behavior

| Property | Value                                                                                                                                                                                                                              |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>UpdateContext({varTab: Self.Selected});Navigate(TabList1_6.Selected.Screen)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property             | Value                                                                                                                                                                                                                                                                    |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| AccessibleLabel      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Navigation Menu&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                       |
| Alignment            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(Summary.Size = ScreenSize.Small, &#39;TabList.Alignment&#39;.Horizontal ,&#39;TabList.Alignment&#39;.Vertical)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| DefaultSelectedItems | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>varTab</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                            |
| FontColor            |                                                                                                                                                                                                                                                                          |
| FontSize             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                 |
| Items                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>tabListItems</code><td style="background-color:#ffcccc; width:50%;">["Item 1", "Item 2", "Item 3"]</td></tr></table>                                                                        |

### Design

| Property    | Value                                                                                                                                                                       |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                               |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Height - 20</code><td style="background-color:#ffcccc; width:50%;">55</td></tr></table> |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 40</code><td style="background-color:#ffcccc; width:50%;">280</td></tr></table> |
| X           | <code>18</code>                                                                                                                                                             |
| Y           | <code>123</code>                                                                                                                                                            |
| ZIndex      | <code>2</code>                                                                                                                                                              |

### Child & Parent Controls

| Property       | Value                |
| -------------- | -------------------- |
| Child Control  | name1\_6             |
| Parent Control | SidebarContainer1\_2 |

## TextCanvas1

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                              |
| --------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FontColor |                                                                                                                                                                                                    |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Text(ThisItem.Date,DateTimeFormat.LongDate)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property    | Value                                                                                                                                                        |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>36</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>  |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>203</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>15</code>                                                                                                                                              |
| Y           | <code>12</code>                                                                                                                                              |
| ZIndex      | <code>8</code>                                                                                                                                               |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Parent Control | galleryDays\_1 |

## TextCanvas1\_1

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                |
| --------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FontColor |                                                                                                                                                                      |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.Type</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property    | Value                                                                                                                                                        |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>36</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>  |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>203</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>15</code>                                                                                                                                              |
| Y           | <code>40</code>                                                                                                                                              |
| ZIndex      | <code>9</code>                                                                                                                                               |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Parent Control | galleryDays\_1 |

## TextCanvas1\_2

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                       |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FontColor |                                                                                                                                                                                             |
| Size      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>18</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                   |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Summary&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                  |
| Weight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Semibold</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property    | Value                                                                                                                                                                      |
| ----------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                              |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>36</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 40</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>15</code>                                                                                                                                                            |
| Y           | <code>12</code>                                                                                                                                                            |
| ZIndex      | <code>1</code>                                                                                                                                                             |

### Child & Parent Controls

| Property       | Value       |
| -------------- | ----------- |
| Parent Control | Container10 |

## TextCanvas1\_3

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                  |
| --------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FontColor |                                                                                                                                                                        |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;HRS&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property    | Value                                                                                                                                                       |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                               |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>36</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table> |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>67</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>336</code>                                                                                                                                            |
| Y           | <code>19</code>                                                                                                                                             |
| ZIndex      | <code>10</code>                                                                                                                                             |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Parent Control | galleryDays\_1 |

## TextCanvas4

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                    |
| --------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Align&#39;.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| FontColor |                                                                                                                                                                                          |
| Size      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>18</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Requested Hours&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>       |
| Weight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Bold</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |

### Design

| Property    | Value                                                                                                                                                                 |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                         |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>           |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>0</code>                                                                                                                                                        |
| Y           | <code>15</code>                                                                                                                                                       |
| ZIndex      | <code>3</code>                                                                                                                                                        |

### Child & Parent Controls

| Property       | Value      |
| -------------- | ---------- |
| Parent Control | Container5 |

## TextCanvas4\_1

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                                                                                                   |
| --------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Align&#39;.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                |
| FontColor |                                                                                                                                                                                                                                                                         |
| Size      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>18</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                               |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Sum(DateRange,Hours) &amp; &quot; (&quot; &amp; Sum(DateRange,Hours)/8 &amp;&quot; days)&quot;  //hoursRequested</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property    | Value                                                                                                                                                                 |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                         |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>           |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>0</code>                                                                                                                                                        |
| Y           | <code>TextCanvas4.Y + TextCanvas4.Height + 10</code>                                                                                                                  |
| ZIndex      | <code>4</code>                                                                                                                                                        |

### Child & Parent Controls

| Property       | Value      |
| -------------- | ---------- |
| Parent Control | Container5 |

## TextCanvas4\_2

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                    |
| --------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Align&#39;.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| FontColor |                                                                                                                                                                                          |
| Size      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>18</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Available Hours&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>       |
| Weight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Bold</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |

### Design

| Property    | Value                                                                                                                                                                 |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                         |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>           |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>0</code>                                                                                                                                                        |
| Y           | <code>TextCanvas4.Y</code>                                                                                                                                            |
| ZIndex      | <code>3</code>                                                                                                                                                        |

### Child & Parent Controls

| Property       | Value      |
| -------------- | ---------- |
| Parent Control | Container7 |

## TextCanvas4\_3

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                    |
| --------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Align&#39;.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| FontColor |                                                                                                                                                                                          |
| Size      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>18</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>hoursAvailable</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                    |

### Design

| Property    | Value                                                                                                                                                                 |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                         |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>           |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>0</code>                                                                                                                                                        |
| Y           | <code>TextCanvas4_1.Y</code>                                                                                                                                          |
| ZIndex      | <code>4</code>                                                                                                                                                        |

### Child & Parent Controls

| Property       | Value      |
| -------------- | ---------- |
| Parent Control | Container7 |

## TextCanvas4\_4

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                    |
| --------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Align&#39;.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| FontColor |                                                                                                                                                                                          |
| Size      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>18</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;New Balance (Hours)&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>   |
| Weight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Bold</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |

### Design

| Property    | Value                                                                                                                                                                 |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                         |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>           |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>0</code>                                                                                                                                                        |
| Y           | <code>TextCanvas4.Y</code>                                                                                                                                            |
| ZIndex      | <code>3</code>                                                                                                                                                        |

### Child & Parent Controls

| Property       | Value      |
| -------------- | ---------- |
| Parent Control | Container8 |

## TextCanvas4\_5

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                        |
| --------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Align&#39;.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| FontColor |                                                                                                                                                                                              |
| Size      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>18</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                    |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>hoursAvailable - Sum(DateRange,Hours)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property    | Value                                                                                                                                                                 |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                         |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>           |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>0</code>                                                                                                                                                        |
| Y           | <code>TextCanvas4_1.Y</code>                                                                                                                                          |
| ZIndex      | <code>4</code>                                                                                                                                                        |

### Child & Parent Controls

| Property       | Value      |
| -------------- | ---------- |
| Parent Control | Container8 |

## TextInputCanvas1

| Property                                                                                          | Value                                          |
| ------------------------------------------------------------------------------------------------- | ---------------------------------------------- |
| ![PowerApps\_CoreControls\_TextInputCanvas](resources/PowerApps_CoreControls_TextInputCanvas.png) | Type: PowerApps\_CoreControls\_TextInputCanvas |

### Behavior

| Property | Value                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| -------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnChange | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><pre><code>UpdateIf(<br>    DateRange,<br>    Date = ThisItem.Date,<br>    {Hours: TextInputCanvas1.Value}<br>);<br>Set(<br>    hoursRequested,<br>    Sum(<br>        DateRange,<br>        Hours<br>    )<br>);<br>Set(<br>    daysRequested,<br>    Sum(<br>        DateRange,<br>        Hours<br>    ) / 8<br>)</code></pre><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property         | Value                                                                                                                                                                                         |
| ---------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Hours&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                      |
| Align            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextInputCanvas.Align&#39;.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| BasePaletteColor |                                                                                                                                                                                               |
| FontColor        |                                                                                                                                                                                               |
| FontSize         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>18</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                     |
| Value            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.Hours</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |

### Design

| Property    | Value                                                                                                                                                        |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                |
| Height      | <code>32</code>                                                                                                                                              |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>50</code><td style="background-color:#ffcccc; width:50%;">320</td></tr></table> |
| X           | <code>280</code>                                                                                                                                             |
| Y           | <code>22</code>                                                                                                                                              |
| ZIndex      | <code>7</code>                                                                                                                                               |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Parent Control | galleryDays\_1 |
