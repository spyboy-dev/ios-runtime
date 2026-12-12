import SwiftUI

// Guest SwiftUI fixture: a minimal list-style app compiled against the
// guest SwiftUI (OpenSwiftUI renamed to module SwiftUI). Exercises App,
// WindowGroup, VStack, ForEach, Text, tap gesture and @State.
// OpenSwiftUI 0.20.0 has no List view yet, so rows are a VStack +
// ForEach, and its Button is an empty stub (body is EmptyView, the
// action is discarded), so Increment is a Text with onTapGesture.
//
// Expected behavior when run: window titled by the scene, three rows,
// a count label starting at 0, and an Increment label that raises it
// when tapped.

@main
struct SwiftUIFixtureApp: App {
    var body: some Scene {
        WindowGroup {
            ContentView()
        }
    }
}

struct ContentView: View {
    @State private var count = 0

    var body: some View {
        VStack {
            Text("SwiftUI Fixture")
            ForEach(0..<3, id: \.self) { row in
                Text("Row \(row)")
            }
            Text("Count: \(count)")
            Text("Increment")
                .onTapGesture { count += 1 }
        }
    }
}
