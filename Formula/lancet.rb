class Lancet < Formula
  desc "Find, read, and change code and documents — on one coordinate system, at index speed"
  homepage "https://github.com/CREE1116/lancet"
  version "0.2.3"
  license any_of: ["MIT", "Apache-2.0"]
  head "https://github.com/CREE1116/lancet.git", branch: "main"
  depends_on "rust" => :build if build.head?

  on_macos do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.3/lancet-v0.2.3-aarch64-apple-darwin.tar.gz"
      sha256 "76a5914cb9924cff5372027ef575eebce49f4a0136f899a98939b0f7926558f9"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.3/lancet-v0.2.3-x86_64-apple-darwin.tar.gz"
      sha256 "9d619b30f8a2a64f39cc8e20a8e096bb22dabd06b0dda1f04f5b3225cca775bd"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.3/lancet-v0.2.3-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "8c5dffbc989cc1310441a92868dbef1572a780a197b10250c008dc074ce18bd8"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.3/lancet-v0.2.3-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "6aac50532401d60381c3abfcc26ff62bc654f3ac714375d05107c7242c2a5645"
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
