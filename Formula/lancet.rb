class Lancet < Formula
  desc "Find, read, and change code and documents — on one coordinate system, at index speed"
  homepage "https://github.com/CREE1116/lancet"
  version "0.2.5"
  license any_of: ["MIT", "Apache-2.0"]
  head "https://github.com/CREE1116/lancet.git", branch: "main"
  depends_on "rust" => :build if build.head?

  on_macos do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.5/lancet-v0.2.5-aarch64-apple-darwin.tar.gz"
      sha256 "5a835d2b16bb795015f52b80f61a4b0257add7ab02d973c3a97c84ed21449ce9"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.5/lancet-v0.2.5-x86_64-apple-darwin.tar.gz"
      sha256 "359c35502328d88f268c3095877be1158dad6ce13092b45dd043e617477abd5f"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.5/lancet-v0.2.5-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "c305b64b53efe1a9c9d7b6c7b382c24d4011685eee9ab2fa3e9e7ffb1387d96b"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.5/lancet-v0.2.5-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "3c75a9eea38ce4520a6c748fff1ceb5712d6f66d5afc8fb914360bd3937f689f"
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
