class Lancet < Formula
  desc "Find, read, and change code and documents — on one coordinate system, at index speed"
  homepage "https://github.com/CREE1116/lancet"
  version "0.2.0"
  license any_of: ["MIT", "Apache-2.0"]
  head "https://github.com/CREE1116/lancet.git", branch: "main"
  depends_on "rust" => :build if build.head?

  on_macos do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.0/lancet-v0.2.0-aarch64-apple-darwin.tar.gz"
      sha256 "3b8b233015a0c7436d6dc3911f0791cf6454dd0224cb555661f7b32e4a7f4794"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.0/lancet-v0.2.0-x86_64-apple-darwin.tar.gz"
      sha256 "d3e32cf6925975379f2261f63277306aaf00cdaa4522f2b9eef9881846f58a18"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.0/lancet-v0.2.0-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "1b62659ba1514a1a62939a56be1b522a25b304ea582081548feae1c9669bfa82"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.0/lancet-v0.2.0-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "a2cb06af3c3c8c45fb89f14c194b4caa7177b2b1616a8cd6cfedad287b177298"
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
