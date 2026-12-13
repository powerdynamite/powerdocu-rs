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

## EditScreenApprovals

| Property                        | Value        |
| ------------------------------- | ------------ |
| ![screen](resources/screen.png) | Type: screen |

### Behavior

| Property  | Value                                                                                                                                                                                                                                         |
| --------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnVisible | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>UpdateContext({varTab:{name:&quot;Submit Approval&quot;,Screen:EditScreenApprovals}});</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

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
| Child Control | ScreenContainer1\_7 |

## Approval Notes\_DataCard3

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
| Update      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataCardValue15.Value</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                               |

### Design

| Property    | Value                                                                                                                                                                     |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>130</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>1010</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>               |
| X           | <code>0</code>                                                                                                                                                            |
| Y           | <code>5</code>                                                                                                                                                            |
| ZIndex      | <code>2</code>                                                                                                                                                            |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                   |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Child Control  | StarVisible15   |
| Child Control  | DataCardKey15   |
| Child Control  | DataCardValue15 |
| Child Control  | ErrorMessage15  |
| Parent Control | Form1\_2        |

## BottomContainer1\_7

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
| Child Control  | SidebarContainer1\_7 |
| Child Control  | MainContainer1\_7    |
| Parent Control | ScreenContainer1\_7  |

## ButtonCanvas1\_11

| Property                                                                                    | Value                                       |
| ------------------------------------------------------------------------------------------- | ------------------------------------------- |
| ![PowerApps\_CoreControls\_ButtonCanvas](resources/PowerApps_CoreControls_ButtonCanvas.png) | Type: PowerApps\_CoreControls\_ButtonCanvas |

### Behavior

| Property | Value                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| -------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><pre><code>SubmitForm(Form1_2);<br>//Update Their Time Off Balance<br>Patch(<br>    &#39;Leave Balances&#39;,<br>    LookUp(<br>        &#39;Leave Balances&#39;,<br>        Employee.&#39;Primary Email&#39; = selectedItem.Employee.&#39;Primary Email&#39; &amp;&amp; &#39;Leave Type&#39;.Title = selectedItem.&#39;Leave Type&#39;.Title<br>    ),<br>    {<br>        Approved: LookUp(<br>            &#39;Leave Balances&#39;,<br>            Employee.&#39;Primary Email&#39; = selectedItem.&#39;Created By&#39;.&#39;Primary Email&#39; &amp;&amp; &#39;Leave Type&#39;.Title = selectedItem.&#39;Leave Type&#39;.Title<br>        ).Approved + selectedItem.Hours<br>    }<br>);<br>//Get all Items<br>ClearCollect(<br>    DateRange,<br>    AddColumns(<br>        FirstN(<br>            [<br>                0,<br>                1,<br>                2,<br>                3,<br>                4,<br>                5,<br>                6,<br>                7,<br>                8,<br>                9,<br>                10,<br>                11,<br>                12,<br>                13,<br>                14,<br>                15,<br>                16,<br>                17,<br>                18,<br>                19,<br>                20,<br>                21,<br>                22,<br>                23,<br>                24,<br>                25,<br>                26,<br>                27,<br>                28,<br>                29<br>            ],<br>            DateDiff(<br>                selectedItem.From,<br>                selectedItem.To,<br>                TimeUnit.Days<br>            ) + 1<br>        ),<br>        &quot;Day&quot;,<br>        &quot;Day &quot; &amp; (Value + 1),<br>        &quot;Date&quot;,<br>        DateAdd(<br>            selectedItem.From,<br>            Value,<br>            TimeUnit.Days<br>        ),<br>        &quot;Type&quot;,<br>        selectedItem.&#39;Leave Type&#39;.Title,<br>        &quot;Hours&quot;,<br>        &quot;8&quot;,<br>        &quot;Person&quot;,<br>        curUser<br>    )<br>);<br>Refresh(&#39;Leave Balances&#39;);<br>Office365Outlook.SendEmailV2(<br>    selectedItem.Employee.&#39;Primary Email&#39;,<br>    &quot;Leave Request Update&quot;,<br>    &quot;Your &quot; &amp; selectedItem.&#39;Leave Type&#39;.Title &amp; &quot; leave request for &quot; &amp; selectedItem.From &amp; &quot; to &quot; &amp; selectedItem.To &amp; &quot; has been &quot; &amp; DataCardValue17.Selected.Value &amp; &quot; by &quot; &amp; curUser.FullName,<br>    {Cc: curUser.Email}<br>);<br>Navigate(<br>    SuccessScreen,<br>    ScreenTransition.Fade,<br>    {varMessage: &quot;Leave Request Successfully Processed&quot;}<br>)</code></pre><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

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

| Property       | Value         |
| -------------- | ------------- |
| Parent Control | Container2\_1 |

## ButtonCanvas1\_12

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
| X           | <code>12</code>               |
| Y           | <code>19</code>               |
| ZIndex      | <code>1</code>                |

### Child & Parent Controls

| Property       | Value         |
| -------------- | ------------- |
| Parent Control | Container2\_1 |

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
| ZIndex               | <code>3</code>                                                                                                                                                                    |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value             |
| -------------- | ----------------- |
| Child Control  | ButtonCanvas1\_12 |
| Child Control  | ButtonCanvas1\_11 |
| Parent Control | MainContainer1\_7 |

## DataCardKey1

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
| Parent Control | Employee\_DataCard2 |

## DataCardKey11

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
| Parent Control | From\_DataCard2 |

## DataCardKey12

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
| Parent Control | To\_DataCard2 |

## DataCardKey13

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
| Parent Control | Hours\_DataCard2 |

## DataCardKey14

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
| Parent Control | Days\_DataCard2 |

## DataCardKey15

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
| Parent Control | Approval Notes\_DataCard3 |

## DataCardKey16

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
| Parent Control | Detail\_DataCard2 |

## DataCardKey17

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
| Parent Control | Leave Status\_DataCard2 |

## DataCardKey2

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
| Parent Control | Leave Type\_DataCard2 |

## DataCardKey21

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
| Parent Control | Manager\_DataCard2 |

## DataCardValue1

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
| Y           | <code>DataCardKey1.Y + DataCardKey1.Height + 4</code>                                                                                                                                     |
| ZIndex      | <code>2</code>                                                                                                                                                                            |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Child Control  | Invitation Status3  |
| Child Control  | Full Name3          |
| Child Control  | Last Name3          |
| Child Control  | First Name3         |
| Parent Control | Employee\_DataCard2 |

## DataCardValue11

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
| Y           | <code>DataCardKey11.Y + DataCardKey11.Height + 4</code>                                                                                                                                   |
| ZIndex      | <code>2</code>                                                                                                                                                                            |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Parent Control | From\_DataCard2 |

## DataCardValue12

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
| Y           | <code>DataCardKey12.Y + DataCardKey12.Height + 4</code>                                                                                                                                   |
| ZIndex      | <code>2</code>                                                                                                                                                                            |

### Child & Parent Controls

| Property       | Value         |
| -------------- | ------------- |
| Parent Control | To\_DataCard2 |

## DataCardValue13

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
| Y           | <code>DataCardKey13.Y + DataCardKey13.Height + 4</code>                                                                                                                                   |
| ZIndex      | <code>2</code>                                                                                                                                                                            |

### Child & Parent Controls

| Property       | Value            |
| -------------- | ---------------- |
| Parent Control | Hours\_DataCard2 |

## DataCardValue14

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
| Y           | <code>DataCardKey14.Y + DataCardKey14.Height + 4</code>                                                                                                                                   |
| ZIndex      | <code>2</code>                                                                                                                                                                            |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Parent Control | Days\_DataCard2 |

## DataCardValue15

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
| Y           | <code>DataCardKey15.Y + DataCardKey15.Height + 4</code>                                                                                                                                   |
| ZIndex      | <code>2</code>                                                                                                                                                                            |

### Child & Parent Controls

| Property       | Value                     |
| -------------- | ------------------------- |
| Parent Control | Approval Notes\_DataCard3 |

## DataCardValue16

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
| Y           | <code>DataCardKey16.Y + DataCardKey16.Height + 4</code>                                                                                                                                   |
| ZIndex      | <code>2</code>                                                                                                                                                                            |

### Child & Parent Controls

| Property       | Value             |
| -------------- | ----------------- |
| Parent Control | Detail\_DataCard2 |

## DataCardValue17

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

| Property    | Value                                                                                                                                                                                     |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;">DisplayMode.Edit</td></tr></table> |
| Height      | <code>32</code>                                                                                                                                                                           |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.Width - 48</code><td style="background-color:#ffcccc; width:50%;">320</td></tr></table>               |
| X           | <code>24</code>                                                                                                                                                                           |
| Y           | <code>DataCardKey17.Y + DataCardKey17.Height + 4</code>                                                                                                                                   |
| ZIndex      | <code>2</code>                                                                                                                                                                            |

### Child & Parent Controls

| Property       | Value                   |
| -------------- | ----------------------- |
| Parent Control | Leave Status\_DataCard2 |

## DataCardValue2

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
| Y           | <code>DataCardKey2.Y + DataCardKey2.Height + 4</code>                                                                                                                                     |
| ZIndex      | <code>2</code>                                                                                                                                                                            |

### Child & Parent Controls

| Property       | Value                 |
| -------------- | --------------------- |
| Child Control  | Standard Hours1       |
| Child Control  | Title1                |
| Parent Control | Leave Type\_DataCard2 |

## DataCardValue21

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
| Y           | <code>DataCardKey21.Y + DataCardKey21.Height + 4</code>                                                                                                                                   |
| ZIndex      | <code>2</code>                                                                                                                                                                            |

### Child & Parent Controls

| Property       | Value              |
| -------------- | ------------------ |
| Child Control  | Invitation Status4 |
| Child Control  | Full Name4         |
| Child Control  | Last Name4         |
| Child Control  | First Name4        |
| Parent Control | Manager\_DataCard2 |

## Days\_DataCard2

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
| Update      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Value(DataCardValue14.Value)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                               |

### Design

| Property    | Value                                                                                                                                                                     |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>70</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>505</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X           | <code>1</code>                                                                                                                                                            |
| Y           | <code>2</code>                                                                                                                                                            |
| ZIndex      | <code>2</code>                                                                                                                                                            |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                   |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Child Control  | StarVisible14   |
| Child Control  | DataCardKey14   |
| Child Control  | DataCardValue14 |
| Child Control  | ErrorMessage14  |
| Parent Control | Form1\_2        |

## Detail\_DataCard2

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
| Update      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataCardValue16.Value</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                        |

### Design

| Property    | Value                                                                                                                                                                     |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>130</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>1010</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>               |
| X           | <code>0</code>                                                                                                                                                            |
| Y           | <code>3</code>                                                                                                                                                            |
| ZIndex      | <code>2</code>                                                                                                                                                            |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                   |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Child Control  | StarVisible16   |
| Child Control  | DataCardKey16   |
| Child Control  | DataCardValue16 |
| Child Control  | ErrorMessage16  |
| Parent Control | Form1\_2        |

## Employee\_DataCard2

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
| Update      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataCardValue1.Selected</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                        |

### Design

| Property    | Value                                                                                                                                                                     |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>70</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>505</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X           | <code>0</code>                                                                                                                                                            |
| Y           | <code>0</code>                                                                                                                                                            |
| ZIndex      | <code>1</code>                                                                                                                                                            |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                   |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Child Control  | DataCardKey1   |
| Child Control  | DataCardValue1 |
| Parent Control | Form1\_2       |

## ErrorMessage11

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
| Y           | <code>DataCardValue11.Y + DataCardValue11.Height</code>                                                                                                                                                                 |
| ZIndex      | <code>3</code>                                                                                                                                                                                                          |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Parent Control | From\_DataCard2 |

## ErrorMessage12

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
| Y           | <code>DataCardValue12.Y + DataCardValue12.Height</code>                                                                                                                                                                 |
| ZIndex      | <code>3</code>                                                                                                                                                                                                          |

### Child & Parent Controls

| Property       | Value         |
| -------------- | ------------- |
| Parent Control | To\_DataCard2 |

## ErrorMessage13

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
| Y           | <code>DataCardValue13.Y + DataCardValue13.Height</code>                                                                                                                                                                 |
| ZIndex      | <code>3</code>                                                                                                                                                                                                          |

### Child & Parent Controls

| Property       | Value            |
| -------------- | ---------------- |
| Parent Control | Hours\_DataCard2 |

## ErrorMessage14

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
| Y           | <code>DataCardValue14.Y + DataCardValue14.Height</code>                                                                                                                                                                 |
| ZIndex      | <code>3</code>                                                                                                                                                                                                          |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Parent Control | Days\_DataCard2 |

## ErrorMessage15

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
| Y           | <code>DataCardValue15.Y + DataCardValue15.Height</code>                                                                                                                                                                 |
| ZIndex      | <code>3</code>                                                                                                                                                                                                          |

### Child & Parent Controls

| Property       | Value                     |
| -------------- | ------------------------- |
| Parent Control | Approval Notes\_DataCard3 |

## ErrorMessage16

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
| Y           | <code>DataCardValue16.Y + DataCardValue16.Height</code>                                                                                                                                                                 |
| ZIndex      | <code>3</code>                                                                                                                                                                                                          |

### Child & Parent Controls

| Property       | Value             |
| -------------- | ----------------- |
| Parent Control | Detail\_DataCard2 |

## ErrorMessage17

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
| Y           | <code>DataCardValue17.Y + DataCardValue17.Height</code>                                                                                                                                                                 |
| ZIndex      | <code>3</code>                                                                                                                                                                                                          |

### Child & Parent Controls

| Property       | Value                   |
| -------------- | ----------------------- |
| Parent Control | Leave Status\_DataCard2 |

## First Name3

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
| ZIndex   | <code>15</code>                                                                                                                                            |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Parent Control | DataCardValue1 |

## First Name4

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
| ZIndex   | <code>9</code>                                                                                                                                             |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Parent Control | DataCardValue21 |

## Form1\_2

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
| Child Control  | Employee\_DataCard2       |
| Child Control  | Leave Type\_DataCard2     |
| Child Control  | From\_DataCard2           |
| Child Control  | To\_DataCard2             |
| Child Control  | Hours\_DataCard2          |
| Child Control  | Days\_DataCard2           |
| Child Control  | Detail\_DataCard2         |
| Child Control  | Manager\_DataCard2        |
| Child Control  | Leave Status\_DataCard2   |
| Child Control  | Approval Notes\_DataCard3 |
| Parent Control | MainContainer1\_7         |

## From\_DataCard2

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
| Update      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataCardValue11.SelectedDate</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                               |

### Design

| Property    | Value                                                                                                                                                                     |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>70</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>505</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X           | <code>0</code>                                                                                                                                                            |
| Y           | <code>1</code>                                                                                                                                                            |
| ZIndex      | <code>2</code>                                                                                                                                                            |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                   |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Child Control  | StarVisible11   |
| Child Control  | DataCardKey11   |
| Child Control  | DataCardValue11 |
| Child Control  | ErrorMessage11  |
| Parent Control | Form1\_2        |

## Full Name3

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
| ZIndex   | <code>13</code>                                                                                                                                            |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Parent Control | DataCardValue1 |

## Full Name4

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
| ZIndex   | <code>7</code>                                                                                                                                             |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Parent Control | DataCardValue21 |

## Header1\_16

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
| Parent Control | HeaderContainer1\_7 |

## HeaderContainer1\_7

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
| Child Control  | Header1\_16         |
| Parent Control | ScreenContainer1\_7 |

## Hours\_DataCard2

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
| Update      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Value(DataCardValue13.Value)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                |

### Design

| Property    | Value                                                                                                                                                                     |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>70</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>505</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X           | <code>0</code>                                                                                                                                                            |
| Y           | <code>2</code>                                                                                                                                                            |
| ZIndex      | <code>2</code>                                                                                                                                                            |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                   |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Child Control  | StarVisible13   |
| Child Control  | DataCardKey13   |
| Child Control  | DataCardValue13 |
| Child Control  | ErrorMessage13  |
| Parent Control | Form1\_2        |

## Invitation Status3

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
| ZIndex   | <code>12</code>                                                                                                                                            |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Parent Control | DataCardValue1 |

## Invitation Status4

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
| ZIndex   | <code>6</code>                                                                                                                                             |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Parent Control | DataCardValue21 |

## Last Name3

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
| ZIndex   | <code>14</code>                                                                                                                                            |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Parent Control | DataCardValue1 |

## Last Name4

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
| ZIndex   | <code>8</code>                                                                                                                                             |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Parent Control | DataCardValue21 |

## Leave Status\_DataCard2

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
| Update      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataCardValue17.Selected.Value</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                    |

### Design

| Property    | Value                                                                                                                                                                     |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>70</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>505</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X           | <code>1</code>                                                                                                                                                            |
| Y           | <code>4</code>                                                                                                                                                            |
| ZIndex      | <code>2</code>                                                                                                                                                            |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                   |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Child Control  | StarVisible17   |
| Child Control  | DataCardKey17   |
| Child Control  | DataCardValue17 |
| Child Control  | ErrorMessage17  |
| Parent Control | Form1\_2        |

## Leave Type\_DataCard2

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
| Update      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataCardValue2.Selected</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                         |

### Design

| Property    | Value                                                                                                                                                                     |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>70</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>505</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X           | <code>1</code>                                                                                                                                                            |
| Y           | <code>0</code>                                                                                                                                                            |
| ZIndex      | <code>1</code>                                                                                                                                                            |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                   |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Child Control  | DataCardKey2   |
| Child Control  | DataCardValue2 |
| Parent Control | Form1\_2       |

## MainContainer1\_7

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
| Child Control  | Form1\_2            |
| Child Control  | Container2\_1       |
| Parent Control | BottomContainer1\_7 |

## Manager\_DataCard2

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
| Update      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataCardValue21.Selected</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                      |

### Design

| Property    | Value                                                                                                                                                                     |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>70</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>505</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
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
| Child Control  | DataCardKey21   |
| Child Control  | DataCardValue21 |
| Parent Control | Form1\_2        |

## name1\_11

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

| Property       | Value        |
| -------------- | ------------ |
| Parent Control | TabList1\_11 |

## ScreenContainer1\_7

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
| Child Control  | HeaderContainer1\_7 |
| Child Control  | BottomContainer1\_7 |
| Parent Control | EditScreenApprovals |

## SidebarContainer1\_7

| Property                                                                  | Value                             |
| ------------------------------------------------------------------------- | --------------------------------- |
| ![verticalAutoLayoutContainer](resources/verticalAutoLayoutContainer.png) | Type: verticalAutoLayoutContainer |

### Design

| Property             | Value                                                                                                                                                                                                                   |
| -------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                |
| ChildTabPriority     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                             |
| DisplayMode          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                 |
| DropShadow           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DropShadow.Light</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                 |
| Height               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(EditScreenApprovals.Size = ScreenSize.Small,80,Parent.Height)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| LayoutAlignItems     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutAlignItems.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                           |
| LayoutDirection      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutDirection.Vertical</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                         |
| LayoutGap            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                |
| LayoutJustifyContent | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutJustifyContent.Start</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                       |
| LayoutMode           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutMode.Auto</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                  |
| LayoutOverflowX      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                              |
| LayoutOverflowY      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LayoutOverflow.Hide</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                              |
| LayoutWrap           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>false</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                            |
| PaddingLeft          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>20</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                               |
| PaddingTop           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>5</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                |
| RadiusBottomLeft     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                |
| RadiusBottomRight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                |
| RadiusTopLeft        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                |
| RadiusTopRight       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                |
| Width                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>500</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                              |
| X                    | <code>0</code>                                                                                                                                                                                                          |
| Y                    | <code>0</code>                                                                                                                                                                                                          |
| ZIndex               | <code>4</code>                                                                                                                                                                                                          |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                      |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value               |
| -------------- | ------------------- |
| Child Control  | TabList1\_11        |
| Parent Control | BottomContainer1\_7 |

## Standard Hours1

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
| ZIndex   | <code>10</code>                                                                                                                                            |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Parent Control | DataCardValue2 |

## StarVisible11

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
| Y           | <code>DataCardKey11.Y</code>                                                                                                                                                                                     |
| ZIndex      | <code>4</code>                                                                                                                                                                                                   |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Parent Control | From\_DataCard2 |

## StarVisible12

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
| Y           | <code>DataCardKey12.Y</code>                                                                                                                                                                                     |
| ZIndex      | <code>4</code>                                                                                                                                                                                                   |

### Child & Parent Controls

| Property       | Value         |
| -------------- | ------------- |
| Parent Control | To\_DataCard2 |

## StarVisible13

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
| Y           | <code>DataCardKey13.Y</code>                                                                                                                                                                                     |
| ZIndex      | <code>4</code>                                                                                                                                                                                                   |

### Child & Parent Controls

| Property       | Value            |
| -------------- | ---------------- |
| Parent Control | Hours\_DataCard2 |

## StarVisible14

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
| Y           | <code>DataCardKey14.Y</code>                                                                                                                                                                                     |
| ZIndex      | <code>4</code>                                                                                                                                                                                                   |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Parent Control | Days\_DataCard2 |

## StarVisible15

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
| Y           | <code>DataCardKey15.Y</code>                                                                                                                                                                                     |
| ZIndex      | <code>4</code>                                                                                                                                                                                                   |

### Child & Parent Controls

| Property       | Value                     |
| -------------- | ------------------------- |
| Parent Control | Approval Notes\_DataCard3 |

## StarVisible16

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
| Y           | <code>DataCardKey16.Y</code>                                                                                                                                                                                     |
| ZIndex      | <code>4</code>                                                                                                                                                                                                   |

### Child & Parent Controls

| Property       | Value             |
| -------------- | ----------------- |
| Parent Control | Detail\_DataCard2 |

## StarVisible17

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
| Y           | <code>DataCardKey17.Y</code>                                                                                                                                                                                     |
| ZIndex      | <code>4</code>                                                                                                                                                                                                   |

### Child & Parent Controls

| Property       | Value                   |
| -------------- | ----------------------- |
| Parent Control | Leave Status\_DataCard2 |

## TabList1\_11

| Property                                                                          | Value                                  |
| --------------------------------------------------------------------------------- | -------------------------------------- |
| ![PowerApps\_CoreControls\_TabList](resources/PowerApps_CoreControls_TabList.png) | Type: PowerApps\_CoreControls\_TabList |

### Behavior

| Property | Value                                                                                                                                                                                                                               |
| -------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>UpdateContext({varTab: Self.Selected});Navigate(TabList1_11.Selected.Screen)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property             | Value                                                                                                                                                                                                                                                                                |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| AccessibleLabel      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Navigation Menu&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                   |
| Alignment            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(EditScreenApprovals.Size = ScreenSize.Small, &#39;TabList.Alignment&#39;.Horizontal ,&#39;TabList.Alignment&#39;.Vertical)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| DefaultSelectedItems | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>varTab</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                        |
| FontColor            |                                                                                                                                                                                                                                                                                      |
| FontSize             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                             |
| Items                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>tabListItems</code><td style="background-color:#ffcccc; width:50%;">["Item 1", "Item 2", "Item 3"]</td></tr></table>                                                                                    |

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
| Child Control  | name1\_11            |
| Parent Control | SidebarContainer1\_7 |

## Title1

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
| ZIndex   | <code>11</code>                                                                                                                                            |

### Child & Parent Controls

| Property       | Value          |
| -------------- | -------------- |
| Parent Control | DataCardValue2 |

## To\_DataCard2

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
| Update      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DataCardValue12.SelectedDate</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                             |

### Design

| Property    | Value                                                                                                                                                                     |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| DisplayMode | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.DisplayMode</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Height      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>70</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| Width       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>505</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X           | <code>1</code>                                                                                                                                                            |
| Y           | <code>1</code>                                                                                                                                                            |
| ZIndex      | <code>2</code>                                                                                                                                                            |

### Color Properties

| Property    | Value                                                                                                                                                                                                                                                                                                                                   |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| Fill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>    |

### Child & Parent Controls

| Property       | Value           |
| -------------- | --------------- |
| Child Control  | StarVisible12   |
| Child Control  | DataCardKey12   |
| Child Control  | DataCardValue12 |
| Child Control  | ErrorMessage12  |
| Parent Control | Form1\_2        |
