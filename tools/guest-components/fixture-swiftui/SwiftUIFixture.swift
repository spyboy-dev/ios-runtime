import SwiftUI

// Guest SwiftUI fixture: a minimal list-style app compiled against the
// guest SwiftUI (OpenSwiftUI renamed to module SwiftUI). Exercises App,
// WindowGroup, VStack, ForEach, Text, Button and @State. OpenSwiftUI
// 0.20.0 has no List view yet, so rows are a VStack + ForEach. The
// LongPressGesture / onLongPressGesture rows gate the 0.20.0 backport
// (upstream d940c196): the fixture only compiles and binds if the
// guest SwiftUI exports them.
//
// Expected behavior when run: window titled by the scene, three rows,
// a count label starting at 0, and an Increment button that raises it.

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
    @GestureState private var isPressing = false
    @State private var longPressCount = 0

    var body: some View {
        VStack {
            Text("SwiftUI Fixture")
            ForEach(0..<3, id: \.self) { row in
                Text("Row \(row)")
            }
            Text("Count: \(count)")
            Button(action: { count += 1 }) {
                Text("Increment")
            }
            Text("Long presses: \(longPressCount)\(isPressing ? " (pressing)" : "")")
                .gesture(
                    LongPressGesture(minimumDuration: 0.5, maximumDistance: 10)
                        .updating($isPressing) { currentState, gestureState, _ in
                            gestureState = currentState
                        }
                        .onEnded { finished in
                            if finished { longPressCount += 1 }
                        }
                )
            Text("Hold me")
                .onLongPressGesture(
                    minimumDuration: 0.5,
                    maximumDistance: 10,
                    perform: { longPressCount += 1 },
                    onPressingChanged: { _ in }
                )
        }
    }
}
