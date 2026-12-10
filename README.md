# ZDNucleoSwift

使用 BoltFFI 将 helix-editor/nucleo 接入 Apple 平台，支持 Swift Package Manager 和 CocoaPods。Swift 模块名为 **ZDNucleo**，提供模糊匹配、排序、高亮和增量后台搜索。

工程结构参考相邻的 ZDTaffySwift：Rust 实现 → BoltFFI 生成 Swift/C 绑定 → 静态 XCFramework → SwiftPM。

## 支持平台

| 平台 | 最低系统 | XCFramework 架构 |
| --- | --- | --- |
| iOS | 15.0 | arm64 |
| iOS Simulator | 15.0 | arm64、x86_64 |
| macOS | 12.0 | arm64、x86_64 |
| Mac Catalyst | 15.0 | arm64、x86_64 |
| tvOS / Simulator | 15.0 | arm64 / arm64、x86_64 |
| watchOS | 8.0 | armv7k、arm64_32；另含面向 watchOS 26+ 的 arm64 |
| watchOS Simulator | 8.0 | arm64、x86_64 |
| visionOS / Simulator | 1.0 | arm64 |

部署版本同时设置在 Package.swift 和 Rust 构建环境中，CI 会检查静态库内每个 Mach-O 对象的实际最低版本。旧 watch 架构使用固定日期的 nightly 编译标准库；新 arm64 watch target 的最低版本由 Rust 定为 26.0，不影响旧架构的 watchOS 8 支持。构建旧设备应用还需要支持该架构的 Xcode/SDK。

本地 Xcode 27.2 的工程校验最低接受 watchOS 9，并移除了 armv7k 工程构建。因此验证脚本分别检查：Swift 源码在 armv7k / arm64_32 的 watchOS 8 目标下直接编译、Rust 静态库对象的实际最低版本，以及当前 SDK 允许的版本下的 SwiftPM 工程构建。Package.swift 仍声明 watchOS 8；这些检查不包含 watchOS 8 真机运行测试。

## 首次构建与安装

需要 macOS、完整 Xcode（选择其 Command Line Tools，安装相关平台 SDK）、Python 3、rustup 和 Swift 6.0 或以上。工具版本记录在 `rust-toolchain.toml` 和 `scripts/versions.sh`：

- Rust 1.100.1。
- BoltFFI crate 与 CLI 均为 0.32.1。
- nucleo 0.5.0、nucleo-matcher 0.3.1。
- nightly-2026-11-13 + rust-src：用于旧 watchOS 架构和部分 Intel 模拟器 target。

```bash
git clone https://github.com/faimin/ZDNucleoSwift.git
cd ZDNucleoSwift
rustup toolchain install 1.100.1 --profile minimal --component rustfmt,clippy
cargo install boltffi_cli --version 0.32.1 --locked
./scripts/build-xcframework.sh
swift test
```

构建脚本会安装缺少的交叉编译标准库和固定日期的 nightly，首次运行需要联网。输出为 `Artifacts/ZDNucleo.xcframework`；Swift/C 绑定源码已提交，二进制产物不提交到 Git。

**请先构建，再添加本地 Swift Package。** 当前采用本地 XCFramework 分发，直接把远程仓库 URL 添加到 Xcode 不能完成首次解析。可以在 Xcode 中选择 Add Local Package，或者在宿主 Package.swift 中使用：

```swift
dependencies: [
    .package(path: "../ZDNucleoSwift")
],
targets: [
    .target(
        name: "YourApp",
        dependencies: [.product(name: "ZDNucleo", package: "zdnucleoswift")]
    )
]
```

只在本机开发时可先用 `./scripts/build-xcframework.sh --host` 快速构建宿主 macOS 切片。切换到 iOS 等平台前请重新执行完整构建。也可使用 `--platform ios`、`macos`、`catalyst`、`tvos`、`watchos` 或 `visionos`；每次会替换产物为选定的平台集合。`--debug` 构建未优化的调试库。

## CocoaPods

仓库根目录提供 `ZDNucleo.podspec`，Pod 名称和 Swift 模块名均为 `ZDNucleo`，版本为 `0.1.0`。需要 CocoaPods 1.13 或以上、Swift 6，以及上文的 Xcode / Rust / BoltFFI 构建工具。最低系统版本与上面的平台表一致；Mac Catalyst 使用 iOS 15 部署目标。

本地接入时，先在本仓库构建所需的 XCFramework：

```bash
./scripts/build-xcframework.sh --platform ios
```

然后在宿主工程的 Podfile 中添加：

```ruby
platform :ios, '15.0'
use_frameworks! :linkage => :static

target 'YourApp' do
  pod 'ZDNucleo', :path => '../ZDNucleoSwift'
end
```

运行 `pod install` 后打开宿主的 `.xcworkspace`，在 Swift 中使用 `import ZDNucleo`；接口和下文的示例完全相同。标准静态库集成（不使用 `use_frameworks!`）也受支持。

包含 podspec 的提交推送到目标分支后，也可以直接使用 Git 来源：

```ruby
pod 'ZDNucleo', :git => 'https://github.com/faimin/ZDNucleoSwift.git', :branch => 'main'
```

Git 来源会在 `pod install` 的 `prepare_command` 中运行 `./scripts/build-xcframework.sh`，构建完整的 Apple 平台产物。首次安装需要联网，且在运行 `pod install` 的终端中能找到固定版本的 `boltffi`、`cargo`、`rustup` 和完整 Xcode。构建结果由 CocoaPods 缓存，不依赖预先上传的二进制 Release。`:path` 来源不执行 `prepare_command`，因此必须先手动构建；使用 watchOS 8 时仍受上文的 SDK 限制。

podspec 的版本来源指向 `v0.1.0` 标签；使用标签分发或发布到 Specs 仓库前，需要创建对应标签，并保持 podspec 与 `rust/Cargo.toml` 的版本一致。仅添加 podspec 不会自动发布到 CocoaPods，发布前可在本地验证：

```bash
pod lib lint ZDNucleo.podspec --platforms=ios,macos --allow-warnings
pod lib lint ZDNucleo.podspec --platforms=ios --use-libraries --allow-warnings
```

`pod lib lint` 会执行 `prepare_command`，先重建完整平台的 XCFramework，因此无需另行手动补齐平台切片；这与普通 `:path` 来源的 `pod install` 行为不同。验证会编译导入该 Pod 的宿主工程，并运行 podspec 中引用的现有 XCTest。`--allow-warnings` 用于接受当前 SDK / XCTest 的部署版本等工具链警告，编译错误和测试失败仍会导致验证失败。

## 单条匹配

```swift
import ZDNucleo

let matcher = NucleoMatcher()

if let result = matcher.find(text: "Swift", query: "sft") {
    print(result.text)     // Swift
    print(result.indices)  // [0, 3, 4]
    print(result.score)    // 分数越高，匹配越好
}

let score: UInt32? = matcher.score(text: "Swift", query: "xyz") // nil
```

默认是把整个 query 当作字面量的 `.fuzzy` 匹配，不解释 `^`、`!` 等操作符，不按空白分词。显式模式包括 `.fuzzy`、`.substring`、`.prefix`、`.postfix`、`.exact` 和 `.query`：

```swift
let exact = matcher.find(text: "hello", query: "hello", mode: .exact)
let prefix = matcher.find(text: "src/main.rs", query: "src/", mode: .prefix)
```

不匹配返回 `nil`。空 fuzzy 查询和成功的纯否定查询可以返回 **0 分**，不能用 `score > 0` 判断是否匹配。

## 批量排序

```swift
let results = matcher.matchList(
    items: ["x_a_b", "ab", "none", "ab"],
    query: "ab",
    limit: 20
)

print(results.map(\.candidateIndex)) // [1, 3, 0]
print(results.map(\.matched.text))   // ["ab", "ab", "x_a_b"]
```

同步批量接口按分数降序排列，同分保持输入顺序。`candidateIndex` 是输入数组索引，重复字符串不会合并。`limit: nil` 不限制数量，`limit: 0` 返回空列表。筛选和排序只计算分数，高亮只为返回的条目计算。

这是同步调用；较大列表请在后台执行，持续变化的大量候选项可使用下文的 `NucleoSearch`。

## 查询语法与配置

`.query` 使用 nucleo 的 Pattern 解析器，多个 atom 之间为 AND：

| 查询 | 含义 |
| --- | --- |
| `foo bar` | 两个独立模糊 atom 都要匹配 |
| `'foo` | 连续子串 |
| `^foo` | 前缀 |
| `foo$` | 后缀 |
| `^foo$` | 完整匹配 |
| `!foo` | 排除包含子串 foo 的候选 |
| `!^foo` / `!foo$` | 排除此前缀 / 后缀 |
| `foo\ bar` | 空格属于 atom |
| `\^foo` | 将开头的 ^ 当作字面量 |

```swift
let files = matcher.matchList(
    items: ["src/main.rs", "src/test.rs", "README.md"],
    query: "^src .rs$ !test",
    mode: .query,
    limit: 20
)
print(files.map(\.matched.text)) // ["src/main.rs"]

let paths = NucleoMatcher(options: MatchOptions(
    matchPaths: true,
    caseMatching: .smart,
    normalization: .smart
))
```

- `.smart` 大小写：小写查询忽略大小写，含大写的 atom 区分大小写；另有 `.ignore` 和 `.respect`。
- `.smart` normalization：沿用 nucleo 的拉丁字符归一化，例如 `cafe` 可以匹配 `café`；`.never` 关闭此处理。这不是任意 Unicode 文本的完整规范化。
- `matchPaths: true` 使用上游路径评分配置。默认采用普通文本评分。

## Unicode 高亮

优先使用 `MatchResult.nsRanges` 或 `ranges`，不要把 `indices` 当成 UTF-8 偏移或 UTF-16 偏移：

```swift
import Foundation
import ZDNucleo

if let result = matcher.find(text: "👩‍💻x", query: "👩") {
    print(result.nsRanges) // [NSRange(location: 0, length: 5)]
    let pieces = result.ranges.map { String(result.text[$0]) }
    print(pieces)          // ["👩‍💻"]
}

if let result = matcher.find(text: "😀界", query: "界") {
    print(result.nsRanges) // [NSRange(location: 2, length: 1)]
}
```

Rust 端使用与 nucleo 相同版本的 Unicode 分段，对匹配位置排序去重，返回原始字符串中的 UTF-16 范围。高亮覆盖整个匹配 grapheme，包括组合附加符和 ZWJ emoji。ASCII 的 CR/LF 沿用上游的独立索引语义。

结果拥有自己的 `text`，可在下一次匹配后继续使用。范围只能应用于该原始字符串；`Utf16Range.range(in:)` 会检查边界和 UTF-16 代理对，`nsRange` 为可选值以兼容整数范围不同的平台。上游匹配每个 grapheme 的首个 Unicode scalar，因此这不是对 emoji 语义的完整搜索。

## 增量后台搜索

`NucleoSearch` 使用 nucleo 的双线程池，候选集保留在 Rust 中。首版提供单列字符串搜索，查询始终使用上面的 `.query` 语法。

```swift
let search = NucleoSearch(options: MatchOptions(matchPaths: true))
let ids = search.append(items: ["src/main.rs", "test/main.rs", "src/main.rs"])
print(ids) // [0, 1, 2]
search.setQuery(query: "^src .rs$")

// 在后台或周期调度中推进。limit 为 0 时只获取数量和状态。
let snapshot = search.tick(timeoutMs: 0, limit: 20)
if !snapshot.running {
    print(snapshot.query)
    print(snapshot.items.map(\.matched.text))
}
```

持续调用 `tick` 才会调度新任务并发布结果。`timeoutMs` 是等待 worker 的预算，**不保证整个调用在该时间内返回**；获取锁、取消旧任务和生成高亮都可能增加耗时。`tick()` 默认预算为 0，`snapshot()` 只复制已发布结果，不推进 worker。

更新查询后，旧快照仍可读取，`snapshot.query` 标明生成该结果的查询，`running` 为 true 表示尚有工作。高亮始终按快照的查询计算，不会把新查询的位置套在旧结果上。后台排序沿用 nucleo 的规则：分数优先，同分时可进一步按文本长度、候选 ID 排序，与同步批量接口的稳定同分排序不同。

`append` 可继续添加候选，返回的 ID 在一次候选集生命周期内稳定。`reset()` 清空候选和可见结果，保留当前查询及配置，并增加 `generation`；随后 ID 从 0 重新开始。将 `(generation, candidateIndex)` 作为跨重置的身份。所有返回值均拥有数据，不引用 Rust 内部快照。

两个对象可在 Swift 并发上下文中共享，同一实例的方法由 Rust mutex 串行执行。每个 `NucleoSearch` 拥有两个 worker，建议复用实例；同步接口和 FFI 编码本身仍占用调用线程，大数据处理应安排在后台，避免阻塞 UI。

## 开发与验证

```bash
cargo fmt --manifest-path rust/Cargo.toml --check
cargo clippy --manifest-path rust/Cargo.toml --all-targets --locked -- -D warnings
cargo test --manifest-path rust/Cargo.toml --locked
./scripts/generate-bindings.sh --check
./scripts/build-xcframework.sh
python3 scripts/verify-xcframework.py
swift test
./scripts/test-ios.sh
./scripts/check-apple-platforms.sh
```

更新 Rust 导出接口后运行 `./scripts/generate-bindings.sh`，提交更新的 `Sources/ZDNucleo/Generated/` 和 `Sources/ZDNucleoFFI/include/ffi.h`，再重建 XCFramework。不要手工编辑生成文件。`test-ios.sh` 自动选择最新已安装 iOS runtime 上可用的 iPhone；可通过 `IOS_SIMULATOR_ID` 指定设备。

CI 在 push、pull request 和手动触发时运行 Rust 格式检查、Clippy、Rust 测试、生成文件一致性检查、完整 XCFramework 构建、实际部署版本检查、macOS/iOS 模拟器 Swift 测试、各 Apple 平台编译检查及 CocoaPods 接入验证。成功时上传 XCFramework zip，不自动发布 Release 或 Pod。CI 配置位于 `.github/workflows/ci.yml`。

## 许可

本仓库手写桥接代码使用 MIT。nucleo 与 nucleo-matcher 使用 MPL-2.0，BoltFFI 使用 MIT；依赖许可与源码入口见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) 和 `Licenses/`。构建依赖的确切版本记录在 `rust/Cargo.lock`。
