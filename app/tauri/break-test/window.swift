// Says where an app's window is: "covers", "WIDTHxHEIGHT" or "none".
//   window <process id>
import AppKit

let pid = Int(CommandLine.arguments[1])!
let screen = CGDisplayBounds(CGMainDisplayID())
let all =
  CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID)
  as! [[String: Any]]

// Front to back. The menu bar and its icons are on layers 24 and up.
let windows = all.filter { ($0[kCGWindowLayer as String] as! Int) < 20 }
let mine = windows.firstIndex { $0[kCGWindowOwnerPID as String] as! Int == pid }

if let mine {
  let bounds = CGRect(
    dictionaryRepresentation: windows[mine][kCGWindowBounds as String] as! CFDictionary)!
  if bounds == screen && mine == 0 {
    print("covers")
  } else if bounds == screen {
    print("behind \(windows[0][kCGWindowOwnerName as String] ?? "another app")")
  } else {
    print("\(Int(bounds.width))x\(Int(bounds.height))")
  }
} else {
  print("none")
}
