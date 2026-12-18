import SwiftUI

// Guest SwiftUI fixture: a minimal list-style app compiled against the
// guest SwiftUI (OpenSwiftUI renamed to module SwiftUI). Exercises App,
// WindowGroup, VStack, ForEach, Text, Button and @State.
// OpenSwiftUI 0.26.0 implements Button (Status: Complete) and wires the
// UIKit hosting gesture system (UIKitResponderEventBindingBridge), so
// Increment is a plain SwiftUI Button; tapping it raises the count.
//
// Expected behavior when run: three rows, a count label starting at 0,
// and an Increment button that raises it when tapped.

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
            Button("Increment") {
                count += 1
            }
        }
    }
}
