import XCTest
@testable import Aquila

final class AquilaTests: XCTestCase {
    func testRuntimeLifecycle() {
        let rt = AquilaRuntime()
        // Just ensuring no crash on init/deinit
        _ = rt
    }
    
    func testAsyncTask() async {
        let rt = AquilaRuntime()
        let expectation = XCTestExpectation(description: "Task finishes")
        
        let task = rt.submit {
            print("Test Executing")
        }
        
        await task.value()
        expectation.fulfill()
        
        await fulfillment(of: [expectation], timeout: 2.0)
    }
}
