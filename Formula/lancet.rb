class Lancet < Formula
  desc "Find, read, and change code and documents — on one coordinate system, at index speed"
  homepage "https://github.com/CREE1116/lancet"
  version "0.2.18"
  license any_of: ["MIT", "Apache-2.0"]
  head "https://github.com/CREE1116/lancet.git", branch: "main"
  depends_on "rust" => :build if build.head?

  on_macos do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.18/lancet-v0.2.18-aarch64-apple-darwin.tar.gz"
      sha256 "bd00b35792e4d99518ad00f8c8fe5e3f0bdc2b531b3326e686a2e73f2697632e"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.18/lancet-v0.2.18-x86_64-apple-darwin.tar.gz"
      sha256 "a60270a9078d20a460126debe91448573204e385a452af5ffaf3d4f2ef4926d7"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.18/lancet-v0.2.18-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "849133db688972446f2aef7d706d654589dfa5d3e46e32c4b459ad03ddea264a"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.18/lancet-v0.2.18-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "5e3e40a88ba6c7de6e630d4e6dbeba9ff17016f06e052a11116fdfd5a0cd92e0"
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
