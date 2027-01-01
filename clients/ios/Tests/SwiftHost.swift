import Foundation

@main
struct SwiftHost {
    static func main() {
        guard let a = IslandSession(seed: 42), let b = IslandSession(seed: 7) else {
            fatalError("Could not open two independent native sessions")
        }
        precondition(a.frame.valid == 1 && a.frame.x == 16500)
        precondition(a.step(dx: 100, dz: 0))
        precondition(a.frame.x == 16560 && a.frame.tick == 1)
        precondition(b.frame.tick == 0)
        precondition(a.tile(x: 16, z: 16) != nil && a.tile(x: -1, z: 0) == nil)
        guard let snapshot = a.snapshot() else { fatalError("Missing snapshot") }
        precondition(b.restore(snapshot))
        precondition(a.frame.x == b.frame.x && a.frame.tick == b.frame.tick)
        precondition(b.snapshot() == snapshot)
        precondition(!b.restore(Data([0xff])))
        precondition(b.snapshot() == snapshot)
        precondition(a.close() && !a.close() && a.frame.valid == 0)
        precondition(a.snapshot() == nil)
        precondition(b.close())
        print("Swift native host verified \(snapshot.count) portable bytes, independent Rust handles, and exact restore")
    }
}
