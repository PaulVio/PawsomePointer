# Sets something in a pet that runs, the way its window with the settings does. The other scripts take it in with a dot.
Add-Type @'
using System;using System.Text;using System.Runtime.InteropServices;
public static class Note { [StructLayout(LayoutKind.Sequential)] struct Data { public IntPtr kind; public int bytes; public IntPtr text; }
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern IntPtr FindWindowW(string c,string t);
  [DllImport("user32.dll")] static extern IntPtr SendMessageW(IntPtr h,uint m,IntPtr w,ref Data d);
  [DllImport("user32.dll")] static extern bool PostMessageW(IntPtr h,uint m,IntPtr w,IntPtr l);
  // 1 is for settings that were chosen; see app/src/link.rs.
  public static bool Set(string text) { var b = Encoding.UTF8.GetBytes(text); var at = GCHandle.Alloc(b, GCHandleType.Pinned); try { var d = new Data { kind = (IntPtr)0x50570201, bytes = b.Length, text = at.AddrOfPinnedObject() }; return SendMessageW(FindWindowW("PawsomePointer", "PawsomePointer"), 0x4A, IntPtr.Zero, ref d) != IntPtr.Zero; } finally { at.Free(); } }
  public static bool ClosePanel() { var h = FindWindowW("PawsomePointerSettings", "PawsomePointer"); return h != IntPtr.Zero && PostMessageW(h, 0x10, IntPtr.Zero, IntPtr.Zero); } }
'@
# Everything as it is in the file, except for what is given: Tell $cfg @{ size = 200; pointer = '"paw"' }
function Tell($cfg, $what) { $s = [IO.File]::ReadAllText($cfg); foreach ($k in $what.Keys) { $new = "$k = $($what[$k])"; if ($s -match "(?m)^$k = ") { $s = [regex]::Replace($s, "(?m)^$k = [^\r\n]*", $new) } else { $s += "$new`n" } }; if (-not [Note]::Set($s)) { throw 'the pet did not take it' } }
# So that the first start is not the first: that one would open the window.
function Not-First($dir) { [IO.File]::WriteAllText((Join-Path $dir 'config.toml'), "size = 128`n") }
