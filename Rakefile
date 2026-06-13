namespace :example do
  desc "Run example/scenarios.pl"
  task :run do
    Dir.chdir(__dir__) do
      sh "cargo run -- ./examples/scenarios.pl"
    end
  end

  desc "Run-debug example/scenarios.pl"
  task :debug do
    Dir.chdir(__dir__) do
      sh "cargo run -- -d ./examples/scenarios.pl"
    end
  end
end
