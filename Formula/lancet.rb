class Lancet < Formula
  desc "Find, read, and change code and documents — on one coordinate system, at index speed"
  homepage "https://github.com/CREE1116/lancet"
  version "0.2.9"
  license any_of: ["MIT", "Apache-2.0"]
  head "https://github.com/CREE1116/lancet.git", branch: "main"
  depends_on "rust" => :build if build.head?

  on_macos do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.9/lancet-v0.2.9-aarch64-apple-darwin.tar.gz"
      sha256 "d67a4f9b6df8eeb075d3455e4a7e5cbe9d33cee595e52d46b1d4eacc8e34faa0"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.9/lancet-v0.2.9-x86_64-apple-darwin.tar.gz"
      sha256 "499d34363d3f8667adb5065f7cc518937e548215e4a844acd42ab13f8c392749"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.9/lancet-v0.2.9-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "04b2e3caac839a0e1c61ea96a9cf9692f4866352967190cf79d700b400f9ffe9"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.9/lancet-v0.2.9-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "7a0c750b097f0a0237babd1e2a8932279c81bf8004d7f7258dff8d72d9bf84ba"
    end
  end

  def install
    if build.head?
      system "cargo", "install", *std_cargo_args
    else
      bin.install "lancet"
      doc.install "README.md", "LICENSE-MIT", "LICENSE-APACHE"
    end
    generate_completions_from_executable(bin/"lancet", "completions")
  end

  test do
    assert_match "lancet", shell_output("#{bin}/lancet --version")
  end
end
