#!/usr/bin/env ruby

require "open3"
require "tempfile"
require 'shellwords'

ROOT = File.expand_path("..", __dir__)
FORMATTER = File.join(ROOT, "target", "debug", "prolog-fmt")
DIFF = ENV.fetch("DIFF", "difft")

if ARGV.empty? || ARGV == ["-h"] || ARGV == ["--help"]
  warn "Usage: scripts/diff.rb FILE [FILE ...]"
  exit ARGV.empty? ? 1 : 0
end

unless system("cargo", "build", "--quiet", chdir: ROOT)
  warn "diff.rb: failed to build prolog-fmt"
  exit 1
end

failed = false
ARGV.each do |path|
  unless File.file?(path)
    warn "diff.rb: not a file: #{path}"
    failed = true
    next
  end

  formatted, error, status = Open3.capture3(FORMATTER, path)
  unless status.success?
    warn "diff.rb: formatter failed for #{path}\n#{error}"
    failed = true
    next
  end

  Tempfile.create(["prolog-fmt-", File.extname(path)]) do |output|
    output.chmod(File.stat(path).mode & 0o777)
    output.write(formatted)
    output.flush
    puts "\n=== #{path} ==="
    $stdout.flush
    unless system(*DIFF.shellsplit, path, output.path)
      warn "diff.rb: #{DIFF} failed for #{path}"
      failed = true
    end
  end
end

exit failed ? 1 : 0
