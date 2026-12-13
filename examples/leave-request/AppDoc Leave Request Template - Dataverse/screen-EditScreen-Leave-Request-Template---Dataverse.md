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

## EditScreen

| Property                        | Value        |
| ------------------------------- | ------------ |
| ![screen](resources/screen.png) | Type: screen |

### Behavior

| Property  | Value                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| OnVisible | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><pre><code>If(!IsBlank(Param(&quot;ID&quot;)),<br>    Set(<br>        selectedItem,<br>        LookUp(<br>            &#39;Leave Requests&#39;,<br>            ID = Param(&quot;ID&quot;)<br>        )<br>    ));UpdateContext({varTab:{name:&quot;Edit Leave&quot;,Screen:EditScreen}});</code></pre><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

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
| Child Control | ScreenContainer1\_3 |

## Approval Notes\_DataCard2

| Property                                      | Value               |
| --------------------------------------------- | ------------------- |
| ![typedDataCard](resources/typedDataCard.png) | Type: typedDataCard |

### Data

| Property    | Value                                                                                                                                                                                                                                                      |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DataField   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;ad_approvalnotes&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                        |
| Default     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.&#39;Approval Notes&#39;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                   |
| DisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataSourceInfo([@&#39;Leave Requests&#39;],DataSourceInfo.DisplayName,&quot;ad_approvalnotes&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Required    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                               |
| Update      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataCardValue7.Value</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                |

### Design

| Property    | Value                                                                                                                                                                     |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>150</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>758</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X           | <code>0</code>                                                                                                                                                            |
| Y           | <code>5</code>                                                                                                                                                            |
| ZIndex      | <code>2</code>                                                                                                                                                            |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                   |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Child Control  | StarVisible7   |
| Child Control  | DataCardKey7   |
| Child Control  | DataCardValue7 |
| Child Control  | ErrorMessage7  |
| Parent Control | Form1\_1       |

## BadgeStatus1\_1

| Property                                                                                  | Value                                      |
| ----------------------------------------------------------------------------------------- | ------------------------------------------ |
| ![PowerApps\_CoreControls\_BadgeCanvas](resources/PowerApps_CoreControls_BadgeCanvas.png) | Type: PowerApps\_CoreControls\_BadgeCanvas |

### Data

| Property         | Value                                                                                                                                                                                                                                                                                            |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| AccessibleLabel  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Review status badge&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                           |
| BasePaletteColor | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Switch(ThisItem.Status, &quot;Pending&quot;, Color.DarkGoldenRod, &quot;Approved&quot;, Color.DarkGreen, &quot;Rejected&quot;, Color.Red)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Content          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Left(ThisItem.Status, 1)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                  |
| FontColor        |                                                                                                                                                                                                                                                                                                  |

### Design

| Property    | Value                                                                                                                                                       |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                               |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>47</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table> |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>49</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table> |
| X           | <code>30</code>                                                                                                                                             |
| Y           | <code>((Parent.TemplateHeight - Self.Height) / 2) - 32</code>                                                                                               |
| ZIndex      | <code>13</code>                                                                                                                                             |

### Child & Parent Controls

| Property       | Value                |
| -------------- | -------------------- |
| Parent Control | ReviewersGallery1\_1 |

## BottomContainer1\_3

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
| Child Control  | SidebarContainer1\_3 |
| Child Control  | MainContainer1\_3    |
| Child Control  | SidebarContainer2\_1 |
| Parent Control | ScreenContainer1\_3  |

## ButtonCanvas1\_10

| Property                                                                                    | Value                                       |
| ------------------------------------------------------------------------------------------- | ------------------------------------------- |
| ![PowerApps\_CoreControls\_ButtonCanvas](resources/PowerApps_CoreControls_ButtonCanvas.png) | Type: PowerApps\_CoreControls\_ButtonCanvas |

### Behavior

| Property | Value                                                                                                                                                         |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Back()</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property         | Value                                                                                                                                                                                              |
| ---------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Submit&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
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
| X           | <code>12</code>               |
| Y           | <code>19</code>               |
| ZIndex      | <code>1</code>                |

### Child & Parent Controls

| Property       | Value      |
| -------------- | ---------- |
| Parent Control | Container2 |

## ButtonCanvas1\_5

| Property                                                                                    | Value                                       |
| ------------------------------------------------------------------------------------------- | ------------------------------------------- |
| ![PowerApps\_CoreControls\_ButtonCanvas](resources/PowerApps_CoreControls_ButtonCanvas.png) | Type: PowerApps\_CoreControls\_ButtonCanvas |

### Behavior

| Property | Value                                                                                                                                                                                                                                                                                |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>SubmitForm(Form1_1);Navigate(SuccessScreen,ScreenTransition.Fade,{varMessage:&quot;Leave Request Updated Successfully&quot;})</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property         | Value                                                                                                                                                                     |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Submit&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| BasePaletteColor |                                                                                                                                                                           |
| FontColor        |                                                                                                                                                                           |
| Text             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Submit&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property    | Value                                                                                                                                                       |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                               |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>37</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table> |
| Width       | <code>96</code>                                                                                                                                             |
| X           | <code>957</code>                                                                                                                                            |
| Y           | <code>542</code>                                                                                                                                            |
| ZIndex      | <code>2</code>                                                                                                                                              |

### Child & Parent Controls

| Property       | Value      |
| -------------- | ---------- |
| Parent Control | Container2 |

## Container2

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
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutDirection.Horizontal</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>15</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.End</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>   |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Auto</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>            |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>        |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                      |
| PaddingRight         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>15</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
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
| Child Control  | ButtonCanvas1\_10 |
| Child Control  | ButtonCanvas1\_5  |
| Parent Control | MainContainer1\_3 |

## DataCardKey18

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                       |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FontColor |                                                                                                                                                                                             |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayName</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                   |
| Weight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Semibold</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Wrap      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                |

### Design

| Property    | Value                                                                                                                                                                      |
| ----------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                              |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>22</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 48</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>24</code>                                                                                                                                                            |
| Y           | <code>10</code>                                                                                                                                                            |
| ZIndex      | <code>1</code>                                                                                                                                                             |

### Child & Parent Controls

| Property       | Value                 |
| -------------- | --------------------- |
| Parent Control | Leave Type\_DataCard1 |

## DataCardKey19

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                       |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FontColor |                                                                                                                                                                                             |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayName</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                   |
| Weight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Semibold</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Wrap      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                |

### Design

| Property    | Value                                                                                                                                                                      |
| ----------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                              |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>22</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 48</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>24</code>                                                                                                                                                            |
| Y           | <code>10</code>                                                                                                                                                            |
| ZIndex      | <code>1</code>                                                                                                                                                             |

### Child & Parent Controls

| Property       | Value              |
| -------------- | ------------------ |
| Parent Control | Manager\_DataCard1 |

## DataCardKey20

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                       |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FontColor |                                                                                                                                                                                             |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayName</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                   |
| Weight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Semibold</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Wrap      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                |

### Design

| Property    | Value                                                                                                                                                                      |
| ----------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                              |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>22</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 48</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>24</code>                                                                                                                                                            |
| Y           | <code>10</code>                                                                                                                                                            |
| ZIndex      | <code>1</code>                                                                                                                                                             |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Parent Control | Employee\_DataCard1 |

## DataCardKey3

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                       |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FontColor |                                                                                                                                                                                             |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayName</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                   |
| Weight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Semibold</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Wrap      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                |

### Design

| Property    | Value                                                                                                                                                                      |
| ----------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                              |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>22</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 48</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>24</code>                                                                                                                                                            |
| Y           | <code>10</code>                                                                                                                                                            |
| ZIndex      | <code>1</code>                                                                                                                                                             |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Parent Control | From\_DataCard1 |

## DataCardKey4

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                       |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FontColor |                                                                                                                                                                                             |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayName</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                   |
| Weight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Semibold</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Wrap      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                |

### Design

| Property    | Value                                                                                                                                                                      |
| ----------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                              |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>22</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 48</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>24</code>                                                                                                                                                            |
| Y           | <code>10</code>                                                                                                                                                            |
| ZIndex      | <code>1</code>                                                                                                                                                             |

### Child & Parent Controls

| Property       | Value         |
| -------------- | ------------- |
| Parent Control | To\_DataCard1 |

## DataCardKey5

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                       |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FontColor |                                                                                                                                                                                             |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayName</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                   |
| Weight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Semibold</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Wrap      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                |

### Design

| Property    | Value                                                                                                                                                                      |
| ----------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                              |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>22</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 48</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>24</code>                                                                                                                                                            |
| Y           | <code>10</code>                                                                                                                                                            |
| ZIndex      | <code>1</code>                                                                                                                                                             |

### Child & Parent Controls

| Property       | Value            |
| -------------- | ---------------- |
| Parent Control | Hours\_DataCard1 |

## DataCardKey6

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                       |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FontColor |                                                                                                                                                                                             |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayName</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                   |
| Weight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Semibold</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Wrap      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                |

### Design

| Property    | Value                                                                                                                                                                      |
| ----------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                              |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>22</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 48</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>24</code>                                                                                                                                                            |
| Y           | <code>10</code>                                                                                                                                                            |
| ZIndex      | <code>1</code>                                                                                                                                                             |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Parent Control | Days\_DataCard1 |

## DataCardKey7

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                       |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FontColor |                                                                                                                                                                                             |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayName</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                   |
| Weight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Semibold</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Wrap      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                |

### Design

| Property    | Value                                                                                                                                                                      |
| ----------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                              |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>22</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 48</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>24</code>                                                                                                                                                            |
| Y           | <code>10</code>                                                                                                                                                            |
| ZIndex      | <code>1</code>                                                                                                                                                             |

### Child & Parent Controls

| Property       | Value                     |
| -------------- | ------------------------- |
| Parent Control | Approval Notes\_DataCard2 |

## DataCardKey8

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                       |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FontColor |                                                                                                                                                                                             |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayName</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                   |
| Weight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Semibold</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Wrap      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                |

### Design

| Property    | Value                                                                                                                                                                      |
| ----------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                              |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>22</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 48</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>24</code>                                                                                                                                                            |
| Y           | <code>10</code>                                                                                                                                                            |
| ZIndex      | <code>1</code>                                                                                                                                                             |

### Child & Parent Controls

| Property       | Value             |
| -------------- | ----------------- |
| Parent Control | Detail\_DataCard1 |

## DataCardKey9

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                       |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FontColor |                                                                                                                                                                                             |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayName</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                   |
| Weight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Semibold</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Wrap      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                |

### Design

| Property    | Value                                                                                                                                                                      |
| ----------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                              |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>22</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 48</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>24</code>                                                                                                                                                            |
| Y           | <code>10</code>                                                                                                                                                            |
| ZIndex      | <code>1</code>                                                                                                                                                             |

### Child & Parent Controls

| Property       | Value                   |
| -------------- | ----------------------- |
| Parent Control | Leave Status\_DataCard1 |

## DataCardValue18

| Property                                                                                        | Value                                         |
| ----------------------------------------------------------------------------------------------- | --------------------------------------------- |
| ![PowerApps\_CoreControls\_ComboboxCanvas](resources/PowerApps_CoreControls_ComboboxCanvas.png) | Type: PowerApps\_CoreControls\_ComboboxCanvas |

### Data

| Property             | Value                                                                                                                                                                                                                                                                       |
| -------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(Parent.Required, Substitute(&quot;{0}. Required.&quot;, &quot;{0}&quot;, Parent.DisplayName), Parent.DisplayName)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| DefaultSelectedItems | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>[Parent.Default]</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                     |
| Items                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Choices([@&#39;Leave Requests&#39;].ad_LeaveType)</code><td style="background-color:#ffcccc; width:50%;">["Item 1", "Item 2", "Item 3"]</td></tr></table>                                      |
| ValidationState      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(IsBlank(Parent.Error), &quot;None&quot;, &quot;Error&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                       |

### Design

| Property    | Value                                                                                                                                                                                     |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;">DisplayMode.Edit</td></tr></table> |
| Height      | <code>32</code>                                                                                                                                                                           |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 48</code><td style="background-color:#ffcccc; width:50%;">320</td></tr></table>               |
| X           | <code>24</code>                                                                                                                                                                           |
| Y           | <code>DataCardKey18.Y + DataCardKey18.Height + 4</code>                                                                                                                                   |
| ZIndex      | <code>2</code>                                                                                                                                                                            |

### Child & Parent Controls

| Property       | Value                 |
| -------------- | --------------------- |
| Child Control  | Standard Hours3       |
| Child Control  | Title4                |
| Parent Control | Leave Type\_DataCard1 |

## DataCardValue19

| Property                                                                                        | Value                                         |
| ----------------------------------------------------------------------------------------------- | --------------------------------------------- |
| ![PowerApps\_CoreControls\_ComboboxCanvas](resources/PowerApps_CoreControls_ComboboxCanvas.png) | Type: PowerApps\_CoreControls\_ComboboxCanvas |

### Data

| Property             | Value                                                                                                                                                                                                                                                                       |
| -------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(Parent.Required, Substitute(&quot;{0}. Required.&quot;, &quot;{0}&quot;, Parent.DisplayName), Parent.DisplayName)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| DefaultSelectedItems | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>[Parent.Default]</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                     |
| Items                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Choices([@&#39;Leave Requests&#39;].ad_Manager)</code><td style="background-color:#ffcccc; width:50%;">["Item 1", "Item 2", "Item 3"]</td></tr></table>                                        |
| ValidationState      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(IsBlank(Parent.Error), &quot;None&quot;, &quot;Error&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                       |

### Design

| Property    | Value                                                                                                                                                                                     |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;">DisplayMode.Edit</td></tr></table> |
| Height      | <code>32</code>                                                                                                                                                                           |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 48</code><td style="background-color:#ffcccc; width:50%;">320</td></tr></table>               |
| X           | <code>24</code>                                                                                                                                                                           |
| Y           | <code>DataCardKey19.Y + DataCardKey19.Height + 4</code>                                                                                                                                   |
| ZIndex      | <code>2</code>                                                                                                                                                                            |

### Child & Parent Controls

| Property       | Value              |
| -------------- | ------------------ |
| Child Control  | Invitation Status1 |
| Child Control  | Full Name1         |
| Child Control  | Last Name1         |
| Child Control  | First Name1        |
| Parent Control | Manager\_DataCard1 |

## DataCardValue20

| Property                                                                                        | Value                                         |
| ----------------------------------------------------------------------------------------------- | --------------------------------------------- |
| ![PowerApps\_CoreControls\_ComboboxCanvas](resources/PowerApps_CoreControls_ComboboxCanvas.png) | Type: PowerApps\_CoreControls\_ComboboxCanvas |

### Data

| Property             | Value                                                                                                                                                                                                                                                                       |
| -------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(Parent.Required, Substitute(&quot;{0}. Required.&quot;, &quot;{0}&quot;, Parent.DisplayName), Parent.DisplayName)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| DefaultSelectedItems | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>[Parent.Default]</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                     |
| Items                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Choices([@&#39;Leave Requests&#39;].ad_Employee)</code><td style="background-color:#ffcccc; width:50%;">["Item 1", "Item 2", "Item 3"]</td></tr></table>                                       |
| ValidationState      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(IsBlank(Parent.Error), &quot;None&quot;, &quot;Error&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                       |

### Design

| Property    | Value                                                                                                                                                                                     |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;">DisplayMode.Edit</td></tr></table> |
| Height      | <code>32</code>                                                                                                                                                                           |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 48</code><td style="background-color:#ffcccc; width:50%;">320</td></tr></table>               |
| X           | <code>24</code>                                                                                                                                                                           |
| Y           | <code>DataCardKey20.Y + DataCardKey20.Height + 4</code>                                                                                                                                   |
| ZIndex      | <code>2</code>                                                                                                                                                                            |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Child Control  | Invitation Status2  |
| Child Control  | Full Name2          |
| Child Control  | Last Name2          |
| Child Control  | First Name2         |
| Parent Control | Employee\_DataCard1 |

## DataCardValue3

| Property                                                                                            | Value                                           |
| --------------------------------------------------------------------------------------------------- | ----------------------------------------------- |
| ![PowerApps\_CoreControls\_DatePickerCanvas](resources/PowerApps_CoreControls_DatePickerCanvas.png) | Type: PowerApps\_CoreControls\_DatePickerCanvas |

### Data

| Property         | Value                                                                                                                                                                                                                                                                       |
| ---------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(Parent.Required, Substitute(&quot;{0}. Required.&quot;, &quot;{0}&quot;, Parent.DisplayName), Parent.DisplayName)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| BasePaletteColor |                                                                                                                                                                                                                                                                             |
| EndDate          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Date(Year(Today())+100, 12, 31)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                      |
| FontColor        |                                                                                                                                                                                                                                                                             |
| SelectedDate     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Default</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                       |
| StartDate        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Date(1900, 1, 1)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                     |
| ValidationState  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(IsBlank(Parent.Error), &quot;None&quot;, &quot;Error&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                       |

### Design

| Property    | Value                                                                                                                                                                                     |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;">DisplayMode.Edit</td></tr></table> |
| Height      | <code>32</code>                                                                                                                                                                           |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 48</code><td style="background-color:#ffcccc; width:50%;">320</td></tr></table>               |
| X           | <code>24</code>                                                                                                                                                                           |
| Y           | <code>DataCardKey3.Y + DataCardKey3.Height + 4</code>                                                                                                                                     |
| ZIndex      | <code>2</code>                                                                                                                                                                            |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Parent Control | From\_DataCard1 |

## DataCardValue4

| Property                                                                                            | Value                                           |
| --------------------------------------------------------------------------------------------------- | ----------------------------------------------- |
| ![PowerApps\_CoreControls\_DatePickerCanvas](resources/PowerApps_CoreControls_DatePickerCanvas.png) | Type: PowerApps\_CoreControls\_DatePickerCanvas |

### Data

| Property         | Value                                                                                                                                                                                                                                                                       |
| ---------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(Parent.Required, Substitute(&quot;{0}. Required.&quot;, &quot;{0}&quot;, Parent.DisplayName), Parent.DisplayName)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| BasePaletteColor |                                                                                                                                                                                                                                                                             |
| EndDate          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Date(Year(Today())+100, 12, 31)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                      |
| FontColor        |                                                                                                                                                                                                                                                                             |
| SelectedDate     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Default</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                       |
| StartDate        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Date(1900, 1, 1)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                     |
| ValidationState  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(IsBlank(Parent.Error), &quot;None&quot;, &quot;Error&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                       |

### Design

| Property    | Value                                                                                                                                                                                     |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;">DisplayMode.Edit</td></tr></table> |
| Height      | <code>32</code>                                                                                                                                                                           |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 48</code><td style="background-color:#ffcccc; width:50%;">320</td></tr></table>               |
| X           | <code>24</code>                                                                                                                                                                           |
| Y           | <code>DataCardKey4.Y + DataCardKey4.Height + 4</code>                                                                                                                                     |
| ZIndex      | <code>2</code>                                                                                                                                                                            |

### Child & Parent Controls

| Property       | Value         |
| -------------- | ------------- |
| Parent Control | To\_DataCard1 |

## DataCardValue5

| Property                                                                                          | Value                                          |
| ------------------------------------------------------------------------------------------------- | ---------------------------------------------- |
| ![PowerApps\_CoreControls\_TextInputCanvas](resources/PowerApps_CoreControls_TextInputCanvas.png) | Type: PowerApps\_CoreControls\_TextInputCanvas |

### Data

| Property         | Value                                                                                                                                                                                                                                                                       |
| ---------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(Parent.Required, Substitute(&quot;{0}. Required.&quot;, &quot;{0}&quot;, Parent.DisplayName), Parent.DisplayName)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| BasePaletteColor |                                                                                                                                                                                                                                                                             |
| FontColor        |                                                                                                                                                                                                                                                                             |
| ValidationState  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(IsBlank(Parent.Error), &quot;None&quot;, &quot;Error&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                       |
| Value            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Default</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                       |

### Design

| Property    | Value                                                                                                                                                                                     |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;">DisplayMode.Edit</td></tr></table> |
| Height      | <code>32</code>                                                                                                                                                                           |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 48</code><td style="background-color:#ffcccc; width:50%;">320</td></tr></table>               |
| X           | <code>24</code>                                                                                                                                                                           |
| Y           | <code>DataCardKey5.Y + DataCardKey5.Height + 4</code>                                                                                                                                     |
| ZIndex      | <code>2</code>                                                                                                                                                                            |

### Child & Parent Controls

| Property       | Value            |
| -------------- | ---------------- |
| Parent Control | Hours\_DataCard1 |

## DataCardValue6

| Property                                                                                          | Value                                          |
| ------------------------------------------------------------------------------------------------- | ---------------------------------------------- |
| ![PowerApps\_CoreControls\_TextInputCanvas](resources/PowerApps_CoreControls_TextInputCanvas.png) | Type: PowerApps\_CoreControls\_TextInputCanvas |

### Data

| Property         | Value                                                                                                                                                                                                                                                                       |
| ---------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(Parent.Required, Substitute(&quot;{0}. Required.&quot;, &quot;{0}&quot;, Parent.DisplayName), Parent.DisplayName)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| BasePaletteColor |                                                                                                                                                                                                                                                                             |
| FontColor        |                                                                                                                                                                                                                                                                             |
| ValidationState  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(IsBlank(Parent.Error), &quot;None&quot;, &quot;Error&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                       |
| Value            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Default</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                       |

### Design

| Property    | Value                                                                                                                                                                                     |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;">DisplayMode.Edit</td></tr></table> |
| Height      | <code>32</code>                                                                                                                                                                           |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 48</code><td style="background-color:#ffcccc; width:50%;">320</td></tr></table>               |
| X           | <code>24</code>                                                                                                                                                                           |
| Y           | <code>DataCardKey6.Y + DataCardKey6.Height + 4</code>                                                                                                                                     |
| ZIndex      | <code>2</code>                                                                                                                                                                            |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Parent Control | Days\_DataCard1 |

## DataCardValue7

| Property                                                                                          | Value                                          |
| ------------------------------------------------------------------------------------------------- | ---------------------------------------------- |
| ![PowerApps\_CoreControls\_TextInputCanvas](resources/PowerApps_CoreControls_TextInputCanvas.png) | Type: PowerApps\_CoreControls\_TextInputCanvas |

### Data

| Property         | Value                                                                                                                                                                                                                 |
| ---------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayName</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                             |
| BasePaletteColor |                                                                                                                                                                                                                       |
| FontColor        |                                                                                                                                                                                                                       |
| Mode             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextInputCanvas.Mode&#39;.Multiline</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                       |
| Required         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Required</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                |
| ValidationState  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(IsBlank(Parent.Error), &quot;None&quot;, &quot;Error&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Value            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Default</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                 |

### Design

| Property    | Value                                                                                                                                                                                   |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.View</code><td style="background-color:#ffcccc; width:50%;">DisplayMode.Edit</td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>80</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                             |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 48</code><td style="background-color:#ffcccc; width:50%;">320</td></tr></table>             |
| X           | <code>24</code>                                                                                                                                                                         |
| Y           | <code>DataCardKey7.Y + DataCardKey7.Height + 4</code>                                                                                                                                   |
| ZIndex      | <code>2</code>                                                                                                                                                                          |

### Child & Parent Controls

| Property       | Value                     |
| -------------- | ------------------------- |
| Parent Control | Approval Notes\_DataCard2 |

## DataCardValue8

| Property                                                                                          | Value                                          |
| ------------------------------------------------------------------------------------------------- | ---------------------------------------------- |
| ![PowerApps\_CoreControls\_TextInputCanvas](resources/PowerApps_CoreControls_TextInputCanvas.png) | Type: PowerApps\_CoreControls\_TextInputCanvas |

### Data

| Property         | Value                                                                                                                                                                                                                 |
| ---------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayName</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                             |
| BasePaletteColor |                                                                                                                                                                                                                       |
| FontColor        |                                                                                                                                                                                                                       |
| Mode             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextInputCanvas.Mode&#39;.Multiline</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                       |
| Required         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Required</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                |
| ValidationState  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(IsBlank(Parent.Error), &quot;None&quot;, &quot;Error&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Value            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Default</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                 |

### Design

| Property    | Value                                                                                                                                                                                     |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;">DisplayMode.Edit</td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>80</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                               |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 48</code><td style="background-color:#ffcccc; width:50%;">320</td></tr></table>               |
| X           | <code>24</code>                                                                                                                                                                           |
| Y           | <code>DataCardKey8.Y + DataCardKey8.Height + 4</code>                                                                                                                                     |
| ZIndex      | <code>2</code>                                                                                                                                                                            |

### Child & Parent Controls

| Property       | Value             |
| -------------- | ----------------- |
| Parent Control | Detail\_DataCard1 |

## DataCardValue9

| Property                                                                                        | Value                                         |
| ----------------------------------------------------------------------------------------------- | --------------------------------------------- |
| ![PowerApps\_CoreControls\_ComboboxCanvas](resources/PowerApps_CoreControls_ComboboxCanvas.png) | Type: PowerApps\_CoreControls\_ComboboxCanvas |

### Data

| Property             | Value                                                                                                                                                                                                                                                                       |
| -------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(Parent.Required, Substitute(&quot;{0}. Required.&quot;, &quot;{0}&quot;, Parent.DisplayName), Parent.DisplayName)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| DefaultSelectedItems | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>[Parent.Default]</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                     |
| Items                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Choices(&#39;Leave Status (Leave Requests)&#39;)</code><td style="background-color:#ffcccc; width:50%;">["Item 1", "Item 2", "Item 3"]</td></tr></table>                                       |
| ValidationState      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(IsBlank(Parent.Error), &quot;None&quot;, &quot;Error&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                       |

### Design

| Property    | Value                                                                                                                                                                                   |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.View</code><td style="background-color:#ffcccc; width:50%;">DisplayMode.Edit</td></tr></table> |
| Height      | <code>32</code>                                                                                                                                                                         |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 48</code><td style="background-color:#ffcccc; width:50%;">320</td></tr></table>             |
| X           | <code>24</code>                                                                                                                                                                         |
| Y           | <code>DataCardKey9.Y + DataCardKey9.Height + 4</code>                                                                                                                                   |
| ZIndex      | <code>2</code>                                                                                                                                                                          |

### Child & Parent Controls

| Property       | Value                   |
| -------------- | ----------------------- |
| Parent Control | Leave Status\_DataCard1 |

## Days\_DataCard1

| Property                                      | Value               |
| --------------------------------------------- | ------------------- |
| ![typedDataCard](resources/typedDataCard.png) | Type: typedDataCard |

### Data

| Property    | Value                                                                                                                                                                                                                                             |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DataField   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;ad_days&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                        |
| Default     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.Days</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                              |
| DisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataSourceInfo([@&#39;Leave Requests&#39;],DataSourceInfo.DisplayName,&quot;ad_days&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Required    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                      |
| Update      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Value(DataCardValue6.Value)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                |

### Design

| Property    | Value                                                                                                                                                                     |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>70</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>379</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X           | <code>1</code>                                                                                                                                                            |
| Y           | <code>2</code>                                                                                                                                                            |
| ZIndex      | <code>2</code>                                                                                                                                                            |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                   |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Child Control  | StarVisible6   |
| Child Control  | DataCardKey6   |
| Child Control  | DataCardValue6 |
| Child Control  | ErrorMessage6  |
| Parent Control | Form1\_1       |

## Detail\_DataCard1

| Property                                      | Value               |
| --------------------------------------------- | ------------------- |
| ![typedDataCard](resources/typedDataCard.png) | Type: typedDataCard |

### Data

| Property    | Value                                                                                                                                                                                                                                               |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DataField   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;ad_detail&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                        |
| Default     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.Detail</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                              |
| DisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataSourceInfo([@&#39;Leave Requests&#39;],DataSourceInfo.DisplayName,&quot;ad_detail&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Required    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                        |
| Update      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataCardValue8.Value</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                         |

### Design

| Property    | Value                                                                                                                                                                     |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>118</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>758</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X           | <code>0</code>                                                                                                                                                            |
| Y           | <code>3</code>                                                                                                                                                            |
| ZIndex      | <code>2</code>                                                                                                                                                            |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                   |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Child Control  | StarVisible8   |
| Child Control  | DataCardKey8   |
| Child Control  | DataCardValue8 |
| Child Control  | ErrorMessage8  |
| Parent Control | Form1\_1       |

## Employee\_DataCard1

| Property                                      | Value               |
| --------------------------------------------- | ------------------- |
| ![typedDataCard](resources/typedDataCard.png) | Type: typedDataCard |

### Data

| Property    | Value                                                                                                                                                                                                                                                 |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DataField   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;ad_Employee&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                        |
| Default     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.Employee</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                              |
| DisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataSourceInfo([@&#39;Leave Requests&#39;],DataSourceInfo.DisplayName,&quot;ad_Employee&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Required    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                          |
| Update      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataCardValue20.Selected</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                       |

### Design

| Property    | Value                                                                                                                                                                     |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>70</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>379</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X           | <code>0</code>                                                                                                                                                            |
| Y           | <code>0</code>                                                                                                                                                            |
| ZIndex      | <code>1</code>                                                                                                                                                            |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                   |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Child Control  | DataCardKey20   |
| Child Control  | DataCardValue20 |
| Parent Control | Form1\_1        |

## ErrorMessage3

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                               |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FontColor |                                                                                                                                                                     |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Error</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Wrap      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>         |

### Design

| Property    | Value                                                                                                                                                                                                                   |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                                                                           |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                                                             |
| Visible     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>And(!IsBlank(Parent.Error), Parent.DisplayMode=DisplayMode.Edit)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 48</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table>                                              |
| X           | <code>24</code>                                                                                                                                                                                                         |
| Y           | <code>DataCardValue3.Y + DataCardValue3.Height</code>                                                                                                                                                                   |
| ZIndex      | <code>3</code>                                                                                                                                                                                                          |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Parent Control | From\_DataCard1 |

## ErrorMessage4

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                               |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FontColor |                                                                                                                                                                     |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Error</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Wrap      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>         |

### Design

| Property    | Value                                                                                                                                                                                                                   |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                                                                           |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                                                             |
| Visible     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>And(!IsBlank(Parent.Error), Parent.DisplayMode=DisplayMode.Edit)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 48</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table>                                              |
| X           | <code>24</code>                                                                                                                                                                                                         |
| Y           | <code>DataCardValue4.Y + DataCardValue4.Height</code>                                                                                                                                                                   |
| ZIndex      | <code>3</code>                                                                                                                                                                                                          |

### Child & Parent Controls

| Property       | Value         |
| -------------- | ------------- |
| Parent Control | To\_DataCard1 |

## ErrorMessage5

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                               |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FontColor |                                                                                                                                                                     |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Error</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Wrap      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>         |

### Design

| Property    | Value                                                                                                                                                                                                                   |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                                                                           |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                                                             |
| Visible     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>And(!IsBlank(Parent.Error), Parent.DisplayMode=DisplayMode.Edit)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 48</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table>                                              |
| X           | <code>24</code>                                                                                                                                                                                                         |
| Y           | <code>DataCardValue5.Y + DataCardValue5.Height</code>                                                                                                                                                                   |
| ZIndex      | <code>3</code>                                                                                                                                                                                                          |

### Child & Parent Controls

| Property       | Value            |
| -------------- | ---------------- |
| Parent Control | Hours\_DataCard1 |

## ErrorMessage6

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                               |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FontColor |                                                                                                                                                                     |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Error</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Wrap      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>         |

### Design

| Property    | Value                                                                                                                                                                                                                   |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                                                                           |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                                                             |
| Visible     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>And(!IsBlank(Parent.Error), Parent.DisplayMode=DisplayMode.Edit)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 48</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table>                                              |
| X           | <code>24</code>                                                                                                                                                                                                         |
| Y           | <code>DataCardValue6.Y + DataCardValue6.Height</code>                                                                                                                                                                   |
| ZIndex      | <code>3</code>                                                                                                                                                                                                          |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Parent Control | Days\_DataCard1 |

## ErrorMessage7

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                               |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FontColor |                                                                                                                                                                     |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Error</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Wrap      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>         |

### Design

| Property    | Value                                                                                                                                                                                                                   |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                                                                           |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                                                             |
| Visible     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>And(!IsBlank(Parent.Error), Parent.DisplayMode=DisplayMode.Edit)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 48</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table>                                              |
| X           | <code>24</code>                                                                                                                                                                                                         |
| Y           | <code>DataCardValue7.Y + DataCardValue7.Height</code>                                                                                                                                                                   |
| ZIndex      | <code>3</code>                                                                                                                                                                                                          |

### Child & Parent Controls

| Property       | Value                     |
| -------------- | ------------------------- |
| Parent Control | Approval Notes\_DataCard2 |

## ErrorMessage8

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                               |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FontColor |                                                                                                                                                                     |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Error</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Wrap      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>         |

### Design

| Property    | Value                                                                                                                                                                                                                   |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                                                                           |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                                                             |
| Visible     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>And(!IsBlank(Parent.Error), Parent.DisplayMode=DisplayMode.Edit)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 48</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table>                                              |
| X           | <code>24</code>                                                                                                                                                                                                         |
| Y           | <code>DataCardValue8.Y + DataCardValue8.Height</code>                                                                                                                                                                   |
| ZIndex      | <code>3</code>                                                                                                                                                                                                          |

### Child & Parent Controls

| Property       | Value             |
| -------------- | ----------------- |
| Parent Control | Detail\_DataCard1 |

## ErrorMessage9

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                               |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FontColor |                                                                                                                                                                     |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Error</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Wrap      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>         |

### Design

| Property    | Value                                                                                                                                                                                                                   |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                                                                           |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                                                             |
| Visible     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>And(!IsBlank(Parent.Error), Parent.DisplayMode=DisplayMode.Edit)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 48</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table>                                              |
| X           | <code>24</code>                                                                                                                                                                                                         |
| Y           | <code>DataCardValue9.Y + DataCardValue9.Height</code>                                                                                                                                                                   |
| ZIndex      | <code>3</code>                                                                                                                                                                                                          |

### Child & Parent Controls

| Property       | Value                   |
| -------------- | ----------------------- |
| Parent Control | Leave Status\_DataCard1 |

## First Name1

| Property                                    | Value              |
| ------------------------------------------- | ------------------ |
| ![pcfDataField](resources/pcfDataField.png) | Type: pcfDataField |

### Data

| Property         | Value                                                                                                                                                                            |
| ---------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FieldDisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;First Name&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>    |
| FieldName        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;firstname&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| FieldType        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;s&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>             |
| FieldVariantName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;textualColumn&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Order            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>2</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |

### Design

| Property | Value                                                                                                                                                      |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Height   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>100</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>100</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| X        | <code>0</code>                                                                                                                                             |
| Y        | <code>0</code>                                                                                                                                             |
| ZIndex   | <code>19</code>                                                                                                                                            |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Parent Control | DataCardValue19 |

## First Name2

| Property                                    | Value              |
| ------------------------------------------- | ------------------ |
| ![pcfDataField](resources/pcfDataField.png) | Type: pcfDataField |

### Data

| Property         | Value                                                                                                                                                                            |
| ---------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FieldDisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;First Name&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>    |
| FieldName        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;firstname&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| FieldType        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;s&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>             |
| FieldVariantName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;textualColumn&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Order            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>2</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |

### Design

| Property | Value                                                                                                                                                      |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Height   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>100</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>100</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| X        | <code>0</code>                                                                                                                                             |
| Y        | <code>0</code>                                                                                                                                             |
| ZIndex   | <code>25</code>                                                                                                                                            |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Parent Control | DataCardValue20 |

## Form1\_1

| Property                    | Value      |
| --------------------------- | ---------- |
| ![form](resources/form.png) | Type: form |

### Data

| Property         | Value                                                                                                                                                                           |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DataSource       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;Leave Requests&#39;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| DefaultMode      | <code>FormMode.Edit</code>                                                                                                                                                      |
| Item             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>selectedItem</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>             |
| UseFluentV9Cards | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                     |

### Design

| Property        | Value                                                                                                                                                          |
| --------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AcceptsFocus    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>    |
| BorderStyle     | <code>BorderStyle.Solid</code>                                                                                                                                 |
| Height          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>490</code><td style="background-color:#ffcccc; width:50%;">500</td></tr></table>  |
| NumberOfColumns | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>2</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>       |
| Width           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>1102</code><td style="background-color:#ffcccc; width:50%;">800</td></tr></table> |
| X               | <code>252</code>                                                                                                                                               |
| Y               | <code>126</code>                                                                                                                                               |
| ZIndex          | <code>1</code>                                                                                                                                                 |

### Color Properties

| Property           | Value                                                                                                              |
| ------------------ | ------------------------------------------------------------------------------------------------------------------ |
| BorderColor        | <table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table> |
| Fill               | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>    |
| FocusedBorderColor | <code>Self.BorderColor</code>                                                                                      |

### Child & Parent Controls

| Property       | Value                     |
| -------------- | ------------------------- |
| Child Control  | Employee\_DataCard1       |
| Child Control  | Leave Type\_DataCard1     |
| Child Control  | From\_DataCard1           |
| Child Control  | To\_DataCard1             |
| Child Control  | Hours\_DataCard1          |
| Child Control  | Days\_DataCard1           |
| Child Control  | Detail\_DataCard1         |
| Child Control  | Manager\_DataCard1        |
| Child Control  | Leave Status\_DataCard1   |
| Child Control  | Approval Notes\_DataCard2 |
| Parent Control | MainContainer1\_3         |

## From\_DataCard1

| Property                                      | Value               |
| --------------------------------------------- | ------------------- |
| ![typedDataCard](resources/typedDataCard.png) | Type: typedDataCard |

### Data

| Property    | Value                                                                                                                                                                                                                                             |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DataField   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;ad_from&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                        |
| Default     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.From</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                              |
| DisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataSourceInfo([@&#39;Leave Requests&#39;],DataSourceInfo.DisplayName,&quot;ad_from&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Required    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                      |
| Update      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataCardValue3.SelectedDate</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                |

### Design

| Property    | Value                                                                                                                                                                     |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>70</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>379</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X           | <code>0</code>                                                                                                                                                            |
| Y           | <code>1</code>                                                                                                                                                            |
| ZIndex      | <code>2</code>                                                                                                                                                            |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                   |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Child Control  | StarVisible3   |
| Child Control  | DataCardKey3   |
| Child Control  | DataCardValue3 |
| Child Control  | ErrorMessage3  |
| Parent Control | Form1\_1       |

## Full Name1

| Property                                    | Value              |
| ------------------------------------------- | ------------------ |
| ![pcfDataField](resources/pcfDataField.png) | Type: pcfDataField |

### Data

| Property         | Value                                                                                                                                                                            |
| ---------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FieldDisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Full Name&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| FieldName        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;fullname&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>      |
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
| ZIndex   | <code>17</code>                                                                                                                                            |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Parent Control | DataCardValue19 |

## Full Name2

| Property                                    | Value              |
| ------------------------------------------- | ------------------ |
| ![pcfDataField](resources/pcfDataField.png) | Type: pcfDataField |

### Data

| Property         | Value                                                                                                                                                                            |
| ---------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FieldDisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Full Name&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| FieldName        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;fullname&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>      |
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
| ZIndex   | <code>23</code>                                                                                                                                            |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Parent Control | DataCardValue20 |

## galleryTemplate7\_2

| Property                                          | Value                 |
| ------------------------------------------------- | --------------------- |
| ![galleryTemplate](resources/galleryTemplate.png) | Type: galleryTemplate |

### Design

| Property     | Value                                                                                                                                                                                                                                                                                                                                |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| TemplateFill | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value                |
| -------------- | -------------------- |
| Parent Control | ReviewersGallery1\_1 |

## Header1\_12

| Property                        | Value        |
| ------------------------------- | ------------ |
| ![Header](resources/Header.png) | Type: Header |

### Behavior

| Property     | Value              |
| ------------ | ------------------ |
| OnSelectLogo | <code>false</code> |

### Data

| Property         | Value                                                                                                                                                                                                   |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BasePaletteColor |                                                                                                                                                                                                         |
| FontColor        |                                                                                                                                                                                                         |
| Logo             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>stickeromgunicorn</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                |
| Title            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Request Details&quot;</code><td style="background-color:#ffcccc; width:50%;">App.ActiveScreen.Name</td></tr></table> |
| TitleFontSize    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>26</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                               |
| UserEmail        | <code>User().Email</code>                                                                                                                                                                               |
| UserImage        | <code>User().Image</code>                                                                                                                                                                               |
| UserName         | <code>User().FullName</code>                                                                                                                                                                            |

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
| Parent Control | HeaderContainer1\_3 |

## HeaderContainer1\_3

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
| Child Control  | Header1\_12         |
| Parent Control | ScreenContainer1\_3 |

## Hours\_DataCard1

| Property                                      | Value               |
| --------------------------------------------- | ------------------- |
| ![typedDataCard](resources/typedDataCard.png) | Type: typedDataCard |

### Data

| Property    | Value                                                                                                                                                                                                                                              |
| ----------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DataField   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;ad_hours&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                        |
| Default     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.Hours</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                              |
| DisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataSourceInfo([@&#39;Leave Requests&#39;],DataSourceInfo.DisplayName,&quot;ad_hours&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Required    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                       |
| Update      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Value(DataCardValue5.Value)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                 |

### Design

| Property    | Value                                                                                                                                                                     |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>70</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>379</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X           | <code>0</code>                                                                                                                                                            |
| Y           | <code>2</code>                                                                                                                                                            |
| ZIndex      | <code>2</code>                                                                                                                                                            |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                   |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Child Control  | StarVisible5   |
| Child Control  | DataCardKey5   |
| Child Control  | DataCardValue5 |
| Child Control  | ErrorMessage5  |
| Parent Control | Form1\_1       |

## Invitation Status1

| Property                                    | Value              |
| ------------------------------------------- | ------------------ |
| ![pcfDataField](resources/pcfDataField.png) | Type: pcfDataField |

### Data

| Property         | Value                                                                                                                                                                                |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| FieldDisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Invitation Status&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| FieldName        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;invitestatuscode&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| FieldType        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;l&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| FieldVariantName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;textualColumn&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| Order            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                             |

### Design

| Property | Value                                                                                                                                                      |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Height   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>100</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>100</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| X        | <code>0</code>                                                                                                                                             |
| Y        | <code>0</code>                                                                                                                                             |
| ZIndex   | <code>16</code>                                                                                                                                            |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Parent Control | DataCardValue19 |

## Invitation Status2

| Property                                    | Value              |
| ------------------------------------------- | ------------------ |
| ![pcfDataField](resources/pcfDataField.png) | Type: pcfDataField |

### Data

| Property         | Value                                                                                                                                                                                |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| FieldDisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Invitation Status&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| FieldName        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;invitestatuscode&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| FieldType        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;l&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| FieldVariantName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;textualColumn&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| Order            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                             |

### Design

| Property | Value                                                                                                                                                      |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Height   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>100</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>100</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| X        | <code>0</code>                                                                                                                                             |
| Y        | <code>0</code>                                                                                                                                             |
| ZIndex   | <code>22</code>                                                                                                                                            |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Parent Control | DataCardValue20 |

## Last Name1

| Property                                    | Value              |
| ------------------------------------------- | ------------------ |
| ![pcfDataField](resources/pcfDataField.png) | Type: pcfDataField |

### Data

| Property         | Value                                                                                                                                                                            |
| ---------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FieldDisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Last Name&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| FieldName        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;lastname&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>      |
| FieldType        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;s&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>             |
| FieldVariantName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;textualColumn&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Order            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>3</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |

### Design

| Property | Value                                                                                                                                                      |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Height   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>100</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>100</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| X        | <code>0</code>                                                                                                                                             |
| Y        | <code>0</code>                                                                                                                                             |
| ZIndex   | <code>18</code>                                                                                                                                            |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Parent Control | DataCardValue19 |

## Last Name2

| Property                                    | Value              |
| ------------------------------------------- | ------------------ |
| ![pcfDataField](resources/pcfDataField.png) | Type: pcfDataField |

### Data

| Property         | Value                                                                                                                                                                            |
| ---------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FieldDisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Last Name&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>     |
| FieldName        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;lastname&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>      |
| FieldType        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;s&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>             |
| FieldVariantName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;textualColumn&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Order            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>3</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |

### Design

| Property | Value                                                                                                                                                      |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Height   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>100</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>100</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| X        | <code>0</code>                                                                                                                                             |
| Y        | <code>0</code>                                                                                                                                             |
| ZIndex   | <code>24</code>                                                                                                                                            |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Parent Control | DataCardValue20 |

## Leave Status\_DataCard1

| Property                                      | Value               |
| --------------------------------------------- | ------------------- |
| ![typedDataCard](resources/typedDataCard.png) | Type: typedDataCard |

### Data

| Property    | Value                                                                                                                                                                                                                                                    |
| ----------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DataField   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;ad_leavestatus&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                        |
| Default     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.&#39;Leave Status&#39;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                   |
| DisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataSourceInfo([@&#39;Leave Requests&#39;],DataSourceInfo.DisplayName,&quot;ad_leavestatus&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Required    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                             |
| Update      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataCardValue9.Selected.Value</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                     |

### Design

| Property    | Value                                                                                                                                                                     |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>70</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>379</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X           | <code>1</code>                                                                                                                                                            |
| Y           | <code>4</code>                                                                                                                                                            |
| ZIndex      | <code>2</code>                                                                                                                                                            |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                   |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Child Control  | StarVisible9   |
| Child Control  | DataCardKey9   |
| Child Control  | DataCardValue9 |
| Child Control  | ErrorMessage9  |
| Parent Control | Form1\_1       |

## Leave Type\_DataCard1

| Property                                      | Value               |
| --------------------------------------------- | ------------------- |
| ![typedDataCard](resources/typedDataCard.png) | Type: typedDataCard |

### Data

| Property    | Value                                                                                                                                                                                                                                                  |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| DataField   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;ad_LeaveType&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                        |
| Default     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.&#39;Leave Type&#39;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                   |
| DisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataSourceInfo([@&#39;Leave Requests&#39;],DataSourceInfo.DisplayName,&quot;ad_LeaveType&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Required    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                           |
| Update      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataCardValue18.Selected</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                        |

### Design

| Property    | Value                                                                                                                                                                     |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>70</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>379</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X           | <code>1</code>                                                                                                                                                            |
| Y           | <code>0</code>                                                                                                                                                            |
| ZIndex      | <code>1</code>                                                                                                                                                            |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                   |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Child Control  | DataCardKey18   |
| Child Control  | DataCardValue18 |
| Parent Control | Form1\_1        |

## MainContainer1\_3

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
| PaddingBottom        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>20</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                         |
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
| Child Control  | Form1\_1            |
| Child Control  | Container2          |
| Parent Control | BottomContainer1\_3 |

## Manager\_DataCard1

| Property                                      | Value               |
| --------------------------------------------- | ------------------- |
| ![typedDataCard](resources/typedDataCard.png) | Type: typedDataCard |

### Data

| Property    | Value                                                                                                                                                                                                                                                |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DataField   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;ad_Manager&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                        |
| Default     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.Manager</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                              |
| DisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataSourceInfo([@&#39;Leave Requests&#39;],DataSourceInfo.DisplayName,&quot;ad_Manager&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Required    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                         |
| Update      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataCardValue19.Selected</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                      |

### Design

| Property    | Value                                                                                                                                                                     |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>70</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>379</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X           | <code>0</code>                                                                                                                                                            |
| Y           | <code>4</code>                                                                                                                                                            |
| ZIndex      | <code>1</code>                                                                                                                                                            |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                   |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Child Control  | DataCardKey19   |
| Child Control  | DataCardValue19 |
| Parent Control | Form1\_1        |

## name1\_7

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
| Parent Control | TabList1\_7 |

## RectangleShape1\_1

| Property                              | Value           |
| ------------------------------------- | --------------- |
| ![rectangle](resources/rectangle.png) | Type: rectangle |

### Behavior

| Property | Value                                                                                                                                                                 |
| -------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Select(Parent)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                                                                                                                                                                                |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderStyle            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                             |
| BorderThickness        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                             |
| DisplayMode            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Disabled</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                          |
| FocusedBorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>2</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                             |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(ThisItem.Step = 1, Parent.TemplateHeight - BadgeStatus1_1.Height - BadgeStatus1_1.Y, ThisItem.Step &lt;&gt; Parent.AllItemsCount, Parent.TemplateHeight, BadgeStatus1_1.Y)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>2</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                             |
| X                      | <code>BadgeStatus1_1.X + (BadgeStatus1_1.Width / 2)</code>                                                                                                                                                                                                                                                                           |
| Y                      | <code>If(ThisItem.Step = 1, BadgeStatus1_1.Height + BadgeStatus1_1.Y, 0)</code>                                                                                                                                                                                                                                                      |
| ZIndex                 | <code>12</code>                                                                                                                                                                                                                                                                                                                      |

### Color Properties

| Property           | Value                                                                                                                                                                                                                                                                                                                                      |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |
| DisabledFill       | <code>RectangleShape1_1.Fill</code>                                                                                                                                                                                                                                                                                                        |
| Fill               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(214, 221, 224, 1)</td></tr><tr><td style="background-color:#D6DDE0"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| FocusedBorderColor | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                              |
| HoverFill          | <code>RectangleShape1_1.Fill</code>                                                                                                                                                                                                                                                                                                        |
| PressedFill        | <code>RectangleShape1_1.Fill</code>                                                                                                                                                                                                                                                                                                        |

### Child & Parent Controls

| Property       | Value                |
| -------------- | -------------------- |
| Parent Control | ReviewersGallery1\_1 |

## ReviewerNameText1\_1

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                                              |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| FontColor |                                                                                                                                                                                                                    |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.Name</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                               |
| Weight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(ThisItem.Current, &quot;Bold&quot;, &quot;Regular&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property    | Value                                                                                                                                                        |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>26</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>  |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>147</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>BadgeStatus1_1.X + BadgeStatus1_1.Width + 10</code>                                                                                                    |
| Y           | <code>BadgeStatus1_1.Y</code>                                                                                                                                |
| ZIndex      | <code>14</code>                                                                                                                                              |

### Child & Parent Controls

| Property       | Value                |
| -------------- | -------------------- |
| Parent Control | ReviewersGallery1\_1 |

## ReviewersGallery1\_1

| Property                          | Value         |
| --------------------------------- | ------------- |
| ![gallery](resources/gallery.png) | Type: gallery |

### Data

| Property        | Value                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Reviewers gallery&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| Items           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><pre><code>[<br>    {<br>        Step: 1,<br>        Name: &quot;Request Submitted&quot;,<br>        Title: Text(<br>            selectedItem.&#39;Created On&#39;,<br>            DateTimeFormat.ShortDate<br>        ),<br>        Status: &quot;Approved&quot;<br>    },<br>    {<br>        Step: 2,<br>        Name: &quot;Pending Approval&quot;,<br>        Title: Text(<br>            selectedItem.&#39;Modified On&#39;,<br>            DateTimeFormat.ShortDate<br>        ),<br>        Status: &quot;Pending&quot;,<br>        Current: If(<br>            selectedItem.&#39;Leave Status&#39; = &#39;Leave Status (Leave Requests)&#39;.&#39;Pending Manager Approval&#39;,<br>            true,<br>            false<br>        )<br>    },<br>    Switch(<br>        selectedItem.&#39;Leave Status&#39;,<br>        &#39;Leave Status (Leave Requests)&#39;.Approved,<br>        {<br>            Step: 3,<br>            Name: &quot;Approved&quot;,<br>            Title: &quot;Title&quot;,<br>            Status: &quot;Approved&quot;,<br>            Current: If(<br>                selectedItem.&#39;Leave Status&#39; = &#39;Leave Status (Leave Requests)&#39;.Approved,<br>                true,<br>                false<br>            )<br>        },<br>        &#39;Leave Status (Leave Requests)&#39;.Rejected,<br>        {<br>            Step: 3,<br>            Name: &quot;Rejected&quot;,<br>            Title: &quot;Title&quot;,<br>            Status: &quot;Denied&quot;,<br>            Current: If(<br>                selectedItem.&#39;Leave Status&#39; = &#39;Leave Status (Leave Requests)&#39;.Rejected,<br>                true,<br>                false<br>            )<br>        },<br>        {<br>            Step: 3,<br>            Name: &quot;Approval&quot;,<br>            Title: &quot;Pending&quot;,<br>            Status: &quot;Not Started&quot;<br>        }<br>    )<br>]</code></pre><td style="background-color:#ffcccc; width:50%;">CustomGallerySample</td></tr></table> |
| WrapCount       | <code>1</code>                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |

### Design

| Property            | Value                                                                                                                                                                                                                            |
| ------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle         | <code>BorderStyle.Solid</code>                                                                                                                                                                                                   |
| DelayItemLoading    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                      |
| DisplayMode         | <code>DisplayMode.Edit</code>                                                                                                                                                                                                    |
| Height              | <code>575</code>                                                                                                                                                                                                                 |
| Layout              | <code>Layout.Vertical</code>                                                                                                                                                                                                     |
| LoadingSpinner      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LoadingSpinner.Data</code><td style="background-color:#ffcccc; width:50%;">LoadingSpinner.None</td></tr></table>                                    |
| LoadingSpinnerColor | <code>Self.BorderColor</code>                                                                                                                                                                                                    |
| TabIndex            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                         |
| TemplatePadding     | <code>0</code>                                                                                                                                                                                                                   |
| TemplateSize        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(EditScreen.Size = ScreenSize.Small, 80, 140)</code><td style="background-color:#ffcccc; width:50%;">Min(160, Self.Height - 60)</td></tr></table> |
| Transition          | <code>Transition.None</code>                                                                                                                                                                                                     |
| Width               | <code>640</code>                                                                                                                                                                                                                 |
| X                   | <code>0</code>                                                                                                                                                                                                                   |
| Y                   | <code>0</code>                                                                                                                                                                                                                   |
| ZIndex              | <code>11</code>                                                                                                                                                                                                                  |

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

| Property       | Value                |
| -------------- | -------------------- |
| Child Control  | galleryTemplate7\_2  |
| Child Control  | RectangleShape1\_1   |
| Child Control  | BadgeStatus1\_1      |
| Child Control  | ReviewerNameText1\_1 |
| Child Control  | ReviewTypeText1\_1   |
| Parent Control | SidebarContainer2\_1 |

## ReviewersText1\_1

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                       |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Align&#39;.End</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>       |
| FontColor |                                                                                                                                                                                             |
| Size      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>20</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                   |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Reviewers&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| Weight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Weight&#39;.Semibold</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property    | Value                                                                                                                                                        |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                |
| Height      | <code>32</code>                                                                                                                                              |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>115</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>0</code>                                                                                                                                               |
| Y           | <code>0</code>                                                                                                                                               |
| ZIndex      | <code>10</code>                                                                                                                                              |

### Child & Parent Controls

| Property       | Value                |
| -------------- | -------------------- |
| Parent Control | SidebarContainer2\_1 |

## ReviewTypeText1\_1

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property      | Value                                                                                                                                                                                                              |
| ------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| FontColor     |                                                                                                                                                                                                                    |
| Text          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.Title</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                              |
| VerticalAlign | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.VerticalAlign&#39;.Top</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                      |
| Weight        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(ThisItem.Current, &quot;Bold&quot;, &quot;Regular&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property    | Value                                                                                                                                                        |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>63</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>  |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>135</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table> |
| X           | <code>ReviewerNameText1_1.X</code>                                                                                                                           |
| Y           | <code>ReviewerNameText1_1.Y + ReviewerNameText1_1.Height</code>                                                                                              |
| ZIndex      | <code>15</code>                                                                                                                                              |

### Child & Parent Controls

| Property       | Value                |
| -------------- | -------------------- |
| Parent Control | ReviewersGallery1\_1 |

## ScreenContainer1\_3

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
| Child Control  | HeaderContainer1\_3 |
| Child Control  | BottomContainer1\_3 |
| Parent Control | EditScreen          |

## SidebarContainer1\_3

| Property                                                                  | Value                             |
| ------------------------------------------------------------------------- | --------------------------------- |
| ![verticalAutoLayoutContainer](resources/verticalAutoLayoutContainer.png) | Type: verticalAutoLayoutContainer |

### Design

| Property             | Value                                                                                                                                                                                                          |
| -------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                       |
| ChildTabPriority     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                    |
| DisplayMode          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                        |
| DropShadow           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DropShadow.Light</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                        |
| Height               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(EditScreen.Size = ScreenSize.Small,80,Parent.Height)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                  |
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutDirection.Vertical</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                       |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                              |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Auto</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                         |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                     |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                     |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                   |
| PaddingLeft          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>20</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                      |
| PaddingTop           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>5</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                       |
| RadiusBottomLeft     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                       |
| RadiusBottomRight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                       |
| RadiusTopLeft        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                       |
| RadiusTopRight       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                       |
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>500</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                     |
| X                    | <code>0</code>                                                                                                                                                                                                 |
| Y                    | <code>0</code>                                                                                                                                                                                                 |
| ZIndex               | <code>4</code>                                                                                                                                                                                                 |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                      |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Child Control  | TabList1\_7         |
| Parent Control | BottomContainer1\_3 |

## SidebarContainer2\_1

| Property                                                                  | Value                             |
| ------------------------------------------------------------------------- | --------------------------------- |
| ![verticalAutoLayoutContainer](resources/verticalAutoLayoutContainer.png) | Type: verticalAutoLayoutContainer |

### Design

| Property             | Value                                                                                                                                                                                                      |
| -------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                   |
| ChildTabPriority     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                |
| DisplayMode          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                    |
| DropShadow           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DropShadow.None</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                     |
| Height               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>200</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                 |
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                              |
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutDirection.Vertical</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                            |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>16</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                  |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                          |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Auto</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                     |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                 |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                 |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                               |
| PaddingTop           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>15</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                  |
| RadiusBottomLeft     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                   |
| RadiusBottomRight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                   |
| RadiusTopLeft        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                   |
| RadiusTopRight       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                   |
| Visible              | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(EditScreen.Size = ScreenSize.Small, false, true)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>500</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                 |
| X                    | <code>0</code>                                                                                                                                                                                             |
| Y                    | <code>0</code>                                                                                                                                                                                             |
| ZIndex               | <code>6</code>                                                                                                                                                                                             |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                      |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value                |
| -------------- | -------------------- |
| Child Control  | ReviewersText1\_1    |
| Child Control  | ReviewersGallery1\_1 |
| Parent Control | BottomContainer1\_3  |

## Standard Hours3

| Property                                    | Value              |
| ------------------------------------------- | ------------------ |
| ![pcfDataField](resources/pcfDataField.png) | Type: pcfDataField |

### Data

| Property         | Value                                                                                                                                                                               |
| ---------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FieldDisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Standard Hours&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>   |
| FieldName        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;ad_standardhours&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| FieldType        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;n&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| FieldVariantName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;textualColumn&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>    |
| Order            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>2</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                            |

### Design

| Property | Value                                                                                                                                                      |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Height   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>100</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>100</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| X        | <code>0</code>                                                                                                                                             |
| Y        | <code>0</code>                                                                                                                                             |
| ZIndex   | <code>20</code>                                                                                                                                            |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Parent Control | DataCardValue18 |

## StarVisible3

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                    |
| --------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Align&#39;.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| FontColor |                                                                                                                                                                                          |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;*&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                     |

### Design

| Property    | Value                                                                                                                                                                                                            |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                                                                    |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                                                      |
| Visible     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>And(Parent.Required, Parent.DisplayMode=DisplayMode.Edit)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table>                                                      |
| X           | <code>0</code>                                                                                                                                                                                                   |
| Y           | <code>DataCardKey3.Y</code>                                                                                                                                                                                      |
| ZIndex      | <code>4</code>                                                                                                                                                                                                   |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Parent Control | From\_DataCard1 |

## StarVisible4

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                    |
| --------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Align&#39;.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| FontColor |                                                                                                                                                                                          |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;*&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                     |

### Design

| Property    | Value                                                                                                                                                                                                            |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                                                                    |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                                                      |
| Visible     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>And(Parent.Required, Parent.DisplayMode=DisplayMode.Edit)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table>                                                      |
| X           | <code>0</code>                                                                                                                                                                                                   |
| Y           | <code>DataCardKey4.Y</code>                                                                                                                                                                                      |
| ZIndex      | <code>4</code>                                                                                                                                                                                                   |

### Child & Parent Controls

| Property       | Value         |
| -------------- | ------------- |
| Parent Control | To\_DataCard1 |

## StarVisible5

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                    |
| --------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Align&#39;.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| FontColor |                                                                                                                                                                                          |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;*&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                     |

### Design

| Property    | Value                                                                                                                                                                                                            |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                                                                    |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                                                      |
| Visible     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>And(Parent.Required, Parent.DisplayMode=DisplayMode.Edit)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table>                                                      |
| X           | <code>0</code>                                                                                                                                                                                                   |
| Y           | <code>DataCardKey5.Y</code>                                                                                                                                                                                      |
| ZIndex      | <code>4</code>                                                                                                                                                                                                   |

### Child & Parent Controls

| Property       | Value            |
| -------------- | ---------------- |
| Parent Control | Hours\_DataCard1 |

## StarVisible6

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                    |
| --------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Align&#39;.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| FontColor |                                                                                                                                                                                          |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;*&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                     |

### Design

| Property    | Value                                                                                                                                                                                                            |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                                                                    |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                                                      |
| Visible     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>And(Parent.Required, Parent.DisplayMode=DisplayMode.Edit)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table>                                                      |
| X           | <code>0</code>                                                                                                                                                                                                   |
| Y           | <code>DataCardKey6.Y</code>                                                                                                                                                                                      |
| ZIndex      | <code>4</code>                                                                                                                                                                                                   |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Parent Control | Days\_DataCard1 |

## StarVisible7

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                    |
| --------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Align&#39;.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| FontColor |                                                                                                                                                                                          |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;*&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                     |

### Design

| Property    | Value                                                                                                                                                                                                            |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                                                                    |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                                                      |
| Visible     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>And(Parent.Required, Parent.DisplayMode=DisplayMode.Edit)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table>                                                      |
| X           | <code>0</code>                                                                                                                                                                                                   |
| Y           | <code>DataCardKey7.Y</code>                                                                                                                                                                                      |
| ZIndex      | <code>4</code>                                                                                                                                                                                                   |

### Child & Parent Controls

| Property       | Value                     |
| -------------- | ------------------------- |
| Parent Control | Approval Notes\_DataCard2 |

## StarVisible8

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                    |
| --------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Align&#39;.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| FontColor |                                                                                                                                                                                          |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;*&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                     |

### Design

| Property    | Value                                                                                                                                                                                                            |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                                                                    |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                                                      |
| Visible     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>And(Parent.Required, Parent.DisplayMode=DisplayMode.Edit)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table>                                                      |
| X           | <code>0</code>                                                                                                                                                                                                   |
| Y           | <code>DataCardKey8.Y</code>                                                                                                                                                                                      |
| ZIndex      | <code>4</code>                                                                                                                                                                                                   |

### Child & Parent Controls

| Property       | Value             |
| -------------- | ----------------- |
| Parent Control | Detail\_DataCard1 |

## StarVisible9

| Property                                                                                | Value                                     |
| --------------------------------------------------------------------------------------- | ----------------------------------------- |
| ![PowerApps\_CoreControls\_TextCanvas](resources/PowerApps_CoreControls_TextCanvas.png) | Type: PowerApps\_CoreControls\_TextCanvas |

### Data

| Property  | Value                                                                                                                                                                                    |
| --------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&#39;TextCanvas.Align&#39;.Center</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| FontColor |                                                                                                                                                                                          |
| Text      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;*&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                     |

### Design

| Property    | Value                                                                                                                                                                                                            |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <code>DisplayMode.Edit</code>                                                                                                                                                                                    |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>20</code><td style="background-color:#ffcccc; width:50%;">32</td></tr></table>                                                      |
| Visible     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>And(Parent.Required, Parent.DisplayMode=DisplayMode.Edit)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>30</code><td style="background-color:#ffcccc; width:50%;">96</td></tr></table>                                                      |
| X           | <code>0</code>                                                                                                                                                                                                   |
| Y           | <code>DataCardKey9.Y</code>                                                                                                                                                                                      |
| ZIndex      | <code>4</code>                                                                                                                                                                                                   |

### Child & Parent Controls

| Property       | Value                   |
| -------------- | ----------------------- |
| Parent Control | Leave Status\_DataCard1 |

## TabList1\_7

| Property                                                                          | Value                                  |
| --------------------------------------------------------------------------------- | -------------------------------------- |
| ![PowerApps\_CoreControls\_TabList](resources/PowerApps_CoreControls_TabList.png) | Type: PowerApps\_CoreControls\_TabList |

### Behavior

| Property | Value                                                                                                                                                                                                                              |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>UpdateContext({varTab: Self.Selected});Navigate(TabList1_7.Selected.Screen)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property             | Value                                                                                                                                                                                                                                                                       |
| -------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AccessibleLabel      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Navigation Menu&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                          |
| Alignment            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(EditScreen.Size = ScreenSize.Small, &#39;TabList.Alignment&#39;.Horizontal ,&#39;TabList.Alignment&#39;.Vertical)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| DefaultSelectedItems | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>varTab</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                               |
| FontColor            |                                                                                                                                                                                                                                                                             |
| FontSize             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                    |
| Items                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>tabListItems</code><td style="background-color:#ffcccc; width:50%;">["Item 1", "Item 2", "Item 3"]</td></tr></table>                                                                           |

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
| Child Control  | name1\_7             |
| Parent Control | SidebarContainer1\_3 |

## Title4

| Property                                    | Value              |
| ------------------------------------------- | ------------------ |
| ![pcfDataField](resources/pcfDataField.png) | Type: pcfDataField |

### Data

| Property         | Value                                                                                                                                                                            |
| ---------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FieldDisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Title&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>         |
| FieldName        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;ad_title&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>      |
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
| ZIndex   | <code>21</code>                                                                                                                                            |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Parent Control | DataCardValue18 |

## To\_DataCard1

| Property                                      | Value               |
| --------------------------------------------- | ------------------- |
| ![typedDataCard](resources/typedDataCard.png) | Type: typedDataCard |

### Data

| Property    | Value                                                                                                                                                                                                                                           |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DataField   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;ad_to&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                        |
| Default     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.To</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                              |
| DisplayName | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataSourceInfo([@&#39;Leave Requests&#39;],DataSourceInfo.DisplayName,&quot;ad_to&quot;)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Required    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                    |
| Update      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataCardValue4.SelectedDate</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                              |

### Design

| Property    | Value                                                                                                                                                                     |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>70</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>379</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X           | <code>1</code>                                                                                                                                                            |
| Y           | <code>1</code>                                                                                                                                                            |
| ZIndex      | <code>2</code>                                                                                                                                                            |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                   |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Child Control  | StarVisible4   |
| Child Control  | DataCardKey4   |
| Child Control  | DataCardValue4 |
| Child Control  | ErrorMessage4  |
| Parent Control | Form1\_1       |
