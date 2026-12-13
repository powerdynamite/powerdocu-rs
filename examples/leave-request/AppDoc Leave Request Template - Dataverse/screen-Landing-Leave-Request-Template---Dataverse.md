# Power App Documentation - Leave Request Template - Dataverse

| Property                   | Value                                                                               |
| -------------------------- | ----------------------------------------------------------------------------------- |
| App Name                   | Leave Request Template - Dataverse                                                  |
| App Logo                   | ![App Logo](resources/applogoSmall.png)                                             |
| Documentation generated at | Sunday, December 13, 2026 9:03 PM with PowerDocu version 3.0.1 (powerdocu-rs 0.5.0) |

- [Solution](../solution-LeaveRequestTemplateDataverse.md)
- [Overview](index-Leave-Request-Template---Dataverse.md)
- [App Details](appdetails-Leave-Request-Template---Dataverse.md)
- [Variables](variables-Leave-Request-Template---Dataverse.md)
- [DataSources](datasources-Leave-Request-Template---Dataverse.md)
- [Resources](resources-Leave-Request-Template---Dataverse.md)
- [Controls](controls-Leave-Request-Template---Dataverse.md)

## Landing

| Property                        | Value        |
| ------------------------------- | ------------ |
| ![screen](resources/screen.png) | Type: screen |

### Behavior

| Property  | Value                                                                                                                                                                                                                              |
| --------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnHidden  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>UpdateContext({varSelectedTab:{name:&quot;Dashboard&quot;,Screen:Landing}})</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| OnVisible | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>UpdateContext({varTab:{name:&quot;Dashboard&quot;,Screen:Landing}})</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>         |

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

| Property      | Value            |
| ------------- | ---------------- |
| Child Control | ScreenContainer1 |

## BadgeCanvas1

| Property                                                                                  | Value                                      |
| ----------------------------------------------------------------------------------------- | ------------------------------------------ |
| ![PowerApps\_CoreControls\_BadgeCanvas](resources/PowerApps_CoreControls_BadgeCanvas.png) | Type: PowerApps\_CoreControls\_BadgeCanvas |

### Data

| Property         | Value                                                                                                                                                                                                                                                                                                                                                         |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Team Member Initials&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                       |
| BasePaletteColor |                                                                                                                                                                                                                                                                                                                                                               |
| Content          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><pre><code>Left(ThisItem.Employee.&#39;Full Name&#39;, 1) &amp;<br>Mid(<br>    ThisItem.Employee.&#39;Full Name&#39;,<br>    Find(&quot; &quot;, ThisItem.Employee.&#39;Full Name&#39;) + 1,<br>    1)</code></pre><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| FontColor        |                                                                                                                                                                                                                                                                                                                                                               |

### Design

| Property    | Value                         |
| ----------- | ----------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code> |
| Height      | <code>32</code>               |
| Width       | <code>32</code>               |
| X           | <code>14</code>               |
| Y           | <code>14</code>               |
| ZIndex      | <code>8</code>                |

### Child & Parent Controls

| Property       | Value       |
| -------------- | ----------- |
| Parent Control | Gallery2\_1 |

## BadgeCanvas1\_1

| Property                                                                                  | Value                                      |
| ----------------------------------------------------------------------------------------- | ------------------------------------------ |
| ![PowerApps\_CoreControls\_BadgeCanvas](resources/PowerApps_CoreControls_BadgeCanvas.png) | Type: PowerApps\_CoreControls\_BadgeCanvas |

### Data

| Property         | Value                                                                                                                                                                                                                                                             |
| ---------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Date&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                           |
| BasePaletteColor |                                                                                                                                                                                                                                                                   |
| Content          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><pre><code>Day(ThisItem.Date) &amp; Char(13) &amp; Text(<br>    ThisItem.Date,<br>    &quot;mmm&quot;<br>)</code></pre><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| FontColor        |                                                                                                                                                                                                                                                                   |
| Shape            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;BadgeCanvas.Shape&#39;.Rounded</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                        |
| ThemeColor       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;BadgeCanvas.ThemeColor&#39;.Brand</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                     |

### Design

| Property    | Value                                                                                                                                                       |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                               |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>40</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table> |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>55</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table> |
| X           | <code>18</code>                                                                                                                                             |
| Y           | <code>14</code>                                                                                                                                             |
| ZIndex      | <code>8</code>                                                                                                                                              |

### Child & Parent Controls

| Property       | Value    |
| -------------- | -------- |
| Parent Control | Gallery2 |

## BottomContainer1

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
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Auto</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>            |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Scroll</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>      |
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

| Property       | Value             |
| -------------- | ----------------- |
| Child Control  | SidebarContainer1 |
| Child Control  | MainContainer1    |
| Parent Control | ScreenContainer1  |

## Container1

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
| Height               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>280</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                        |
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
| ZIndex               | <code>1</code>                                                                                                                                                                    |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Child Control  | Gallery1       |
| Parent Control | MainContainer1 |

## Container12

| Property                                                                  | Value                             |
| ------------------------------------------------------------------------- | --------------------------------- |
| ![verticalAutoLayoutContainer](resources/verticalAutoLayoutContainer.png) | Type: verticalAutoLayoutContainer |

### Design

| Property             | Value                                                                                                                                                                                                                                           |
| -------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                        |
| ChildTabPriority     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                     |
| DisplayMode          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                         |
| DropShadow           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DropShadow.None</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                          |
| Height               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>200</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                      |
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                   |
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(Landing.Size = ScreenSize.Small,LayoutDirection.Vertical, LayoutDirection.Horizontal)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                       |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                               |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Auto</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                          |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                      |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                      |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                    |
| PaddingBottom        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>20</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                       |
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>500</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                      |
| X                    | <code>0</code>                                                                                                                                                                                                                                  |
| Y                    | <code>0</code>                                                                                                                                                                                                                                  |
| ZIndex               | <code>3</code>                                                                                                                                                                                                                                  |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Child Control  | Container13    |
| Child Control  | Container14    |
| Child Control  | Container13\_1 |
| Parent Control | MainContainer1 |

## Container13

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
| PaddingBottom        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| PaddingLeft          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| PaddingRight         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| PaddingTop           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| RadiusBottomLeft     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| RadiusBottomRight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| RadiusTopLeft        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| RadiusTopRight       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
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

| Property       | Value       |
| -------------- | ----------- |
| Child Control  | Container3  |
| Child Control  | Gallery2    |
| Parent Control | Container12 |

## Container13\_1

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
| PaddingBottom        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| PaddingLeft          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| PaddingRight         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| PaddingTop           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| RadiusBottomLeft     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| RadiusBottomRight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| RadiusTopLeft        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| RadiusTopRight       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>500</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                        |
| X                    | <code>0</code>                                                                                                                                                                    |
| Y                    | <code>0</code>                                                                                                                                                                    |
| ZIndex               | <code>3</code>                                                                                                                                                                    |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                      |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Child Control  | TextCanvas2\_9 |
| Child Control  | Gallery2\_2    |
| Child Control  | TextCanvas7\_1 |
| Parent Control | Container12    |

## Container14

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
| PaddingBottom        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| PaddingLeft          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| PaddingRight         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| PaddingTop           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| RadiusBottomLeft     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| RadiusBottomRight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| RadiusTopLeft        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| RadiusTopRight       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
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

| Property       | Value          |
| -------------- | -------------- |
| Child Control  | TextCanvas2\_1 |
| Child Control  | TextCanvas7    |
| Child Control  | Gallery2\_1    |
| Parent Control | Container12    |

## Container3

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
| Height               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>    |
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
| ZIndex               | <code>1</code>                                                                                                                                                                    |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value       |
| -------------- | ----------- |
| Child Control  | TextCanvas2 |
| Child Control  | Icon1       |
| Parent Control | Container13 |

## Container4

| Property                                                      | Value                       |
| ------------------------------------------------------------- | --------------------------- |
| ![manualLayoutContainer](resources/manualLayoutContainer.png) | Type: manualLayoutContainer |

### Design

| Property             | Value                                                                                                                                                                             |
| -------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>          |
| DisplayMode          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>           |
| DropShadow           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DropShadow.Regular</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>         |
| Height               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>251</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                        |
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutDirection.Horizontal</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Manual</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>          |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                      |
| RadiusBottomLeft     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>15</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| RadiusBottomRight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>15</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| RadiusTopLeft        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>15</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| RadiusTopRight       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>15</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>203</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                        |
| X                    | <code>0</code>                                                                                                                                                                    |
| Y                    | <code>0</code>                                                                                                                                                                    |
| ZIndex               | <code>1</code>                                                                                                                                                                    |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                      |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value    |
| -------------- | -------- |
| Parent Control | Gallery1 |

## Gallery1

| Property                          | Value         |
| --------------------------------- | ------------- |
| ![gallery](resources/gallery.png) | Type: gallery |

### Data

| Property        | Value                                                                                                                                                                                                                                                       |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Leave Remaining Gallery&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                  |
| Items           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Filter(&#39;Leave Balances&#39;,Employee.&#39;Primary Email&#39; = curUser.Email)</code><td style="background-color:#ffcccc; width:50%;">CustomGallerySample</td></tr></table> |
| WrapCount       | <code>1</code>                                                                                                                                                                                                                                              |

### Design

| Property            | Value                                                                                                                                                                                                       |
| ------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle         | <code>BorderStyle.Solid</code>                                                                                                                                                                              |
| DelayItemLoading    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                 |
| DisplayMode         | <code>DisplayMode.Edit</code>                                                                                                                                                                               |
| Height              | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>270</code><td style="background-color:#ffcccc; width:50%;">575</td></tr></table>                                               |
| Layout              | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Layout.Horizontal</code><td style="background-color:#ffcccc; width:50%;">Layout.Vertical</td></tr></table>                     |
| LoadingSpinner      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LoadingSpinner.Data</code><td style="background-color:#ffcccc; width:50%;">LoadingSpinner.None</td></tr></table>               |
| LoadingSpinnerColor | <code>Self.BorderColor</code>                                                                                                                                                                               |
| ShowNavigation      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                 |
| ShowScrollbar       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                |
| TabIndex            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                    |
| TemplatePadding     | <code>0</code>                                                                                                                                                                                              |
| TemplateSize        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Min(225, Self.Height - 60)</code><td style="background-color:#ffcccc; width:50%;">Min(160, Self.Height - 60)</td></tr></table> |
| Transition          | <code>Transition.None</code>                                                                                                                                                                                |
| Width               | <code>640</code>                                                                                                                                                                                            |
| X                   | <code>0</code>                                                                                                                                                                                              |
| Y                   | <code>0</code>                                                                                                                                                                                              |
| ZIndex              | <code>1</code>                                                                                                                                                                                              |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table> |
| DisabledBorderColor | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| DisabledFill        | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                            |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| HoverFill           | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |
| PressedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                              |
| PressedFill         | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value            |
| -------------- | ---------------- |
| Child Control  | galleryTemplate1 |
| Child Control  | Container4       |
| Child Control  | TextCanvas2\_6   |
| Child Control  | Image1           |
| Child Control  | TextCanvas2\_8   |
| Child Control  | TextCanvas2\_12  |
| Child Control  | TextCanvas2\_7   |
| Parent Control | Container1       |

## Gallery2

| Property                          | Value         |
| --------------------------------- | ------------- |
| ![gallery](resources/gallery.png) | Type: gallery |

### Data

| Property        | Value                                                                                                                                                                                                |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Company Holidays List&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>             |
| Items           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;Company Holidays&#39;</code><td style="background-color:#ffcccc; width:50%;">CustomGallerySample</td></tr></table> |
| WrapCount       | <code>1</code>                                                                                                                                                                                       |

### Design

| Property            | Value                                                                                                                                                                                         |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle         | <code>BorderStyle.Solid</code>                                                                                                                                                                |
| DelayItemLoading    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                   |
| DisplayMode         | <code>DisplayMode.Edit</code>                                                                                                                                                                 |
| Height              | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Height</code><td style="background-color:#ffcccc; width:50%;">575</td></tr></table>                       |
| Layout              | <code>Layout.Vertical</code>                                                                                                                                                                  |
| LoadingSpinner      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LoadingSpinner.Data</code><td style="background-color:#ffcccc; width:50%;">LoadingSpinner.None</td></tr></table> |
| LoadingSpinnerColor | <code>Self.BorderColor</code>                                                                                                                                                                 |
| TabIndex            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                      |
| TemplatePadding     | <code>0</code>                                                                                                                                                                                |
| TemplateSize        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>65</code><td style="background-color:#ffcccc; width:50%;">Min(160, Self.Height - 60)</td></tr></table>           |
| Transition          | <code>Transition.None</code>                                                                                                                                                                  |
| Width               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width</code><td style="background-color:#ffcccc; width:50%;">640</td></tr></table>                        |
| X                   | <code>0</code>                                                                                                                                                                                |
| Y                   | <code>0</code>                                                                                                                                                                                |
| ZIndex              | <code>4</code>                                                                                                                                                                                |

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

| Property       | Value            |
| -------------- | ---------------- |
| Child Control  | galleryTemplate2 |
| Child Control  | BadgeCanvas1\_1  |
| Child Control  | TextCanvas2\_2   |
| Child Control  | Separator3       |
| Parent Control | Container13      |

## Gallery2\_1

| Property                          | Value         |
| --------------------------------- | ------------- |
| ![gallery](resources/gallery.png) | Type: gallery |

### Data

| Property        | Value                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Team Member Leave List&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                                                                                                                                    |
| Items           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><pre><code>Sort(<br>    Filter(<br>        &#39;Leave Requests&#39;,<br>        To &gt;= Today() &amp;&amp; Manager.&#39;Primary Email&#39; = curUserMgr.mail  &amp;&amp; &#39;Leave Status&#39; = &#39;Leave Status (Leave Requests)&#39;.Approved<br>    ),From,<br>    SortOrder.Ascending<br>)</code></pre><td style="background-color:#ffcccc; width:50%;">CustomGallerySample</td></tr></table> |
| WrapCount       | <code>1</code>                                                                                                                                                                                                                                                                                                                                                                                                                                                               |

### Design

| Property            | Value                                                                                                                                                                                         |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle         | <code>BorderStyle.Solid</code>                                                                                                                                                                |
| DelayItemLoading    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                   |
| DisplayMode         | <code>DisplayMode.Edit</code>                                                                                                                                                                 |
| Height              | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Height</code><td style="background-color:#ffcccc; width:50%;">575</td></tr></table>                       |
| Layout              | <code>Layout.Vertical</code>                                                                                                                                                                  |
| LoadingSpinner      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LoadingSpinner.Data</code><td style="background-color:#ffcccc; width:50%;">LoadingSpinner.None</td></tr></table> |
| LoadingSpinnerColor | <code>Self.BorderColor</code>                                                                                                                                                                 |
| TabIndex            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                      |
| TemplatePadding     | <code>0</code>                                                                                                                                                                                |
| TemplateSize        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>80</code><td style="background-color:#ffcccc; width:50%;">Min(160, Self.Height - 60)</td></tr></table>           |
| Transition          | <code>Transition.None</code>                                                                                                                                                                  |
| Width               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width</code><td style="background-color:#ffcccc; width:50%;">640</td></tr></table>                        |
| X                   | <code>0</code>                                                                                                                                                                                |
| Y                   | <code>0</code>                                                                                                                                                                                |
| ZIndex              | <code>3</code>                                                                                                                                                                                |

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
| Child Control  | galleryTemplate2\_1 |
| Child Control  | BadgeCanvas1        |
| Child Control  | TextCanvas2\_4      |
| Child Control  | TextCanvas2\_5      |
| Child Control  | Separator3\_2       |
| Parent Control | Container14         |

## Gallery2\_2

| Property                          | Value         |
| --------------------------------- | ------------- |
| ![gallery](resources/gallery.png) | Type: gallery |

### Data

| Property        | Value                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Notifcations List&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| Items           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><pre><code>If(isApprover,<br>FirstN(<br>    Sort(<br>        Filter(<br>            &#39;Leave Requests&#39;,<br>            Employee.&#39;Primary Email&#39; = curUser.Email &#124;&#124; Manager.&#39;Primary Email&#39; = curUser.Email<br>        ),<br>        &#39;Modified On&#39;,<br>        SortOrder.Descending<br>    ),<br>    5<br>),<br>FirstN(<br>    Sort(<br>        Filter(<br>            &#39;Leave Requests&#39;,<br>            Employee.&#39;Primary Email&#39; = curUser.Email<br>        ),<br>        &#39;Modified On&#39;,<br>        SortOrder.Descending<br>    ),<br>    5<br>))</code></pre><td style="background-color:#ffcccc; width:50%;">CustomGallerySample</td></tr></table> |
| WrapCount       | <code>1</code>                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |

### Design

| Property            | Value                                                                                                                                                                                         |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle         | <code>BorderStyle.Solid</code>                                                                                                                                                                |
| DelayItemLoading    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                   |
| DisplayMode         | <code>DisplayMode.Edit</code>                                                                                                                                                                 |
| Height              | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Height</code><td style="background-color:#ffcccc; width:50%;">575</td></tr></table>                       |
| Layout              | <code>Layout.Vertical</code>                                                                                                                                                                  |
| LoadingSpinner      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LoadingSpinner.Data</code><td style="background-color:#ffcccc; width:50%;">LoadingSpinner.None</td></tr></table> |
| LoadingSpinnerColor | <code>Self.BorderColor</code>                                                                                                                                                                 |
| TabIndex            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                      |
| TemplatePadding     | <code>0</code>                                                                                                                                                                                |
| TemplateSize        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>88</code><td style="background-color:#ffcccc; width:50%;">Min(160, Self.Height - 60)</td></tr></table>           |
| Transition          | <code>Transition.None</code>                                                                                                                                                                  |
| Width               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width</code><td style="background-color:#ffcccc; width:50%;">640</td></tr></table>                        |
| X                   | <code>0</code>                                                                                                                                                                                |
| Y                   | <code>0</code>                                                                                                                                                                                |
| ZIndex              | <code>3</code>                                                                                                                                                                                |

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
| Child Control  | galleryTemplate2\_3 |
| Child Control  | TextCanvas2\_10     |
| Child Control  | Icon3               |
| Child Control  | TextCanvas2\_11     |
| Child Control  | Separator3\_3       |
| Parent Control | Container13\_1      |

## galleryTemplate1

| Property                                          | Value                 |
| ------------------------------------------------- | --------------------- |
| ![galleryTemplate](resources/galleryTemplate.png) | Type: galleryTemplate |

### Design

| Property     | Value                                                                                                                                                                                                                                                                                                                                |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| TemplateFill | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value    |
| -------------- | -------- |
| Parent Control | Gallery1 |

## galleryTemplate2

| Property                                          | Value                 |
| ------------------------------------------------- | --------------------- |
| ![galleryTemplate](resources/galleryTemplate.png) | Type: galleryTemplate |

### Design

| Property     | Value                                                                                                                                                                                                                                                                                                                                |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| TemplateFill | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value    |
| -------------- | -------- |
| Parent Control | Gallery2 |

## galleryTemplate2\_1

| Property                                          | Value                 |
| ------------------------------------------------- | --------------------- |
| ![galleryTemplate](resources/galleryTemplate.png) | Type: galleryTemplate |

### Design

| Property     | Value                                                                                                                                                                                                                                                                                                                                |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| TemplateFill | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value       |
| -------------- | ----------- |
| Parent Control | Gallery2\_1 |

## galleryTemplate2\_3

| Property                                          | Value                 |
| ------------------------------------------------- | --------------------- |
| ![galleryTemplate](resources/galleryTemplate.png) | Type: galleryTemplate |

### Behavior

| Property | Value                                                                                                                                                                                                                                |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Navigate(EditScreen,ScreenTransition.Fade,{selectedItem:Gallery2_2.Selected})</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property     | Value                                                                                                                                                                                                                                                                                                                                |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| TemplateFill | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value       |
| -------------- | ----------- |
| Parent Control | Gallery2\_2 |

## Header1\_9

| Property                        | Value        |
| ------------------------------- | ------------ |
| ![Header](resources/Header.png) | Type: Header |

### Behavior

| Property     | Value              |
| ------------ | ------------------ |
| OnSelectLogo | <code>false</code> |

### Data

| Property         | Value                                                                                                                                                                                                  |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BasePaletteColor |                                                                                                                                                                                                        |
| FontColor        |                                                                                                                                                                                                        |
| Logo             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>stickeromgunicorn</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                               |
| Title            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Leave Requests&quot;</code><td style="background-color:#ffcccc; width:50%;">App.ActiveScreen.Name</td></tr></table> |
| TitleFontSize    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>26</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                              |
| UserEmail        | <code>User().Email</code>                                                                                                                                                                              |
| UserImage        | <code>User().Image</code>                                                                                                                                                                              |
| UserName         | <code>User().FullName</code>                                                                                                                                                                           |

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

| Property       | Value            |
| -------------- | ---------------- |
| Parent Control | HeaderContainer1 |

## HeaderContainer1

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

| Property       | Value            |
| -------------- | ---------------- |
| Child Control  | Header1\_9       |
| Parent Control | ScreenContainer1 |

## Icon1

| Property                    | Value      |
| --------------------------- | ---------- |
| ![icon](resources/icon.png) | Type: icon |

### Behavior

| Property | Value                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><pre><code>IfError(<br>    ForAll(<br>        &#39;Company Holidays&#39;,<br>        Office365Outlook.V4CalendarPostItem(<br>            LookUp(Office365Outlook.CalendarGetTablesV2().value, <br>           name=&quot;Calendar&quot;).id,<br>            ThisRecord.Title,<br>            DateTimeValue(ThisRecord.Date),<br>            DateAdd(ThisRecord.Date,24,TimeUnit.Hours)  ,&quot;(UTC) Coordinated Universal Time&quot;<br>            ,<br>            {<br>                isAllDay: true,<br>                showAs: &quot;Out of Office&quot;<br>            }<br>        )<br>    ),<br>    Notify(<br>        ErrorResult,<br>        NotificationType.Error<br>    ),<br>    Notify(<br>        &quot;Company Holidays added to your calendar!&quot;,<br>        NotificationType.Success<br>    )<br>)</code></pre><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property        | Value                                                                                                                                                                                               |
| --------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Add Company Holidays to Calendar&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Tooltip         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Add to Calendar&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                  |

### Design

| Property               | Value                                                                                                                                                                     |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| BorderThickness        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                  |
| DisplayMode            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>   |
| FocusedBorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>2</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                  |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>25</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| Icon                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Icon.AddToCalendar</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| TabIndex               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                  |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>25</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| X                      | <code>0</code>                                                                                                                                                            |
| Y                      | <code>0</code>                                                                                                                                                            |
| ZIndex                 | <code>2</code>                                                                                                                                                            |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |
| Color               | <code>App.Theme.Colors.Lighter30</code>                                                                                                                                                                                                                                                                                                    |
| DisabledBorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| DisabledColor       | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(244, 244, 244, 1)</td></tr><tr><td style="background-color:#F4F4F4"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| DisabledFill        | <code>Icon1.Fill</code>                                                                                                                                                                                                                                                                                                                    |
| Fill                | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <code>ColorFade(Icon1.BorderColor, 20%)</code>                                                                                                                                                                                                                                                                                             |
| HoverColor          | <code>ColorFade(Icon1.Color, 20%)</code>                                                                                                                                                                                                                                                                                                   |
| HoverFill           | <code>Icon1.Fill</code>                                                                                                                                                                                                                                                                                                                    |
| PressedBorderColor  | <code>ColorFade(Icon1.BorderColor, -20%)</code>                                                                                                                                                                                                                                                                                            |
| PressedColor        | <code>ColorFade(Icon1.Color, -20%)</code>                                                                                                                                                                                                                                                                                                  |
| PressedFill         | <code>Icon1.Fill</code>                                                                                                                                                                                                                                                                                                                    |

### Child & Parent Controls

| Property       | Value      |
| -------------- | ---------- |
| Parent Control | Container3 |

## Icon3

| Property                    | Value      |
| --------------------------- | ---------- |
| ![icon](resources/icon.png) | Type: icon |

### Behavior

| Property | Value                                                                                                                                                                 |
| -------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Select(Parent)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                                                                                                                                                                                                                                                                       |
| ---------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                                                                                                    |
| BorderThickness        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                                                                                                                    |
| DisplayMode            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                                                                                                     |
| FocusedBorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>2</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                                                                                                                    |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>20</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                                                                                                                   |
| Icon                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Switch(ThisItem.&#39;Leave Status&#39;, &#39;Leave Status (Leave Requests)&#39;.Approved, Icon.CheckBadge,&#39;Leave Status (Leave Requests)&#39;.Rejected,Icon.CancelBadge,&#39;Leave Status (Leave Requests)&#39;.&#39;Pending Manager Approval&#39;,Icon.Warning)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>20</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                                                                                                                   |
| X                      | <code>15</code>                                                                                                                                                                                                                                                                                                                                                                                                             |
| Y                      | <code>14</code>                                                                                                                                                                                                                                                                                                                                                                                                             |
| ZIndex                 | <code>8</code>                                                                                                                                                                                                                                                                                                                                                                                                              |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |
| Color               | <code>App.Theme.Colors.Lighter30</code>                                                                                                                                                                                                                                                                                                    |
| DisabledBorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| DisabledColor       | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(244, 244, 244, 1)</td></tr><tr><td style="background-color:#F4F4F4"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| DisabledFill        | <code>Icon3.Fill</code>                                                                                                                                                                                                                                                                                                                    |
| Fill                | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                              |
| HoverBorderColor    | <code>ColorFade(Icon3.BorderColor, 20%)</code>                                                                                                                                                                                                                                                                                             |
| HoverColor          | <code>ColorFade(Icon3.Color, 20%)</code>                                                                                                                                                                                                                                                                                                   |
| HoverFill           | <code>Icon3.Fill</code>                                                                                                                                                                                                                                                                                                                    |
| PressedBorderColor  | <code>ColorFade(Icon3.BorderColor, -20%)</code>                                                                                                                                                                                                                                                                                            |
| PressedColor        | <code>ColorFade(Icon3.Color, -20%)</code>                                                                                                                                                                                                                                                                                                  |
| PressedFill         | <code>Icon3.Fill</code>                                                                                                                                                                                                                                                                                                                    |

### Child & Parent Controls

| Property       | Value       |
| -------------- | ----------- |
| Parent Control | Gallery2\_2 |

## Image1

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![image](resources/image.png) | Type: image |

### Behavior

| Property | Value                                                                                                                                                                 |
| -------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Select(Parent)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property | Value                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Image    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><pre><code><br>&quot;data:image/svg+xml,&quot; &amp; EncodeUrl(<br>    &quot;&lt;svg width=&#39;100%&#39; height=&#39;100%&#39; viewBox=&#39;0 0 42 42&#39; class=&#39;donut&#39; xmlns=&#39;http://www.w3.org/2000/svg&#39;&gt;<br>  &lt;circle class=&#39;donut-hole&#39; cx=&#39;21&#39; cy=&#39;21&#39; r=&#39;15.91549430918954&#39; fill=&#39;#fff&#39;&gt;&lt;/circle&gt;<br>  &lt;circle class=&#39;donut-ring&#39; cx=&#39;21&#39; cy=&#39;21&#39; r=&#39;15.91549430918954&#39; fill=&#39;transparent&#39; stroke=&#39;#74b741&#39; stroke-width=&#39;5&#39;&gt;&lt;/circle&gt;<br>  &lt;circle class=&#39;donut-segment&#39; cx=&#39;21&#39; cy=&#39;21&#39; r=&#39;15.91549430918954&#39; fill=&#39;transparent&#39; stroke=&#39;#808080&#39; stroke-width=&#39;5&#39; stroke-dasharray=&#39;&quot; &amp;  IfError(ThisItem.Approved /Value(ThisItem.&#39;Leave Type&#39;.&#39;Standard Hours&#39;)*100,0) &amp; &quot; &quot;&amp;IfError((100-ThisItem.Approved/ThisItem.&#39;Leave Type&#39;.&#39;Standard Hours&#39;*100),0) &amp;&quot;&#39; stroke-dashoffset=&#39;25&#39;&gt;&lt;/circle&gt;<br>&lt;/svg&gt;&quot;<br>)<br></code></pre><td style="background-color:#ffcccc; width:50%;">SampleImage</td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                                      |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                                                             |
| BorderThickness        | <code>0</code>                                                                                                                                                                             |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                                              |
| FocusedBorderThickness | <code>2</code>                                                                                                                                                                             |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>150</code><td style="background-color:#ffcccc; width:50%;">100</td></tr></table>                              |
| ImagePosition          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ImagePosition.Fill</code><td style="background-color:#ffcccc; width:50%;">ImagePosition.Fit</td></tr></table> |
| ImageRotation          | <code>ImageRotation.None</code>                                                                                                                                                            |
| PaddingBottom          | <code>0</code>                                                                                                                                                                             |
| PaddingLeft            | <code>0</code>                                                                                                                                                                             |
| PaddingRight           | <code>0</code>                                                                                                                                                                             |
| PaddingTop             | <code>0</code>                                                                                                                                                                             |
| RadiusBottomLeft       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;">0</td></tr></table>                                  |
| RadiusBottomRight      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;">0</td></tr></table>                                  |
| RadiusTopLeft          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;">0</td></tr></table>                                  |
| RadiusTopRight         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;">0</td></tr></table>                                  |
| TabIndex               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>-1</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                  |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>150</code><td style="background-color:#ffcccc; width:50%;">100</td></tr></table>                              |
| X                      | <code>27</code>                                                                                                                                                                            |
| Y                      | <code>46</code>                                                                                                                                                                            |
| ZIndex                 | <code>2</code>                                                                                                                                                                             |

### Color Properties

| Property            | Value                                                                                                                 |
| ------------------- | --------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table>    |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table> |
| DisabledFill        | <table border="0"><tr><td>RGBA(244, 244, 244, 1)</td></tr><tr><td style="background-color:#F4F4F4"></td></tr></table> |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>       |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                         |
| HoverBorderColor    | <code>ColorFade(Image1.BorderColor, 20%)</code>                                                                       |
| HoverFill           | <code>ColorFade(Image1.Fill, 20%)</code>                                                                              |
| PressedBorderColor  | <code>ColorFade(Image1.BorderColor, -20%)</code>                                                                      |
| PressedFill         | <code>ColorFade(Image1.Fill, -20%)</code>                                                                             |

### Child & Parent Controls

| Property       | Value    |
| -------------- | -------- |
| Parent Control | Gallery1 |

## MainContainer1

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
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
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

| Property    | Value                                                                                                                                                                                                                                                                                                                                |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value            |
| -------------- | ---------------- |
| Child Control  | Container1       |
| Child Control  | Container12      |
| Parent Control | BottomContainer1 |

## name1\_4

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
| Parent Control | TabList1\_4 |

## ScreenContainer1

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

| Property       | Value            |
| -------------- | ---------------- |
| Child Control  | HeaderContainer1 |
| Child Control  | BottomContainer1 |
| Parent Control | Landing          |

## Separator3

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
| ZIndex          | <code>4</code>                                                                                                                                                              |

### Color Properties

| Property           | Value                                                                                                                                                                                                                                                                                                                                      |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 255, 1)</td></tr><tr><td style="background-color:#0000FF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>     |
| DisabledFill       | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                     |
| Fill               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| FocusedBorderColor | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                              |
| HoverFill          | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                     |
| PressedFill        | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value    |
| -------------- | -------- |
| Parent Control | Gallery2 |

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
| ZIndex          | <code>4</code>                                                                                                                                                              |

### Color Properties

| Property           | Value                                                                                                                                                                                                                                                                                                                                      |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 255, 1)</td></tr><tr><td style="background-color:#0000FF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>     |
| DisabledFill       | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                     |
| Fill               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| FocusedBorderColor | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                              |
| HoverFill          | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                     |
| PressedFill        | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value       |
| -------------- | ----------- |
| Parent Control | Gallery2\_1 |

## Separator3\_3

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
| ZIndex          | <code>4</code>                                                                                                                                                              |

### Color Properties

| Property           | Value                                                                                                                                                                                                                                                                                                                                      |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 255, 1)</td></tr><tr><td style="background-color:#0000FF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>     |
| DisabledFill       | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                     |
| Fill               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| FocusedBorderColor | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                              |
| HoverFill          | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                     |
| PressedFill        | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value       |
| -------------- | ----------- |
| Parent Control | Gallery2\_2 |

## SidebarContainer1

| Property                                                                  | Value                             |
| ------------------------------------------------------------------------- | --------------------------------- |
| ![verticalAutoLayoutContainer](resources/verticalAutoLayoutContainer.png) | Type: verticalAutoLayoutContainer |

### Design

| Property             | Value                                                                                                                                                                                                       |
| -------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                    |
| ChildTabPriority     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                 |
| DisplayMode          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                     |
| DropShadow           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DropShadow.Bold</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                      |
| Height               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(Landing.Size = ScreenSize.Small,80,Parent.Height)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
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

| Property       | Value            |
| -------------- | ---------------- |
| Child Control  | TabList1\_4      |
| Parent Control | BottomContainer1 |

## TabList1\_4

| Property                                                                          | Value                                  |
| --------------------------------------------------------------------------------- | -------------------------------------- |
| ![PowerApps\_CoreControls\_TabList](resources/PowerApps_CoreControls_TabList.png) | Type: PowerApps\_CoreControls\_TabList |

### Behavior

| Property | Value                                                                                                                                                                                                                              |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnChange |                                                                                                                                                                                                                                    |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>UpdateContext({varTab: Self.Selected});Navigate(TabList1_4.Selected.Screen)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property             | Value                                                                                                                                                                                                                                                                    |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| AccessibleLabel      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Navigation Menu&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                       |
| Alignment            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(Landing.Size = ScreenSize.Small, &#39;TabList.Alignment&#39;.Horizontal ,&#39;TabList.Alignment&#39;.Vertical)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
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
| ZIndex      | <code>1</code>                                                                                                                                                              |

### Child & Parent Controls

| Property       | Value             |
| -------------- | ----------------- |
| Child Control  | name1\_4          |
| Parent Control | SidebarContainer1 |

## TextCanvas2

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                       |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FontColor |                                                                                                                                                                                             |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Company Holidays&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>         |
| Weight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Semibold</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property    | Value                                                                                                                                                        |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                |
| Height      | <code>32</code>                                                                                                                                              |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>140</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>0</code>                                                                                                                                               |
| Y           | <code>0</code>                                                                                                                                               |
| ZIndex      | <code>1</code>                                                                                                                                               |

### Child & Parent Controls

| Property       | Value      |
| -------------- | ---------- |
| Parent Control | Container3 |

## TextCanvas2\_1

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                       |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FontColor |                                                                                                                                                                                             |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Who&#39;s on Leave&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>       |
| Weight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Semibold</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property    | Value                                                                                                                                                        |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                |
| Height      | <code>32</code>                                                                                                                                              |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>120</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>0</code>                                                                                                                                               |
| Y           | <code>0</code>                                                                                                                                               |
| ZIndex      | <code>1</code>                                                                                                                                               |

### Child & Parent Controls

| Property       | Value       |
| -------------- | ----------- |
| Parent Control | Container14 |

## TextCanvas2\_10

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property      | Value                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| ------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FontColor     |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| Text          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><pre><code>If(<br>    ThisItem.Manager.&#39;Primary Email&#39; = curUser.Email,<br>    ThisItem.Employee.&#39;Full Name&#39; &amp;&quot;&#39;s leave request for &quot; &amp; Text(<br>        ThisItem.From,<br>        DateTimeFormat.ShortDate<br>    ) &amp; &quot; is &quot; &amp; ThisItem.&#39;Leave Status&#39;,<br>    &quot;Your leave for &quot; &amp; Text(<br>        ThisItem.From,<br>        DateTimeFormat.ShortDate<br>    ) &amp; &quot; is &quot; &amp; ThisItem.&#39;Leave Status&#39;<br>)</code></pre><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| VerticalAlign | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.VerticalAlign&#39;.Top</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| Weight        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Medium</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |

### Design

| Property    | Value                                                                                                                                                        |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>63</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>  |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>245</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>Icon3.X + Icon3.Width + 15</code>                                                                                                                      |
| Y           | <code>5</code>                                                                                                                                               |
| ZIndex      | <code>6</code>                                                                                                                                               |

### Child & Parent Controls

| Property       | Value       |
| -------------- | ----------- |
| Parent Control | Gallery2\_2 |

## TextCanvas2\_11

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                     |
| --------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Align&#39;.End</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| FontColor |                                                                                                                                                                                           |
| Size      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                 |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.&#39;Modified On&#39;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| Weight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Medium</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property    | Value                                                                                                                                                                              |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                                      |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>23</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                        |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.TemplateWidth - 86</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>TextCanvas2_10.X</code>                                                                                                                                                      |
| Y           | <code>56</code>                                                                                                                                                                    |
| ZIndex      | <code>7</code>                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value       |
| -------------- | ----------- |
| Parent Control | Gallery2\_2 |

## TextCanvas2\_12

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                      |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Align     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Align&#39;.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>   |
| FontColor |                                                                                                                                                                                            |
| Size      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                  |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Approved&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| Weight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Regular</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property    | Value                                                                                                                                                        |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>31</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>  |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>173</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>17</code>                                                                                                                                              |
| Y           | <code>126</code>                                                                                                                                             |
| ZIndex      | <code>9</code>                                                                                                                                               |

### Child & Parent Controls

| Property       | Value    |
| -------------- | -------- |
| Parent Control | Gallery1 |

## TextCanvas2\_2

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                      |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| FontColor |                                                                                                                                                                                            |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.Title</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                      |
| Weight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Regular</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property    | Value                                                                                                                                                                               |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                                       |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Self.Size * 1.8</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>            |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.TemplateWidth - 100</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>86</code>                                                                                                                                                                     |
| Y           | <code>24</code>                                                                                                                                                                     |
| ZIndex      | <code>6</code>                                                                                                                                                                      |

### Child & Parent Controls

| Property       | Value    |
| -------------- | -------- |
| Parent Control | Gallery2 |

## TextCanvas2\_4

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                       |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FontColor |                                                                                                                                                                                             |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.Title</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                       |
| Weight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Semibold</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property    | Value                                                                                                                                                                              |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                                      |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Self.Size * 1.8</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>           |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.TemplateWidth - 86</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>BadgeCanvas1.X + BadgeCanvas1.Width + 10</code>                                                                                                                              |
| Y           | <code>(Parent.TemplateHeight - (Self.Size * 1.8 + TextCanvas2_5.Size * 1.8)) / 2</code>                                                                                            |
| ZIndex      | <code>6</code>                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value       |
| -------------- | ----------- |
| Parent Control | Gallery2\_1 |

## TextCanvas2\_5

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                                                                                            |
| --------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FontColor |                                                                                                                                                                                                                                                                  |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Text(ThisItem.From,&quot;mmmm dd&quot;) &amp; &quot; - &quot; &amp; Text(ThisItem.To,&quot;mmmm dd&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Weight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Regular</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                       |

### Design

| Property    | Value                                                                                                                                                                              |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                                      |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Self.Size * 1.8</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>           |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.TemplateWidth - 86</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>TextCanvas2_4.X</code>                                                                                                                                                       |
| Y           | <code>TextCanvas2_4.Y + TextCanvas2_4.Height</code>                                                                                                                                |
| ZIndex      | <code>7</code>                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value       |
| -------------- | ----------- |
| Parent Control | Gallery2\_1 |

## TextCanvas2\_6

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                      |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Align     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Align&#39;.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>   |
| FontColor |                                                                                                                                                                                            |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.&#39;Leave Type&#39;.Title</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Weight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Bold</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>    |

### Design

| Property    | Value                                                                                                                                                        |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                |
| Height      | <code>32</code>                                                                                                                                              |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>173</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>13</code>                                                                                                                                              |
| Y           | <code>14</code>                                                                                                                                              |
| ZIndex      | <code>6</code>                                                                                                                                               |

### Child & Parent Controls

| Property       | Value    |
| -------------- | -------- |
| Parent Control | Gallery1 |

## TextCanvas2\_7

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                                                                           |
| --------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Align&#39;.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                        |
| FontColor |                                                                                                                                                                                                                                                 |
| Size      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                       |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;*&quot;&amp;ThisItem.Requested - ThisItem.Approved &amp;&quot; Hours Pending&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Weight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Regular</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                      |

### Design

| Property    | Value                                                                                                                                                        |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>31</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>  |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>173</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>16</code>                                                                                                                                              |
| Y           | <code>196</code>                                                                                                                                             |
| ZIndex      | <code>7</code>                                                                                                                                               |

### Child & Parent Controls

| Property       | Value    |
| -------------- | -------- |
| Parent Control | Gallery1 |

## TextCanvas2\_8

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                                                                                                                                                                         |
| --------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Align&#39;.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                      |
| FontColor |                                                                                                                                                                                                                                                                                                                                               |
| Size      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>16</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                                     |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.&#39;Leave Type&#39;.&#39;Standard Hours&#39; - ThisItem.Approved &amp;&quot;/&quot;&amp;Value(ThisItem.&#39;Leave Type&#39;.&#39;Standard Hours&#39;) &amp; &quot; hrs&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Weight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Bold</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                       |

### Design

| Property    | Value                                                                                                                                                        |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                |
| Height      | <code>32</code>                                                                                                                                              |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>101</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>53</code>                                                                                                                                              |
| Y           | <code>98</code>                                                                                                                                              |
| ZIndex      | <code>8</code>                                                                                                                                               |

### Child & Parent Controls

| Property       | Value    |
| -------------- | -------- |
| Parent Control | Gallery1 |

## TextCanvas2\_9

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                       |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FontColor |                                                                                                                                                                                             |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Notifications&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>            |
| Weight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Semibold</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property    | Value                                                                                                                                                        |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                |
| Height      | <code>32</code>                                                                                                                                              |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>140</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>0</code>                                                                                                                                               |
| Y           | <code>0</code>                                                                                                                                               |
| ZIndex      | <code>1</code>                                                                                                                                               |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Parent Control | Container13\_1 |

## TextCanvas7

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                                                       |
| --------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Align&#39;.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                    |
| FontColor |                                                                                                                                                                                                                             |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;There are no upcoming leave&#39;s scheduled in your team&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property    | Value                                                                                                                                                                                                    |
| ----------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                                                            |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>45</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                                              |
| Visible     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(CountRows(Gallery2_1.AllItems) = 0,true,false)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 15</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table>                               |
| X           | <code>0</code>                                                                                                                                                                                           |
| Y           | <code>0</code>                                                                                                                                                                                           |
| ZIndex      | <code>2</code>                                                                                                                                                                                           |

### Child & Parent Controls

| Property       | Value       |
| -------------- | ----------- |
| Parent Control | Container14 |

## TextCanvas7\_1

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                        |
| --------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Align&#39;.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| FontColor |                                                                                                                                                                                              |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;You have no notifications&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property    | Value                                                                                                                                                                                                    |
| ----------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                                                            |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>45</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                                              |
| Visible     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(CountRows(Gallery2_2.AllItems) = 0,true,false)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 15</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table>                               |
| X           | <code>0</code>                                                                                                                                                                                           |
| Y           | <code>0</code>                                                                                                                                                                                           |
| ZIndex      | <code>2</code>                                                                                                                                                                                           |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Parent Control | Container13\_1 |
