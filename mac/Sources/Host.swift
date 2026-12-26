import Foundation

typealias Message = [String: Any]

/// The shared host in Rust. It answers one message at a time, away from the main thread.
final class Host {
    private let desk: OpaquePointer
    private let queue = DispatchQueue(label: "docgit.host", qos: .userInitiated)

    init?(folder: URL) {
        let path = Array(folder.path.utf8)
        guard let desk = docgit_open(path, path.count) else { return nil }
        self.desk = desk
    }

    /// `path` is what the person chose in a dialog.
    func call(
        _ message: Message, window: UInt64, path: String? = nil,
        done: @escaping (Message) -> Void
    ) {
        queue.async { [self] in
            guard let data = try? JSONSerialization.data(withJSONObject: message) else { return }
            let bytes = [UInt8](data)
            var length = 0
            let answer: UnsafeMutablePointer<UInt8>
            if let path {
                let path = Array(path.utf8)
                answer = docgit_call(desk, window, bytes, bytes.count, path, path.count, &length)
            } else {
                answer = docgit_call(desk, window, bytes, bytes.count, nil, 0, &length)
            }
            let reply = take(answer, length) as? Message ?? ["error": "storage"]
            DispatchQueue.main.async { done(reply) }
        }
    }

    func arrivals(done: @escaping ([Message]) -> Void) {
        queue.async { [self] in
            var length = 0
            let found = take(docgit_arrivals(desk, &length), length) as? [Message] ?? []
            if !found.isEmpty { DispatchQueue.main.async { done(found) } }
        }
    }

    func leave(_ window: UInt64) {
        queue.async { [self] in docgit_leave(desk, window) }
    }

    /// Leave a helper that puts a new version in place once this app has ended.
    func restart() { queue.sync { docgit_restart(desk) } }

    /// Wait for the work already given.
    func finish() { queue.sync {} }

    private func take(_ answer: UnsafeMutablePointer<UInt8>, _ length: Int) -> Any? {
        defer { docgit_free(answer, length) }
        return try? JSONSerialization.jsonObject(with: Data(bytes: answer, count: length))
    }
}
