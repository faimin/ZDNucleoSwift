Pod::Spec.new do |spec|
  spec.name = 'ZDNucleo'
  spec.version = '0.1.0'
  spec.summary = 'Swift bindings for nucleo fuzzy matching and incremental search.'
  spec.description = <<-DESC
    Apple-platform Swift bindings for helix-editor/nucleo, generated with BoltFFI.
    Provides matching, ranking, Unicode highlighting, and incremental background search.
  DESC
  spec.homepage = 'https://github.com/faimin/ZDNucleoSwift'
  spec.license = { :type => 'MIT', :file => 'LICENSE' }
  spec.author = { 'faimin' => 'fuxianchao@gmail.com' }
  spec.source = {
    :git => 'https://github.com/faimin/ZDNucleoSwift.git',
    :tag => "v#{spec.version}"
  }

  spec.cocoapods_version = '>= 1.13.0'
  spec.swift_versions = ['6.0']
  spec.ios.deployment_target = '15.0'
  spec.osx.deployment_target = '12.0'
  spec.tvos.deployment_target = '15.0'
  spec.watchos.deployment_target = '8.0'
  spec.visionos.deployment_target = '1.0'

  spec.static_framework = true
  spec.frameworks = 'Foundation'
  spec.source_files = 'Sources/ZDNucleo/**/*.swift'
  spec.vendored_frameworks = 'Artifacts/ZDNucleo.xcframework'
  spec.preserve_paths = [
    'Licenses/*',
    'THIRD_PARTY_NOTICES.md'
  ]
  spec.ios.pod_target_xcconfig = { 'SUPPORTS_MACCATALYST' => 'YES' }

  # CocoaPods runs this for Git sources, but not for a local :path dependency.
  spec.prepare_command = './scripts/build-xcframework.sh'

  spec.test_spec 'Tests' do |tests|
    tests.source_files = 'Tests/ZDNucleoTests/**/*.swift'
  end
end
