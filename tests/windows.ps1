# The finished fonts as Windows reads them: DirectWrite (through WPF), the older GDI+ and GDI.    powershell -File tests/windows.ps1 FOLDER
# FOLDER holds one folder for each family with its four .ttf files. Runs in the PowerShell that every Windows has.
param([Parameter(Mandatory = $true)][string]$Folder)
$ErrorActionPreference = 'Stop'
Add-Type -ReferencedAssemblies PresentationCore, WindowsBase, System.Xaml, System.Drawing -TypeDefinition @'
using System; using System.Collections.Generic; using System.Globalization; using System.Runtime.InteropServices; using System.Windows; using System.Windows.Media;
public static class FontCheck {
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] struct Metric {
    public int Height, Ascent, Descent, Internal, External, Average, Widest, Weight, Overhang, AspectX, AspectY;
    public char First, Last, Default, Break; public byte Italic, Underlined, Struck, Pitch, CharSet; }
  [DllImport("gdi32.dll", CharSet = CharSet.Unicode)] static extern int AddFontResourceExW(string file, uint how, IntPtr zero);
  [DllImport("gdi32.dll", CharSet = CharSet.Unicode)] static extern bool RemoveFontResourceExW(string file, uint how, IntPtr zero);
  [DllImport("gdi32.dll")] static extern IntPtr CreateCompatibleDC(IntPtr dc);
  [DllImport("gdi32.dll")] static extern bool DeleteDC(IntPtr dc);
  [DllImport("gdi32.dll")] static extern bool DeleteObject(IntPtr o);
  [DllImport("gdi32.dll")] static extern IntPtr SelectObject(IntPtr dc, IntPtr o);
  [DllImport("gdi32.dll", CharSet = CharSet.Unicode)] static extern IntPtr CreateFontW(int h, int w, int e, int o, int weight, uint italic, uint under, uint strike, uint set, uint prec, uint clip, uint quality, uint pitch, string face);
  [DllImport("gdi32.dll", CharSet = CharSet.Unicode)] static extern int GetTextFaceW(IntPtr dc, int n, System.Text.StringBuilder name);
  [DllImport("gdi32.dll", CharSet = CharSet.Unicode)] static extern bool GetTextMetricsW(IntPtr dc, out Metric m);
  const uint Private = 0x10;
  public static string Family(string file) { string n; return new GlyphTypeface(new Uri(file)).Win32FamilyNames.TryGetValue(new CultureInfo("en-US"), out n) ? n : ""; }
  // DirectWrite: opens, right style, every width 0 or whole cells, every shape can be read
  public static string[] Modern(string file, bool bold, bool italic, out int glyphs) {
    List<string> bad = new List<string>(); GlyphTypeface g = new GlyphTypeface(new Uri(file)); glyphs = g.GlyphCount;
    if ((g.Weight.ToOpenTypeWeight() >= 600) != bold) bad.Add("weight " + g.Weight);
    if ((g.Style != FontStyles.Normal) != italic) bad.Add("style " + g.Style);
    ushort a; if (!g.CharacterToGlyphMap.TryGetValue('a', out a)) { bad.Add("no letter a"); return bad.ToArray(); }
    double cell = g.AdvanceWidths[a]; int odd = 0, broken = 0;
    for (int i = 1; i < g.GlyphCount; i++) {
      double cells = g.AdvanceWidths[(ushort)i] / cell; if (Math.Abs(cells - Math.Round(cells)) > 0.002) odd++;
      try { Rect r = g.GetGlyphOutline((ushort)i, 100, 100).Bounds; if (!r.IsEmpty && (r.Width > 5000 || r.Height > 5000)) broken++; } catch (Exception) { broken++; } }
    if (odd > 0) bad.Add(odd + " glyphs without whole cells"); if (broken > 0) bad.Add(broken + " shapes cannot be read");
    foreach (int c in new int[] { 'a', 'M', '0', '=', 0x2500, 0x0645 }) { ushort k; if (g.CharacterToGlyphMap.TryGetValue(c, out k) && g.GetGlyphOutline(k, 100, 100).Bounds.IsEmpty) bad.Add("U+" + c.ToString("X4") + " is empty"); }
    return bad.ToArray(); }
  // GDI and GDI+: one family with four styles, and the old programs see equal widths
  public static string[] Old(string family, string[] files) {
    List<string> bad = new List<string>();
    using (System.Drawing.Text.PrivateFontCollection all = new System.Drawing.Text.PrivateFontCollection()) {
      foreach (string f in files) all.AddFontFile(f);
      if (all.Families.Length != 1) bad.Add("GDI+ sees " + all.Families.Length + " families");
      else foreach (System.Drawing.FontStyle s in new System.Drawing.FontStyle[] { System.Drawing.FontStyle.Regular, System.Drawing.FontStyle.Bold, System.Drawing.FontStyle.Italic, System.Drawing.FontStyle.Bold | System.Drawing.FontStyle.Italic })
        if (!all.Families[0].IsStyleAvailable(s)) bad.Add("GDI+ has no " + s); }
    foreach (string f in files) if (AddFontResourceExW(f, Private, IntPtr.Zero) == 0) bad.Add("GDI does not take " + f);
    IntPtr dc = CreateCompatibleDC(IntPtr.Zero);
    for (int i = 0; i < 4; i++) {
      IntPtr font = CreateFontW(-40, 0, 0, 0, i % 2 == 1 ? 700 : 400, i > 1 ? 1u : 0u, 0, 0, 1, 0, 0, 0, 0, family), old = SelectObject(dc, font);
      System.Text.StringBuilder name = new System.Text.StringBuilder(64); Metric m; GetTextFaceW(dc, 64, name); GetTextMetricsW(dc, out m);
      if (name.ToString() != family) bad.Add("GDI gives " + name + " instead of " + family); else if ((m.Pitch & 1) != 0) bad.Add("GDI: widths are not fixed in style " + i);
      SelectObject(dc, old); DeleteObject(font); }
    DeleteDC(dc); foreach (string f in files) RemoveFontResourceExW(f, Private, IntPtr.Zero);
    return bad.ToArray(); }
}
'@
$bad = 0; $families = 0
foreach ($d in Get-ChildItem -LiteralPath $Folder -Directory) {
  $files = @(Get-ChildItem -LiteralPath $d.FullName -Filter *.ttf | ForEach-Object { $_.FullName }); if ($files.Count -eq 0) { continue }
  $families++; $names = @{}
  foreach ($f in $files) {
    $n = 0; $style = ($f -replace '^.*-', '')
    try { $faults = @([FontCheck]::Modern($f, ($style -like '*Bold*'), ($style -like '*Italic*'), [ref]$n)); $names[[FontCheck]::Family($f)] = 1 } catch { $faults = @("cannot be opened: $($_.Exception.Message)") }
    if ($faults.Count) { $bad++; Write-Output "BAD   $($d.Name) ${style}: $($faults -join '; ')" } else { Write-Output "ok    $($d.Name) ${style}: $n glyphs" }
  }
  if ($names.Count -ne 1) { $bad++; Write-Output "BAD   $($d.Name): $($names.Count) family names: $($names.Keys -join ', ')"; continue }
  if ($files.Count -eq 4) {
    $faults = @([FontCheck]::Old(@($names.Keys)[0], [string[]]$files))
    if ($faults.Count) { $bad++; Write-Output "BAD   $($d.Name) in older programs: $($faults -join '; ')" } else { Write-Output "ok    $($d.Name) in older programs: one family, four styles, fixed widths" }
  }
}
if ($families -eq 0) { Write-Output "BAD   no finished fonts in $Folder"; exit 1 }
Write-Output "windows: $families families, $bad faults"; if ($bad) { exit 1 }
