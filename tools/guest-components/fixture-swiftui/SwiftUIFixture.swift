import SwiftUI
import UIKit

// Guest SwiftUI fixture: a minimal list-style app compiled against the
// guest SwiftUI (OpenSwiftUI renamed to module SwiftUI). Exercises App,
// WindowGroup, VStack, ForEach, Text, UIViewRepresentable and @State.
// OpenSwiftUI 0.20.0 has no List view yet, so rows are a VStack +
// ForEach. Its Button is an empty stub (body is EmptyView, the action
// is discarded) and the UIKit hosting gesture system is not wired
// (gestureContainerFactory/eventBindingBridgeFactory are commented
// out in _UIHostingView), so Increment is a real UIButton through
// UIViewRepresentable; target-action raises the count.
//
// Expected behavior when run: window titled by the scene, three rows,
// a count label starting at 0, and an Increment button that raises it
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
            IncrementButton(count: $count)
        }
    }
}

struct IncrementButton: UIViewRepresentable {
    @Binding var count: Int

    func makeCoordinator() -> Coordinator {
        Coordinator(count: $count)
    }

    func makeUIView(context: Context) -> UIButton {
        let button = UIButton(type: .system)
        button.setTitle("Increment", for: .normal)
        button.addTarget(
            context.coordinator,
            action: #selector(Coordinator.increment),
            for: .touchUpInside
        )
        return button
    }

    func updateUIView(_ uiView: UIButton, context: Context) {
        context.coordinator.count = $count
    }

    final class Coordinator: NSObject {
        var count: Binding<Int>

        init(count: Binding<Int>) {
            self.count = count
        }

        @objc func increment() {
            count.wrappedValue += 1
        }
    }
}
