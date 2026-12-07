class Lancet < Formula
  desc "Find, read, and change code and documents — on one coordinate system, at index speed"
  homepage "https://github.com/CREE1116/lancet"
  version "0.2.13"
  license any_of: ["MIT", "Apache-2.0"]
  head "https://github.com/CREE1116/lancet.git", branch: "main"
  depends_on "rust" => :build if build.head?

  on_macos do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.13/lancet-v0.2.13-aarch64-apple-darwin.tar.gz"
      sha256 "4343db5a98db61a71094f5d8cc0d18868a6d7cbd7dab07a5f0cb8e03276e58d3"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.13/lancet-v0.2.13-x86_64-apple-darwin.tar.gz"
      sha256 "0156e4fed9f8d710b31f8f20a2974431abe4fd63a265fcfb6ec9303396ae47f3"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.13/lancet-v0.2.13-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "7c63bf5afccec6d07dad82fba3e57ca5c966ca34cec98996772f15edb16318a3"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.13/lancet-v0.2.13-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "4aa60515807bf7f891a20b42eea1365f2fd5a2594e814d04b30046bb390e4dff"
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
