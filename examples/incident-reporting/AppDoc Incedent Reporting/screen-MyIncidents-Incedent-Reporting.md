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

## MyIncidents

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

| Property      | Value                  |
| ------------- | ---------------------- |
| Child Control | lbl\_myincidentheading |
| Child Control | ico\_backmyincidents   |
| Child Control | ico\_newincident       |
| Child Control | drp\_incidentfilter    |
| Child Control | txt\_incidentsearch    |
| Child Control | gal\_myincidents       |
| Child Control | lbl\_noincidents       |

## drp\_incidentfilter

| Property                            | Value          |
| ----------------------------------- | -------------- |
| ![dropdown](resources/dropdown.png) | Type: dropdown |

### Data

| Property | Value                                                                                                                                                                                                             |
| -------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Items    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Choices(&#39;Status Reason (Incidents)&#39;)</code><td style="background-color:#ffcccc; width:50%;">DropDownSample</td></tr></table> |

### Design

| Property                  | Value                                                                                                                                                                                                                                                                                                                                                                                                               |
| ------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle               | <code>BorderStyle.Solid</code>                                                                                                                                                                                                                                                                                                                                                                                      |
| BorderThickness           | <code>2</code>                                                                                                                                                                                                                                                                                                                                                                                                      |
| ChevronBackground         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(245, 245, 245, 1)</td></tr><tr><td style="background-color:#F5F5F5"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(56, 96, 178, 1)</td></tr><tr><td style="background-color:#3860B2"></td></tr></table></td></tr></table>   |
| ChevronDisabledBackground | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(242, 242, 241, 0)</td></tr><tr><td style="background-color:#F2F2F1"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table></td></tr></table> |
| ChevronDisabledFill       | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(161, 159, 157, 1)</td></tr><tr><td style="background-color:#A19F9D"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(244, 244, 244, 1)</td></tr><tr><td style="background-color:#F4F4F4"></td></tr></table></td></tr></table> |
| ChevronFill               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(50, 49, 48, 1)</td></tr><tr><td style="background-color:#323130"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td></tr></table>    |
| ChevronHoverBackground    | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(245, 245, 245, 1)</td></tr><tr><td style="background-color:#F5F5F5"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>ColorFade(RGBA(56, 96, 178, 1), -20%)</td></tr></table></td></tr></table>                                     |
| ChevronHoverFill          | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(50, 49, 48, 1)</td></tr><tr><td style="background-color:#323130"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td></tr></table>    |
| DisplayMode               | <code>DisplayMode.Edit</code>                                                                                                                                                                                                                                                                                                                                                                                       |
| FocusedBorderThickness    | <code>4</code>                                                                                                                                                                                                                                                                                                                                                                                                      |
| Font                      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Font.&#39;Segoe UI&#39;</code><td style="background-color:#ffcccc; width:50%;">Font.'Open Sans'</td></tr></table>                                                                                                                                                                                                                      |
| FontWeight                | <code>FontWeight.Normal</code>                                                                                                                                                                                                                                                                                                                                                                                      |
| Height                    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>62</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                                                                                                                                                                                                                                                         |
| Italic                    | <code>false</code>                                                                                                                                                                                                                                                                                                                                                                                                  |
| PaddingBottom             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>5</code><td style="background-color:#ffcccc; width:50%;">10</td></tr></table>                                                                                                                                                                                                                                                          |
| PaddingLeft               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;">10</td></tr></table>                                                                                                                                                                                                                                                         |
| PaddingRight              | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>5</code><td style="background-color:#ffcccc; width:50%;">10</td></tr></table>                                                                                                                                                                                                                                                          |
| PaddingTop                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>5</code><td style="background-color:#ffcccc; width:50%;">10</td></tr></table>                                                                                                                                                                                                                                                          |
| Size                      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>21</code><td style="background-color:#ffcccc; width:50%;">13</td></tr></table>                                                                                                                                                                                                                                                         |
| Strikethrough             | <code>false</code>                                                                                                                                                                                                                                                                                                                                                                                                  |
| Underline                 | <code>false</code>                                                                                                                                                                                                                                                                                                                                                                                                  |
| Width                     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>215</code><td style="background-color:#ffcccc; width:50%;">328</td></tr></table>                                                                                                                                                                                                                                                       |
| X                         | <code>0</code>                                                                                                                                                                                                                                                                                                                                                                                                      |
| Y                         | <code>107</code>                                                                                                                                                                                                                                                                                                                                                                                                    |
| ZIndex                    | <code>8</code>                                                                                                                                                                                                                                                                                                                                                                                                      |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                               |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(245, 245, 245, 1)</td></tr><tr><td style="background-color:#F5F5F5"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table>    |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(50, 49, 48, 1)</td></tr><tr><td style="background-color:#323130"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table>          |
| DisabledBorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table></td></tr></table>       |
| DisabledColor       | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(161, 159, 157, 1)</td></tr><tr><td style="background-color:#A19F9D"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table></td></tr></table> |
| DisabledFill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(242, 242, 241, 0)</td></tr><tr><td style="background-color:#F2F2F1"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(244, 244, 244, 1)</td></tr><tr><td style="background-color:#F4F4F4"></td></tr></table></td></tr></table> |
| Fill                | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(245, 245, 245, 1)</td></tr><tr><td style="background-color:#F5F5F5"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td></tr></table> |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                                       |
| HoverBorderColor    | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(16, 110, 190, 1)</td></tr><tr><td style="background-color:#106EBE"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>ColorFade(Self.BorderColor, 15%)</td></tr></table></td></tr></table>                                           |
| HoverColor          | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(50, 49, 48, 1)</td></tr><tr><td style="background-color:#323130"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table>          |
| HoverFill           | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(245, 245, 245, 1)</td></tr><tr><td style="background-color:#F5F5F5"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(186, 202, 226, 1)</td></tr><tr><td style="background-color:#BACAE2"></td></tr></table></td></tr></table> |
| PressedBorderColor  | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(16, 110, 190, 1)</td></tr><tr><td style="background-color:#106EBE"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>Self.HoverBorderColor</td></tr></table></td></tr></table>                                                      |
| PressedColor        | <table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table>                                                                                                                                                                                                                                                                                               |
| PressedFill         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 120, 212, 1)</td></tr><tr><td style="background-color:#0078D4"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table>      |
| SelectionColor      | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(50, 49, 48, 1)</td></tr><tr><td style="background-color:#323130"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td></tr></table>    |
| SelectionFill       | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 120, 212, 1)</td></tr><tr><td style="background-color:#0078D4"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(56, 96, 178, 1)</td></tr><tr><td style="background-color:#3860B2"></td></tr></table></td></tr></table>     |

### Child & Parent Controls

| Property       | Value       |
| -------------- | ----------- |
| Parent Control | MyIncidents |

## gal\_myincidents

| Property                          | Value         |
| --------------------------------- | ------------- |
| ![gallery](resources/gallery.png) | Type: gallery |

### Data

| Property  | Value                                                                                                                                                                                                                                                                                                                                                                                  |
| --------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Items     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Search(Filter(Incidents, &#39;Reported By&#39;.&#39;Primary Email&#39; = User().Email &amp;&amp; &#39;Status Reason&#39; = drp_incidentfilter.Selected.Value  ),txt_incidentsearch.Text,&quot;subject&quot;)</code><td style="background-color:#ffcccc; width:50%;">CustomGallerySample</td></tr></table> |
| WrapCount | <code>1</code>                                                                                                                                                                                                                                                                                                                                                                         |

### Design

| Property            | Value                                                                                                                                                                                         |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle         | <code>BorderStyle.Solid</code>                                                                                                                                                                |
| DelayItemLoading    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>true</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                   |
| DisplayMode         | <code>DisplayMode.Edit</code>                                                                                                                                                                 |
| Height              | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>946</code><td style="background-color:#ffcccc; width:50%;">575</td></tr></table>                                 |
| Layout              | <code>Layout.Vertical</code>                                                                                                                                                                  |
| LoadingSpinner      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>LoadingSpinner.Data</code><td style="background-color:#ffcccc; width:50%;">LoadingSpinner.None</td></tr></table> |
| LoadingSpinnerColor | <code>Self.BorderColor</code>                                                                                                                                                                 |
| TemplatePadding     | <code>0</code>                                                                                                                                                                                |
| TemplateSize        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>104</code><td style="background-color:#ffcccc; width:50%;">Min(160, Self.Height - 60)</td></tr></table>          |
| Transition          | <code>Transition.None</code>                                                                                                                                                                  |
| Width               | <code>640</code>                                                                                                                                                                              |
| X                   | <code>0</code>                                                                                                                                                                                |
| Y                   | <code>189</code>                                                                                                                                                                              |
| ZIndex              | <code>3</code>                                                                                                                                                                                |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                            |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(245, 245, 245, 1)</td></tr><tr><td style="background-color:#F5F5F5"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table> |
| DisabledBorderColor | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| DisabledFill        | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                           |
| Fill                | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                                  |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| HoverBorderColor    | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| HoverFill           | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                           |
| PressedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                                    |
| PressedFill         | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                           |

### Child & Parent Controls

| Property       | Value            |
| -------------- | ---------------- |
| Child Control  | galleryTemplate1 |
| Child Control  | Rectangle1       |
| Child Control  | NextArrow1       |
| Child Control  | Image3           |
| Child Control  | Title1           |
| Child Control  | Subtitle1        |
| Child Control  | Separator2       |
| Parent Control | MyIncidents      |

## galleryTemplate1

| Property                                          | Value                 |
| ------------------------------------------------- | --------------------- |
| ![galleryTemplate](resources/galleryTemplate.png) | Type: galleryTemplate |

### Behavior

| Property | Value                                                                                                                                                                                    |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Set(varSelectedIncident,ThisItem)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property     | Value                                                                                                                                                                                                                                                                                                                                |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| TemplateFill | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |

### Child & Parent Controls

| Property       | Value            |
| -------------- | ---------------- |
| Parent Control | gal\_myincidents |

## ico\_backmyincidents

| Property                    | Value      |
| --------------------------- | ---------- |
| ![icon](resources/icon.png) | Type: icon |

### Behavior

| Property | Value                                                                                                                                                         |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Back()</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                    |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderStyle            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| BorderThickness        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| DisplayMode            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| FocusedBorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>64</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| Icon                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Icon.BackArrow</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>    |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>64</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X                      | <code>20</code>                                                                                                                                                          |
| Y                      | <code>24</code>                                                                                                                                                          |
| ZIndex                 | <code>4</code>                                                                                                                                                           |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 0, 0, 1)</td></tr><tr><td style="background-color:#FF0000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>     |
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

| Property       | Value       |
| -------------- | ----------- |
| Parent Control | MyIncidents |

## ico\_newincident

| Property                    | Value      |
| --------------------------- | ---------- |
| ![icon](resources/icon.png) | Type: icon |

### Behavior

| Property | Value                                                                                                                                                                                                 |
| -------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>NewForm(frm_incident);Navigate(ReportIncident)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                    |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderStyle            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| BorderThickness        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| DisplayMode            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| FocusedBorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>64</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| Icon                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Icon.Add</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>          |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>64</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X                      | <code>552</code>                                                                                                                                                         |
| Y                      | <code>24</code>                                                                                                                                                          |
| ZIndex                 | <code>5</code>                                                                                                                                                           |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 0, 0, 1)</td></tr><tr><td style="background-color:#FF0000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>     |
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

| Property       | Value       |
| -------------- | ----------- |
| Parent Control | MyIncidents |

## Image3

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![image](resources/image.png) | Type: image |

### Behavior

| Property | Value                                                                                                                                                                 |
| -------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Select(Parent)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property | Value                                                                                                                                                               |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Image    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>R</code><td style="background-color:#ffcccc; width:50%;">SampleImage</td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                                                                                                                                                                                                                          |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderStyle            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.None</code><td style="background-color:#ffcccc; width:50%;">BorderStyle.Solid</td></tr></table>                                                                                                                                                                                       |
| BorderThickness        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>2</code><td style="background-color:#ffcccc; width:50%;">0</td></tr></table>                                                                                                                                                                                                                      |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                                                                                                                                                                                                                                  |
| FocusedBorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;">2</td></tr></table>                                                                                                                                                                                                                      |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>72</code><td style="background-color:#ffcccc; width:50%;">100</td></tr></table>                                                                                                                                                                                                                   |
| ImagePosition          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ImagePosition.Fill</code><td style="background-color:#ffcccc; width:50%;">ImagePosition.Fit</td></tr></table>                                                                                                                                                                                     |
| ImageRotation          | <code>ImageRotation.None</code>                                                                                                                                                                                                                                                                                                                                                |
| PaddingBottom          | <code>0</code>                                                                                                                                                                                                                                                                                                                                                                 |
| PaddingLeft            | <code>0</code>                                                                                                                                                                                                                                                                                                                                                                 |
| PaddingRight           | <code>0</code>                                                                                                                                                                                                                                                                                                                                                                 |
| PaddingTop             | <code>0</code>                                                                                                                                                                                                                                                                                                                                                                 |
| RadiusBottomLeft       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;">0</td></tr></table>                                                                                                                                                                                                                      |
| RadiusBottomRight      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;">0</td></tr></table>                                                                                                                                                                                                                      |
| RadiusTopLeft          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;">0</td></tr></table>                                                                                                                                                                                                                      |
| RadiusTopRight         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>8</code><td style="background-color:#ffcccc; width:50%;">0</td></tr></table>                                                                                                                                                                                                                      |
| TabIndex               | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>-1</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                                                                                                                                                                      |
| Transparency           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><pre><code>Switch(<br>    ThisItem.Priority,<br>    &#39;Priority (Incidents)&#39;.High,<br>    0,<br>    &#39;Priority (Incidents)&#39;.Normal,<br>    0.5,<br>    &#39;Priority (Incidents)&#39;.Low,<br>    0.9<br>)</code></pre><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>72</code><td style="background-color:#ffcccc; width:50%;">100</td></tr></table>                                                                                                                                                                                                                   |
| X                      | <code>25</code>                                                                                                                                                                                                                                                                                                                                                                |
| Y                      | <code>(Parent.TemplateHeight / 2) - (Self.Height / 2)</code>                                                                                                                                                                                                                                                                                                                   |
| ZIndex                 | <code>1</code>                                                                                                                                                                                                                                                                                                                                                                 |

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

| Property       | Value            |
| -------------- | ---------------- |
| Parent Control | gal\_myincidents |

## lbl\_myincidentheading

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![label](resources/label.png) | Type: label |

### Data

| Property | Value                                                                                                                                                                                 |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Live     | <code>Live.Off</code>                                                                                                                                                                 |
| Role     | <code>TextRole.Default</code>                                                                                                                                                         |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;My Incidents&quot;</code><td style="background-color:#ffcccc; width:50%;">"Text"</td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                                          |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Align.Center</code><td style="background-color:#ffcccc; width:50%;">Align.Left</td></tr></table>                  |
| BorderStyle            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.None</code><td style="background-color:#ffcccc; width:50%;">BorderStyle.Solid</td></tr></table>       |
| BorderThickness        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>2</code><td style="background-color:#ffcccc; width:50%;">0</td></tr></table>                                      |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                                                  |
| FocusedBorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;">0</td></tr></table>                                      |
| Font                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Font.&#39;Segoe UI&#39;</code><td style="background-color:#ffcccc; width:50%;">Font.'Open Sans'</td></tr></table> |
| FontWeight             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>FontWeight.Bold</code><td style="background-color:#ffcccc; width:50%;">FontWeight.Normal</td></tr></table>        |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>112</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                                   |
| Italic                 | <code>false</code>                                                                                                                                                                             |
| LineHeight             | <code>1.2</code>                                                                                                                                                                               |
| Overflow               | <code>Overflow.Hidden</code>                                                                                                                                                                   |
| PaddingBottom          | <code>5</code>                                                                                                                                                                                 |
| PaddingLeft            | <code>5</code>                                                                                                                                                                                 |
| PaddingRight           | <code>5</code>                                                                                                                                                                                 |
| PaddingTop             | <code>5</code>                                                                                                                                                                                 |
| Size                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>31</code><td style="background-color:#ffcccc; width:50%;">13</td></tr></table>                                    |
| Strikethrough          | <code>false</code>                                                                                                                                                                             |
| Underline              | <code>false</code>                                                                                                                                                                             |
| VerticalAlign          | <code>VerticalAlign.Middle</code>                                                                                                                                                              |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>640</code><td style="background-color:#ffcccc; width:50%;">150</td></tr></table>                                  |
| X                      | <code>0</code>                                                                                                                                                                                 |
| Y                      | <code>0</code>                                                                                                                                                                                 |
| ZIndex                 | <code>1</code>                                                                                                                                                                                 |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                               |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table>          |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 0, 0, 1)</td></tr><tr><td style="background-color:#FF0000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table>           |
| DisabledBorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(56, 56, 56, 1)</td></tr><tr><td style="background-color:#383838"></td></tr></table></td></tr></table>          |
| DisabledColor       | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(161, 159, 157, 1)</td></tr><tr><td style="background-color:#A19F9D"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table></td></tr></table> |
| DisabledFill        | <table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table>                                                                                                                                                                                                                                                                                                     |
| Fill                | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table>       |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                                       |
| HoverBorderColor    | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                                       |
| HoverColor          | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                             |
| HoverFill           | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                              |
| PressedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                                       |
| PressedColor        | <code>Self.Color</code>                                                                                                                                                                                                                                                                                                                                                                                             |
| PressedFill         | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                                                                                              |

### Child & Parent Controls

| Property       | Value       |
| -------------- | ----------- |
| Parent Control | MyIncidents |

## lbl\_noincidents

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![label](resources/label.png) | Type: label |

### Data

| Property | Value                                                                                                                                                                                                         |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Live     | <code>Live.Off</code>                                                                                                                                                                                         |
| Role     | <code>TextRole.Default</code>                                                                                                                                                                                 |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;There are no incidents to show here.&quot;</code><td style="background-color:#ffcccc; width:50%;">"Text"</td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                                          |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Align.Center</code><td style="background-color:#ffcccc; width:50%;">Align.Left</td></tr></table>                  |
| BorderStyle            | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.None</code><td style="background-color:#ffcccc; width:50%;">BorderStyle.Solid</td></tr></table>       |
| BorderThickness        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>2</code><td style="background-color:#ffcccc; width:50%;">0</td></tr></table>                                      |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                                                  |
| FocusedBorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>4</code><td style="background-color:#ffcccc; width:50%;">0</td></tr></table>                                      |
| Font                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Font.&#39;Segoe UI&#39;</code><td style="background-color:#ffcccc; width:50%;">Font.'Open Sans'</td></tr></table> |
| FontWeight             | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>FontWeight.Semibold</code><td style="background-color:#ffcccc; width:50%;">FontWeight.Normal</td></tr></table>    |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>110</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                                   |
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
| Visible                | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>CountRows(gal_myincidents.AllItems) = 0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>640</code><td style="background-color:#ffcccc; width:50%;">150</td></tr></table>                                  |
| X                      | <code>0</code>                                                                                                                                                                                 |
| Y                      | <code>549</code>                                                                                                                                                                               |
| ZIndex                 | <code>9</code>                                                                                                                                                                                 |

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

| Property       | Value       |
| -------------- | ----------- |
| Parent Control | MyIncidents |

## NextArrow1

| Property                    | Value      |
| --------------------------- | ---------- |
| ![icon](resources/icon.png) | Type: icon |

### Behavior

| Property | Value                                                                                                                                                                                                                  |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Select(Parent); Navigate(ReportIncident);ViewForm(frm_incident)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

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
| Height        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>92</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| Icon          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Icon.ChevronRight</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| PaddingBottom | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>16</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| PaddingLeft   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>16</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| PaddingRight  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>16</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| PaddingTop    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>16</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| TabIndex      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>-1</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| Width         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>62</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| X             | <code>572</code>                                                                                                                                                         |
| Y             | <code>6</code>                                                                                                                                                           |
| ZIndex        | <code>4</code>                                                                                                                                                           |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                      |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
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

| Property       | Value            |
| -------------- | ---------------- |
| Parent Control | gal\_myincidents |

## Rectangle1

| Property                              | Value           |
| ------------------------------------- | --------------- |
| ![rectangle](resources/rectangle.png) | Type: rectangle |

### Behavior

| Property | Value                                                                                                                                                                 |
| -------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Select(Parent)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property        | Value                                                                                                                                                                      |
| --------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderStyle     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>   |
| BorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                   |
| DisplayMode     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>    |
| Height          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>104</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| TabIndex        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>-1</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                  |
| Visible         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.IsSelected</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| Width           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>10</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                  |
| X               | <code>0</code>                                                                                                                                                             |
| Y               | <code>0</code>                                                                                                                                                             |
| ZIndex          | <code>6</code>                                                                                                                                                             |

### Color Properties

| Property           | Value                                                                                                                                                                                                                                                                                                                                      |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| DisabledFill       | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                     |
| Fill               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| FocusedBorderColor | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                              |
| HoverFill          | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                     |
| PressedFill        | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value            |
| -------------- | ---------------- |
| Parent Control | gal\_myincidents |

## Separator2

| Property                              | Value           |
| ------------------------------------- | --------------- |
| ![rectangle](resources/rectangle.png) | Type: rectangle |

### Behavior

| Property | Value                                                                                                                                                                 |
| -------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Select(Parent)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property        | Value                                                                                                                                                                    |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderStyle     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>BorderStyle.Solid</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |
| BorderThickness | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| DisplayMode     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>DisplayMode.Edit</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>  |
| Height          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>2</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                 |
| TabIndex        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>-1</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                |
| Width           | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>640</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>               |
| X               | <code>0</code>                                                                                                                                                           |
| Y               | <code>102</code>                                                                                                                                                         |
| ZIndex          | <code>5</code>                                                                                                                                                           |

### Color Properties

| Property           | Value                                                                                                                                                                                                                                                                                                                                      |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| BorderColor        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table>       |
| DisabledFill       | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                     |
| Fill               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td></td></tr></table></td></tr></table> |
| FocusedBorderColor | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                              |
| HoverFill          | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                     |
| PressedFill        | <code>Self.Fill</code>                                                                                                                                                                                                                                                                                                                     |

### Child & Parent Controls

| Property       | Value            |
| -------------- | ---------------- |
| Parent Control | gal\_myincidents |

## Subtitle1

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![label](resources/label.png) | Type: label |

### Behavior

| Property | Value                                                                                                                                                                 |
| -------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Select(Parent)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property | Value                                                                                                                                                                                       |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Live     | <code>Live.Off</code>                                                                                                                                                                       |
| Role     | <code>TextRole.Default</code>                                                                                                                                                               |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.&#39;Reported On&#39;</code><td style="background-color:#ffcccc; width:50%;">"Text"</td></tr></table> |

### Design

| Property      | Value                                                                                                                                                                                                                                   |
| ------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align         | <code>Align.Left</code>                                                                                                                                                                                                                 |
| BorderStyle   | <code>BorderStyle.Solid</code>                                                                                                                                                                                                          |
| DisplayMode   | <code>DisplayMode.Edit</code>                                                                                                                                                                                                           |
| Font          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Font.&#39;Segoe UI&#39;</code><td style="background-color:#ffcccc; width:50%;">Font.'Open Sans'</td></tr></table>                                          |
| FontWeight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(ThisItem.IsSelected, FontWeight.Semibold, FontWeight.Normal)</code><td style="background-color:#ffcccc; width:50%;">FontWeight.Normal</td></tr></table> |
| Height        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Self.Size * 1.8</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                                                                |
| Overflow      | <code>Overflow.Hidden</code>                                                                                                                                                                                                            |
| PaddingBottom | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                                                               |
| PaddingLeft   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                                                              |
| PaddingRight  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                                                               |
| PaddingTop    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                                                               |
| Size          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;">13</td></tr></table>                                                                             |
| TabIndex      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>-1</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                               |
| VerticalAlign | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>VerticalAlign.Top</code><td style="background-color:#ffcccc; width:50%;">VerticalAlign.Middle</td></tr></table>                                            |
| Width         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Title1.Width</code><td style="background-color:#ffcccc; width:50%;">150</td></tr></table>                                                                  |
| X             | <code>110</code>                                                                                                                                                                                                                        |
| Y             | <code>66</code>                                                                                                                                                                                                                         |
| ZIndex        | <code>3</code>                                                                                                                                                                                                                          |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                               |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table>          |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(230, 230, 230, 1)</td></tr><tr><td style="background-color:#E6E6E6"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table>       |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(56, 56, 56, 1)</td></tr><tr><td style="background-color:#383838"></td></tr></table>                                                                                                                                                                                                                                                                                                  |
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

| Property       | Value            |
| -------------- | ---------------- |
| Parent Control | gal\_myincidents |

## Title1

| Property                      | Value       |
| ----------------------------- | ----------- |
| ![label](resources/label.png) | Type: label |

### Behavior

| Property | Value                                                                                                                                                                 |
| -------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| OnSelect | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Select(Parent)</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Data

| Property | Value                                                                                                                                                                         |
| -------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Live     | <code>Live.Off</code>                                                                                                                                                         |
| Role     | <code>TextRole.Default</code>                                                                                                                                                 |
| Text     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>ThisItem.Subject</code><td style="background-color:#ffcccc; width:50%;">"Text"</td></tr></table> |

### Design

| Property      | Value                                                                                                                                                                                                                                   |
| ------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align         | <code>Align.Left</code>                                                                                                                                                                                                                 |
| BorderStyle   | <code>BorderStyle.Solid</code>                                                                                                                                                                                                          |
| DisplayMode   | <code>DisplayMode.Edit</code>                                                                                                                                                                                                           |
| Font          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Font.&#39;Segoe UI&#39;</code><td style="background-color:#ffcccc; width:50%;">Font.'Open Sans'</td></tr></table>                                          |
| FontWeight    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>If(ThisItem.IsSelected, FontWeight.Semibold, FontWeight.Normal)</code><td style="background-color:#ffcccc; width:50%;">FontWeight.Normal</td></tr></table> |
| Height        | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Self.Size * 1.8</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                                                                |
| Overflow      | <code>Overflow.Hidden</code>                                                                                                                                                                                                            |
| PaddingBottom | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                                                               |
| PaddingLeft   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>12</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                                                              |
| PaddingRight  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                                                               |
| PaddingTop    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                                                               |
| Size          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>20</code><td style="background-color:#ffcccc; width:50%;">13</td></tr></table>                                                                             |
| TabIndex      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>-1</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table>                                                                               |
| VerticalAlign | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>VerticalAlign.Top</code><td style="background-color:#ffcccc; width:50%;">VerticalAlign.Middle</td></tr></table>                                            |
| Width         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Parent.TemplateWidth - 173</code><td style="background-color:#ffcccc; width:50%;">150</td></tr></table>                                                    |
| X             | <code>110</code>                                                                                                                                                                                                                        |
| Y             | <code>17</code>                                                                                                                                                                                                                         |
| ZIndex        | <code>2</code>                                                                                                                                                                                                                          |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                               |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table>          |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table>       |
| DisabledBorderColor | <table border="0"><tr><td>RGBA(56, 56, 56, 1)</td></tr><tr><td style="background-color:#383838"></td></tr></table>                                                                                                                                                                                                                                                                                                  |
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

| Property       | Value            |
| -------------- | ---------------- |
| Parent Control | gal\_myincidents |

## txt\_incidentsearch

| Property                    | Value      |
| --------------------------- | ---------- |
| ![text](resources/text.png) | Type: text |

### Data

| Property    | Value                                                                                                                                                                               |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Default     | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;&quot;</code><td style="background-color:#ffcccc; width:50%;">"Text input"</td></tr></table>     |
| DelayOutput | <code>false</code>                                                                                                                                                                  |
| HintText    | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>&quot;Search Incidents&quot;</code><td style="background-color:#ffcccc; width:50%;"></td></tr></table> |

### Design

| Property               | Value                                                                                                                                                                                          |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Align                  | <code>Align.Left</code>                                                                                                                                                                        |
| BorderStyle            | <code>BorderStyle.Solid</code>                                                                                                                                                                 |
| BorderThickness        | <code>2</code>                                                                                                                                                                                 |
| DisplayMode            | <code>DisplayMode.Edit</code>                                                                                                                                                                  |
| FocusedBorderThickness | <code>4</code>                                                                                                                                                                                 |
| Font                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>Font.&#39;Segoe UI&#39;</code><td style="background-color:#ffcccc; width:50%;">Font.'Open Sans'</td></tr></table> |
| FontWeight             | <code>FontWeight.Normal</code>                                                                                                                                                                 |
| Format                 | <code>TextFormat.Text</code>                                                                                                                                                                   |
| Height                 | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>62</code><td style="background-color:#ffcccc; width:50%;">40</td></tr></table>                                    |
| Italic                 | <code>false</code>                                                                                                                                                                             |
| Mode                   | <code>TextMode.SingleLine</code>                                                                                                                                                               |
| RadiusBottomLeft       | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                      |
| RadiusBottomRight      | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                      |
| RadiusTopLeft          | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                      |
| RadiusTopRight         | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>0</code><td style="background-color:#ffcccc; width:50%;">5</td></tr></table>                                      |
| Size                   | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>21</code><td style="background-color:#ffcccc; width:50%;">13</td></tr></table>                                    |
| Strikethrough          | <code>false</code>                                                                                                                                                                             |
| Underline              | <code>false</code>                                                                                                                                                                             |
| VirtualKeyboardMode    | <code>VirtualKeyboardMode.Auto</code>                                                                                                                                                          |
| Width                  | <table border="0"><tr><td style="background-color:#ccffcc; width:50%;"><code>425</code><td style="background-color:#ffcccc; width:50%;">320</td></tr></table>                                  |
| X                      | <code>215</code>                                                                                                                                                                               |
| Y                      | <code>107</code>                                                                                                                                                                               |
| ZIndex                 | <code>6</code>                                                                                                                                                                                 |

### Color Properties

| Property            | Value                                                                                                                                                                                                                                                                                                                                                                                                               |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BorderColor         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(245, 245, 245, 1)</td></tr><tr><td style="background-color:#F5F5F5"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table>    |
| Color               | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(50, 49, 48, 1)</td></tr><tr><td style="background-color:#323130"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table>          |
| DisabledBorderColor | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 0)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table></td></tr></table>       |
| DisabledColor       | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(161, 159, 157, 1)</td></tr><tr><td style="background-color:#A19F9D"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(166, 166, 166, 1)</td></tr><tr><td style="background-color:#A6A6A6"></td></tr></table></td></tr></table> |
| DisabledFill        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(242, 242, 241, 0)</td></tr><tr><td style="background-color:#F2F2F1"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(244, 244, 244, 1)</td></tr><tr><td style="background-color:#F4F4F4"></td></tr></table></td></tr></table> |
| Fill                | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(230, 230, 230, 1)</td></tr><tr><td style="background-color:#E6E6E6"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td></tr></table> |
| FocusedBorderColor  | <code>Self.BorderColor</code>                                                                                                                                                                                                                                                                                                                                                                                       |
| HoverBorderColor    | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(16, 110, 190, 1)</td></tr><tr><td style="background-color:#106EBE"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 18, 107, 1)</td></tr><tr><td style="background-color:#00126B"></td></tr></table></td></tr></table>     |
| HoverColor          | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(50, 49, 48, 1)</td></tr><tr><td style="background-color:#323130"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(0, 0, 0, 1)</td></tr><tr><td style="background-color:#000000"></td></tr></table></td></tr></table>          |
| HoverFill           | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>RGBA(186, 202, 226, 1)</td></tr><tr><td style="background-color:#BACAE2"></td></tr></table></td></tr></table> |
| PressedBorderColor  | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(0, 120, 212, 1)</td></tr><tr><td style="background-color:#0078D4"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>Self.HoverBorderColor</td></tr></table></td></tr></table>                                                       |
| PressedColor        | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(50, 49, 48, 1)</td></tr><tr><td style="background-color:#323130"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>Self.Color</td></tr></table></td></tr></table>                                                                   |
| PressedFill         | <table border="0"><tr><td style="width:50%; background-color:#ccffcc; color:black;"><table border="0"><tr><td>RGBA(255, 255, 255, 1)</td></tr><tr><td style="background-color:#FFFFFF"></td></tr></table></td><td style="width:50%; background-color:#ffcccc; color:black;"><table border="0"><tr><td>Self.Fill</td></tr></table></td></tr></table>                                                                 |

### Child & Parent Controls

| Property       | Value       |
| -------------- | ----------- |
| Parent Control | MyIncidents |
