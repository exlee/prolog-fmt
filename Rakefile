require "open3"
require "tempfile"

def dprint(s)
  puts s if true
end

namespace :dev do
  desc "Run pre-push checks"
  task :checks do
    Dir.chdir(__dir__) do
      Rake::Task["corpus:all"].invoke
      sh "cargo clippy --all-features -- -D warnings"
      sh "cargo test"
    end
  end
end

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

namespace :sample do
  desc "Run random sample"
  task :random do
    Dir.chdir(__dir__) do
      sh "fd . -e pl samples -uuu | shuf | head -1 | xargs scripts/diff.rb"
    end
  end
end

def parse_corpus(path)
  cases = []
  input = nil
  output = nil
  state = :preamble

  File.readlines(path, mode: "rb").each do |line|
    marker = line.delete_suffix("\n").delete_suffix("\r")
    case marker
    when "% <<<"
      cases << [input.join, output.join] if state == :output
      input = []
      output = nil
      state = :input
    when "% >>>"
      raise "#{path}: `% >>>` without `% <<<`" unless state == :input

      output = []
      state = :output
    when "% |||"
      if state == :output
        cases << [input.join, output.join]
        input = nil
        output = nil
        state = :preamble
      end
    else
      input << line if state == :input
      output << line if state == :output
    end
  end

  cases << [input.join, output.join] if state == :output
  raise "#{path}: missing `% <<<`" if cases.empty? && input.nil?
  raise "#{path}: missing `% >>>`" if state == :input

  cases
end

def run_corpuses(paths)
  sh "cargo build --quiet"
  formatter = File.join(__dir__, "target", "debug", "prolog-fmt")
  failures = []

  paths.each do |path|
    parse_corpus(path).each_with_index do |(input, expected), index|
      actual, error, status = Open3.capture3(formatter, stdin_data: input)
      label = "#{File.basename(path)} case #{index + 1}"
      unless status.success?
        warn "#{label}: formatter failed\n#{error}"
        failures << label
        next
      end
      next if actual == expected

			dprint "Pre create-file"
      warn "\n#{label}: output mismatch"
      Tempfile.create(["expected-", ".pl"]) do |expected_file|
        Tempfile.create(["actual-", ".pl"]) do |actual_file|
          expected_file.write(expected)
          expected_file.flush
          actual_file.write(actual)
          actual_file.flush
          dprint "Running delta"
          system("difft",expected_file.path, actual_file.path)
        end
      end
      failures << label
    end
  end

  raise "#{failures.length} corpus mismatch(es): #{failures.join(", ")}" unless failures.empty?

  puts "#{paths.length} corpus file(s) matched"
end

dprint "Corpus path init"
corpus_paths = Dir[File.join(__dir__, "corpus", "*.pl")].sort

namespace :corpus do
  desc "Run all corpus fixtures and compare mismatches with difftastic"
  task :all do
    run_corpuses(corpus_paths)
  end

  corpus_paths.each do |path|
    name = File.basename(path, ".pl")
    desc "Run corpus/#{name}.pl and compare mismatches with difftastic"
    task name do
      run_corpuses([path])
    end
  end
end
